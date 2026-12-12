use crate::manifest::{
    ArtifactKind, CfMinecraft, CfModLoader, CurseForgeManifest, LockedEntry, MrpackEnv, MrpackFile,
    MrpackIndex, PackLock, Side,
};
use crate::resolver::{build_http_client, get_with_retry};
use anyhow::{anyhow, Context, Result};
use reqwest::blocking::Client;
use sha1::Digest as _;
use sha2::Sha512;
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

pub struct BuildOutputs {
    pub mrpack_path: PathBuf,
    pub curseforge_path: PathBuf,
    pub server_pack_path: PathBuf,
    pub overrides_path: PathBuf,
    pub tlauncher_path: PathBuf,
}

pub fn build_all(
    lock: &PackLock,
    modpack_dir: &Path,
    cache_dir: &Path,
    dist_dir: &Path,
) -> Result<BuildOutputs> {
    fs::create_dir_all(cache_dir)?;
    fs::create_dir_all(dist_dir)?;

    let client = build_http_client()?;
    println!("Downloading & verifying {} artifacts into cache (8 threads)...", lock.entries.len());
    let total = lock.entries.len();
    let queue = std::sync::Mutex::new(lock.entries.iter().enumerate().collect::<std::collections::VecDeque<_>>());
    let results = std::sync::Mutex::new(Vec::<Result<(String, PathBuf)>>::new());

    std::thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| loop {
                let next = {
                    let mut q = queue.lock().unwrap();
                    q.pop_front()
                };
                let Some((idx, entry)) = next else { break; };
                let res = ensure_cached(&client, entry, cache_dir).map(|p| {
                    println!("  [{}/{}] cached {}", idx + 1, total, entry.file_name);
                    (entry.id.clone(), p)
                });
                results.lock().unwrap().push(res);
            });
        }
    });

    let mut cached_files: BTreeMap<String, PathBuf> = BTreeMap::new();
    for res in results.into_inner().unwrap() {
        let (id, path) = res?;
        cached_files.insert(id, path);
    }

    let base_name = format!("{}-{}", lock.pack.slug, lock.pack.version);
    let mrpack_path = dist_dir.join(format!("{}.mrpack", base_name));
    let curseforge_path = dist_dir.join(format!("{}-curseforge.zip", base_name));
    let server_pack_path = dist_dir.join(format!("{}-server.zip", base_name));
    let overrides_path = dist_dir.join(format!("{}-overrides.zip", base_name));
    let tlauncher_path = dist_dir.join(format!("{}-tlauncher.zip", base_name));

    build_mrpack(lock, modpack_dir, &cached_files, &mrpack_path)?;
    build_curseforge_zip(lock, modpack_dir, &cached_files, &curseforge_path)?;
    build_server_zip(lock, modpack_dir, &cached_files, &server_pack_path)?;
    build_overrides_zip(lock, modpack_dir, &cached_files, &overrides_path)?;
    build_tlauncher_zip(lock, modpack_dir, &cached_files, &tlauncher_path)?;

    Ok(BuildOutputs {
        mrpack_path,
        curseforge_path,
        server_pack_path,
        overrides_path,
        tlauncher_path,
    })
}

pub fn ensure_cached(client: &Client, entry: &LockedEntry, cache_dir: &Path) -> Result<PathBuf> {
    let dest = cache_dir.join(&entry.file_name);
    if dest.exists() {
        let existing = fs::read(&dest)?;
        if verify_hash(&existing, entry.sha512.as_deref(), entry.sha1.as_deref()) {
            return Ok(dest);
        }
    }

    let mut last_err = None;
    let mut bytes_opt = None;
    for attempt in 0..3 {
        match get_with_retry(client, &entry.download_url).and_then(|r| {
            r.bytes()
                .with_context(|| format!("Download body failed for {}", entry.file_name))
        }) {
            Ok(b) => {
                bytes_opt = Some(b);
                break;
            }
            Err(e) => {
                last_err = Some(e);
                std::thread::sleep(std::time::Duration::from_millis(800 * (attempt + 1) as u64));
            }
        }
    }
    let bytes = bytes_opt.ok_or_else(|| {
        last_err.unwrap_or_else(|| anyhow!("Download failed for {}", entry.file_name))
    })?;
    if !verify_hash(&bytes, entry.sha512.as_deref(), entry.sha1.as_deref()) {
        return Err(anyhow!(
            "Hash verification failed for {} ({})",
            entry.file_name,
            entry.download_url
        ));
    }

    fs::write(&dest, &bytes)?;
    Ok(dest)
}

fn verify_hash(bytes: &[u8], expected_sha512: Option<&str>, expected_sha1: Option<&str>) -> bool {
    if let Some(exp512) = expected_sha512 {
        let got = hex::encode(Sha512::digest(bytes));
        return got.eq_ignore_ascii_case(exp512);
    }
    if let Some(exp1) = expected_sha1 {
        let got = hex::encode(sha1::Sha1::digest(bytes));
        return got.eq_ignore_ascii_case(exp1);
    }
    true
}

fn target_subdir(kind: &ArtifactKind) -> &'static str {
    match kind {
        ArtifactKind::Mod => "mods",
        ArtifactKind::ResourcePack => "resourcepacks",
        ArtifactKind::Shader => "shaderpacks",
    }
}

fn build_mrpack(
    lock: &PackLock,
    modpack_dir: &Path,
    cached_files: &BTreeMap<String, PathBuf>,
    out_path: &Path,
) -> Result<()> {
    let file = File::create(out_path)?;
    let mut zip = ZipWriter::new(file);
    let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    let mut mr_files = Vec::new();
    for entry in &lock.entries {
        if entry.side == Side::Server {
            continue;
        }
        let rel_path = format!("{}/{}", target_subdir(&entry.kind), entry.file_name);
        if entry.modrinth_cdn_allowed && entry.sha512.is_some() && entry.sha1.is_some() {
            let mut hashes = BTreeMap::new();
            hashes.insert("sha512".into(), entry.sha512.clone().unwrap());
            hashes.insert("sha1".into(), entry.sha1.clone().unwrap());
            let env = match entry.side {
                Side::Both => MrpackEnv {
                    client: "required".into(),
                    server: "required".into(),
                },
                Side::Client => MrpackEnv {
                    client: "required".into(),
                    server: "unsupported".into(),
                },
                Side::Server => MrpackEnv {
                    client: "unsupported".into(),
                    server: "required".into(),
                },
            };
            mr_files.push(MrpackFile {
                path: rel_path,
                hashes,
                env,
                downloads: vec![entry.download_url.clone()],
                file_size: entry.size,
            });
        } else {
            // Non-Modrinth-CDN (e.g. FTB Maven jars) placed safely in overrides/
            let cached = cached_files
                .get(&entry.id)
                .ok_or_else(|| anyhow!("Missing cached file for {}", entry.id))?;
            add_file_to_zip(&mut zip, &format!("overrides/{}", rel_path), cached, opts)?;
        }
    }

    let mut deps = BTreeMap::new();
    deps.insert("minecraft".into(), lock.pack.minecraft_version.clone());
    deps.insert("forge".into(), lock.pack.forge_version.clone());

    let index = MrpackIndex {
        format_version: 1,
        game: "minecraft".into(),
        version_id: lock.pack.version.clone(),
        name: lock.pack.name.clone(),
        summary: lock.pack.summary.clone(),
        files: mr_files,
        dependencies: deps,
    };

    zip.start_file("modrinth.index.json", opts)?;
    zip.write_all(serde_json::to_string_pretty(&index)?.as_bytes())?;

    add_dir_to_zip(&mut zip, modpack_dir, "overrides", opts, &[])?;
    zip.finish()?;
    println!("  Built Modrinth pack: {}", out_path.display());
    Ok(())
}

fn build_curseforge_zip(
    lock: &PackLock,
    modpack_dir: &Path,
    cached_files: &BTreeMap<String, PathBuf>,
    out_path: &Path,
) -> Result<()> {
    let file = File::create(out_path)?;
    let mut zip = ZipWriter::new(file);
    let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    let manifest = CurseForgeManifest {
        minecraft: CfMinecraft {
            version: lock.pack.minecraft_version.clone(),
            mod_loaders: vec![CfModLoader {
                id: format!("forge-{}", lock.pack.forge_version),
                primary: true,
            }],
        },
        manifest_type: "minecraftModpack".into(),
        manifest_version: 1,
        name: lock.pack.name.clone(),
        version: lock.pack.version.clone(),
        author: lock.pack.author.clone(),
        files: vec![],
        overrides: "overrides".into(),
    };

    zip.start_file("manifest.json", opts)?;
    zip.write_all(serde_json::to_string_pretty(&manifest)?.as_bytes())?;

    for entry in &lock.entries {
        if entry.side == Side::Server {
            continue;
        }
        let cached = cached_files
            .get(&entry.id)
            .ok_or_else(|| anyhow!("Missing cached file for {}", entry.id))?;
        let dest = format!("overrides/{}/{}", target_subdir(&entry.kind), entry.file_name);
        add_file_to_zip(&mut zip, &dest, cached, opts)?;
    }

    add_dir_to_zip(&mut zip, modpack_dir, "overrides", opts, &[])?;
    zip.finish()?;
    println!("  Built CurseForge archive: {}", out_path.display());
    Ok(())
}

fn build_server_zip(
    lock: &PackLock,
    modpack_dir: &Path,
    cached_files: &BTreeMap<String, PathBuf>,
    out_path: &Path,
) -> Result<()> {
    let file = File::create(out_path)?;
    let mut zip = ZipWriter::new(file);
    let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    for entry in server_entries(lock) {
        let cached = cached_files
            .get(&entry.id)
            .ok_or_else(|| anyhow!("Missing cached file for {}", entry.id))?;
        let dest = format!("mods/{}", entry.file_name);
        add_file_to_zip(&mut zip, &dest, cached, opts)?;
    }

    // Copy server-relevant directories only (skip client-only packs & options.txt)
    add_dir_to_zip(
        &mut zip,
        modpack_dir,
        "",
        opts,
        &["resourcepacks", "shaderpacks", "options.txt"],
    )?;

    let jvm_args = "\
-Xms6G
-Xmx8G
-XX:+UseG1GC
-XX:+ParallelRefProcEnabled
-XX:MaxGCPauseMillis=200
-XX:+UnlockExperimentalVMOptions
-XX:+DisableExplicitGC
-XX:+AlwaysPreTouch
-XX:G1NewSizePercent=30
-XX:G1MaxNewSizePercent=40
-XX:G1HeapRegionSize=8M
-XX:G1ReservePercent=20
-XX:G1HeapWastePercent=5
-XX:G1MixedGCCountTarget=4
-XX:InitiatingHeapOccupancyPercent=15
-XX:G1MixedGCLiveThresholdPercent=90
-XX:G1RSetUpdatingPauseTimePercent=5
-XX:SurvivorRatio=32
-XX:+PerfDisableSharedMem
-XX:MaxTenuringThreshold=1
";
    zip.start_file("user_jvm_args.txt", opts)?;
    zip.write_all(jvm_args.as_bytes())?;

    let start_bat = format!(
        "@echo off\r\nREM Requires Java 17 and Forge {}-{} installed in this folder\r\njava @user_jvm_args.txt @libraries/net/minecraftforge/forge/{}-{}/win_args.txt nogui\r\npause\r\n",
        lock.pack.minecraft_version,
        lock.pack.forge_version,
        lock.pack.minecraft_version,
        lock.pack.forge_version
    );
    zip.start_file("start-server.bat", opts)?;
    zip.write_all(start_bat.as_bytes())?;

    let start_sh = format!(
        "#!/usr/bin/env bash\njava @user_jvm_args.txt @libraries/net/minecraftforge/forge/{}-{}/unix_args.txt nogui\n",
        lock.pack.minecraft_version, lock.pack.forge_version
    );
    zip.start_file("start-server.sh", opts)?;
    zip.write_all(start_sh.as_bytes())?;

    if let Some(repo_root) = modpack_dir.parent() {
        for host_file in ["pregen-chunky.txt", "README-HOSTING.md", "setup-windows-firewall.ps1"] {
            let p = repo_root.join("server-hosting").join(host_file);
            if p.exists() {
                add_file_to_zip(&mut zip, host_file, &p, opts)?;
            }
        }
        let frp_dir = repo_root.join("server-hosting").join("frp");
        if frp_dir.exists() {
            add_dir_to_zip(&mut zip, &frp_dir, "frp", opts, &[])?;
        }
    }

    zip.finish()?;
    println!("  Built Dedicated Server pack: {}", out_path.display());
    Ok(())
}

/// Builds a lightweight delta overrides archive containing `modpack/` overrides
/// (excluding dedicated `server.properties`) plus non-Modrinth-CDN client artifacts
/// (such as FTB Maven jars) so `aetherial-sync` can fast-sync updates without downloading ~700 MB zips.
fn build_overrides_zip(
    lock: &PackLock,
    modpack_dir: &Path,
    cached_files: &BTreeMap<String, PathBuf>,
    out_path: &Path,
) -> Result<()> {
    let file = File::create(out_path)?;
    let mut zip = ZipWriter::new(file);
    let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    for entry in &lock.entries {
        if entry.side == Side::Server {
            continue;
        }
        if entry.modrinth_cdn_allowed && entry.sha512.is_some() && entry.sha1.is_some() {
            continue;
        }
        let cached = cached_files
            .get(&entry.id)
            .ok_or_else(|| anyhow!("Missing cached file for {}", entry.id))?;
        let dest = format!("{}/{}", target_subdir(&entry.kind), entry.file_name);
        add_file_to_zip(&mut zip, &dest, cached, opts)?;
    }

    add_dir_to_zip(&mut zip, modpack_dir, "", opts, &["server.properties"])?;
    zip.finish()?;
    println!("  Built Lightweight Overrides archive: {}", out_path.display());
    Ok(())
}

/// Builds a ready-to-extract standalone client archive for TLauncher and vanilla-layout launchers.
fn build_tlauncher_zip(
    lock: &PackLock,
    modpack_dir: &Path,
    cached_files: &BTreeMap<String, PathBuf>,
    out_path: &Path,
) -> Result<()> {
    let file = File::create(out_path)?;
    let mut zip = ZipWriter::new(file);
    let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    for entry in &lock.entries {
        if entry.side == Side::Server {
            continue;
        }
        let cached = cached_files
            .get(&entry.id)
            .ok_or_else(|| anyhow!("Missing cached file for {}", entry.id))?;
        let dest = format!("{}/{}", target_subdir(&entry.kind), entry.file_name);
        add_file_to_zip(&mut zip, &dest, cached, opts)?;
    }

    add_dir_to_zip(&mut zip, modpack_dir, "", opts, &["server.properties"])?;

    let readme = format!(
        "Aetherial Forge v{} ({} + Forge {})\r\n\
         ================================================================\r\n\
         HUONG DAN CAI DAT CHO TLAUNCHER / STANDALONE LAUNCHER:\r\n\
         1. Trong TLauncher, tao / chon phien ban: Forge {}\r\n\
            (Khuyen nghi bat che do Separate folder per version hoac giai nen vao thu muc game).\r\n\
         2. Giai nen TOAN BO thu muc trong file zip nay (mods, config, defaultconfigs, kubejs,\r\n\
            resourcepacks, shaderpacks, options.txt) vao thu muc Minecraft (%APPDATA%\\.minecraft).\r\n\
         3. Trong TLauncher Settings:\r\n\
            - Memory allocation: 8192 MB (8 GB) - toi thieu 6144 MB.\r\n\
            - Java arguments: -XX:+UseG1GC -XX:+UnlockExperimentalVMOptions -XX:G1NewSizePercent=20 -XX:G1ReservePercent=20 -XX:MaxGCPauseMillis=50\r\n\
         4. LAN SAU UPDATE CHI CAN CHAY `aetherial-sync.exe` (khong can tai lai 700 MB zip)!\r\n",
        lock.pack.version,
        lock.pack.minecraft_version,
        lock.pack.forge_version,
        lock.pack.minecraft_version
    );
    zip.start_file("README-TLAUNCHER.txt", opts)?;
    zip.write_all(readme.as_bytes())?;

    zip.finish()?;
    println!("  Built TLauncher Client archive: {}", out_path.display());
    Ok(())
}

pub fn server_entries(lock: &PackLock) -> Vec<&LockedEntry> {
    lock.entries
        .iter()
        .filter(|e| e.kind == ArtifactKind::Mod && e.side != Side::Client)
        .collect()
}

fn add_file_to_zip(
    zip: &mut ZipWriter<File>,
    zip_path: &str,
    src_path: &Path,
    opts: SimpleFileOptions,
) -> Result<()> {
    zip.start_file(zip_path, opts)?;
    let mut f = File::open(src_path)?;
    let mut buf = Vec::new();
    f.read_to_end(&mut buf)?;
    zip.write_all(&buf)?;
    Ok(())
}

fn add_dir_to_zip(
    zip: &mut ZipWriter<File>,
    base_dir: &Path,
    prefix: &str,
    opts: SimpleFileOptions,
    skip_top_dirs: &[&str],
) -> Result<()> {
    for entry in WalkDir::new(base_dir).into_iter().filter_map(|e| e.ok()) {
        if !entry.file_type().is_file() {
            continue;
        }
        let rel = entry.path().strip_prefix(base_dir)?;
        if let Some(first) = rel.components().next() {
            let first_str = first.as_os_str().to_string_lossy();
            if skip_top_dirs.iter().any(|s| *s == first_str) {
                continue;
            }
        }
        let rel_posix = rel.to_string_lossy().replace('\\', "/");
        let zip_path = if prefix.is_empty() {
            rel_posix
        } else {
            format!("{}/{}", prefix, rel_posix)
        };
        add_file_to_zip(zip, &zip_path, entry.path(), opts)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::PackMetadata;

    #[test]
    fn test_server_entries_excludes_client_mods_and_packs() {
        let lock = PackLock {
            pack: PackMetadata {
                name: "Test".into(),
                slug: "test".into(),
                version: "1.0.0".into(),
                author: "A".into(),
                summary: "S".into(),
                minecraft_version: "1.20.1".into(),
                forge_version: "47.3.12".into(),
            },
            resolved_count: 3,
            warnings: vec![],
            entries: vec![
                LockedEntry {
                    id: "1".into(),
                    slug: "create".into(),
                    name: "Create".into(),
                    source: "modrinth".into(),
                    kind: ArtifactKind::Mod,
                    side: Side::Both,
                    category: "tech".into(),
                    version_id: "v".into(),
                    version_number: "1".into(),
                    file_name: "create.jar".into(),
                    download_url: "u".into(),
                    sha512: None,
                    sha1: None,
                    size: 1,
                    modrinth_cdn_allowed: true,
                    is_dependency: false,
                    required_dependencies: vec![],
                },
                LockedEntry {
                    id: "2".into(),
                    slug: "oculus".into(),
                    name: "Oculus".into(),
                    source: "modrinth".into(),
                    kind: ArtifactKind::Mod,
                    side: Side::Client,
                    category: "perf".into(),
                    version_id: "v".into(),
                    version_number: "1".into(),
                    file_name: "oculus.jar".into(),
                    download_url: "u".into(),
                    sha512: None,
                    sha1: None,
                    size: 1,
                    modrinth_cdn_allowed: true,
                    is_dependency: false,
                    required_dependencies: vec![],
                },
                LockedEntry {
                    id: "3".into(),
                    slug: "fresh-animations".into(),
                    name: "Fresh".into(),
                    source: "modrinth".into(),
                    kind: ArtifactKind::ResourcePack,
                    side: Side::Client,
                    category: "assets".into(),
                    version_id: "v".into(),
                    version_number: "1".into(),
                    file_name: "fresh.zip".into(),
                    download_url: "u".into(),
                    sha512: None,
                    sha1: None,
                    size: 1,
                    modrinth_cdn_allowed: true,
                    is_dependency: false,
                    required_dependencies: vec![],
                },
            ],
        };
        let srv = server_entries(&lock);
        assert_eq!(srv.len(), 1);
        assert_eq!(srv[0].slug, "create");
    }
}

