use anyhow::{anyhow, Context, Result};
use clap::Parser;
use packforge::manifest::{ArtifactKind, LockedEntry, PackLock, Side};
use reqwest::blocking::Client;
use sha2::{Digest, Sha512};
use std::collections::{HashSet, VecDeque};
use std::fs::{self, File};
use std::io::{self, Cursor, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Duration;
use zip::ZipArchive;

const DEFAULT_LOCK_URL: &str =
    "https://raw.githubusercontent.com/uvq6unH/aetherial-forge-modpack/main/pack.lock.json";
const REPO_RELEASE_BASE: &str =
    "https://github.com/uvq6unH/aetherial-forge-modpack/releases/download";

#[derive(Parser, Debug)]
#[command(
    name = "aetherial-sync",
    version,
    about = "Fast delta updater for Aetherial Forge (TLauncher & standalone Minecraft installs)"
)]
struct Cli {
    /// Target Minecraft folder (e.g. %APPDATA%\\.minecraft or a TLauncher version folder)
    #[arg(long)]
    dir: Option<PathBuf>,

    /// Path or URL to pack.lock.json
    #[arg(long, default_value = DEFAULT_LOCK_URL)]
    lock: String,

    /// Optional path or URL to <slug>-<version>-overrides.zip (auto-resolved from release tag if omitted)
    #[arg(long)]
    overrides: Option<String>,

    /// Run non-interactively without prompting for confirmation
    #[arg(short = 'y', long)]
    yes: bool,

    /// Preview planned downloads, extractions, and stale jar removals without writing changes
    #[arg(long)]
    dry_run: bool,

    /// Overwrite existing options.txt from overrides instead of keeping local player settings
    #[arg(long)]
    overwrite_options: bool,
}

#[derive(Debug, Default)]
struct SyncReport {
    verified_cached: usize,
    downloaded: usize,
    stale_removed: Vec<String>,
    overrides_written: usize,
    options_preserved: bool,
}

fn main() {
    let cli = Cli::parse();
    let yes = cli.yes;
    if let Err(err) = run(cli) {
        eprintln!("\n[ERROR] {:#}", err);
        pause_if_interactive(yes);
        std::process::exit(1);
    }
}

fn run(cli: Cli) -> Result<()> {

    println!("================================================================");
    println!("  Aetherial Forge Sync - Fast Delta Modpack Updater");
    println!("================================================================");

    let target_dir = resolve_target_dir(cli.dir.as_deref(), cli.yes)?;
    println!("Target folder: {}", target_dir.display());
    println!("Fetching manifest: {}", cli.lock);

    let client = build_http_client()?;
    let lock = load_lock(&cli.lock, &client)?;

    let overrides_source = cli.overrides.clone().unwrap_or_else(|| {
        format!(
            "{}/v{}/{}-{}-overrides.zip",
            REPO_RELEASE_BASE, lock.pack.version, lock.pack.slug, lock.pack.version
        )
    });
    println!(
        "Pack: {} v{} (Minecraft {} + Forge {})",
        lock.pack.name, lock.pack.version, lock.pack.minecraft_version, lock.pack.forge_version
    );
    println!("Fetching overrides: {}", overrides_source);
    let overrides_bytes = load_bytes(&overrides_source, &client)?;

    let client_entries: Vec<&LockedEntry> = lock
        .entries
        .iter()
        .filter(|e| e.side != Side::Server)
        .collect();
    let cdn_entries: Vec<&LockedEntry> = client_entries
        .iter()
        .copied()
        .filter(|e| e.modrinth_cdn_allowed && e.sha512.is_some())
        .collect();

    let expected_jars = collect_expected_mod_jars(&client_entries, &overrides_bytes)?;
    let stale_jars = find_stale_jars(&target_dir.join("mods"), &expected_jars)?;

    println!();
    println!("Sync plan:");
    println!("  - Client artifacts in lockfile: {}", client_entries.len());
    println!("  - Modrinth CDN direct sync:     {}", cdn_entries.len());
    println!("  - Stale mods to remove:         {}", stale_jars.len());
    for jar in &stale_jars {
        println!("      * remove mods/{}", jar);
    }

    if !cli.yes && !cli.dry_run {
        print!("\nProceed with syncing into {}? [Y/n]: ", target_dir.display());
        io::stdout().flush()?;
        let mut answer = String::new();
        io::stdin().read_line(&mut answer)?;
        let trimmed = answer.trim().to_ascii_lowercase();
        if !trimmed.is_empty() && trimmed != "y" && trimmed != "yes" {
            println!("Cancelled.");
            pause_if_interactive(cli.yes);
            return Ok(());
        }
    }

    if cli.dry_run {
        println!("\n[DRY RUN] No files were modified.");
        pause_if_interactive(cli.yes);
        return Ok(());
    }

    fs::create_dir_all(&target_dir)?;
    let mut report = SyncReport::default();

    // 1. Remove stale/removed jars first so broken mods cannot linger
    report.stale_removed = prune_stale_jars(&target_dir.join("mods"), &expected_jars)?;
    for jar in &report.stale_removed {
        println!("  [DEL] Removed stale mod: mods/{}", jar);
    }

    // 2. Sync Modrinth CDN entries in parallel (skip unchanged files matching SHA-512)
    let (cached, downloaded) = sync_remote_entries(&client, &cdn_entries, &target_dir)?;
    report.verified_cached = cached;
    report.downloaded = downloaded;

    // 3. Extract configs, KubeJS, resourcepacks, shaderpacks, and FTB/custom jars from overrides.zip
    let (written, preserved) =
        apply_overrides_zip(&overrides_bytes, &target_dir, cli.overwrite_options)?;
    report.overrides_written = written;
    report.options_preserved = preserved;

    println!("\n================================================================");
    println!("Sync complete!");
    println!("  Verified cached mods: {}", report.verified_cached);
    println!("  Downloaded/updated:   {}", report.downloaded);
    println!("  Stale mods removed:   {}", report.stale_removed.len());
    println!("  Override files synced: {}", report.overrides_written);
    if report.options_preserved {
        println!("  options.txt:          kept existing user settings (pass --overwrite-options to reset)");
    }
    println!("\nTLauncher checklist:");
    println!(
        "  1. Select Forge {} (loader {}) in TLauncher.",
        lock.pack.minecraft_version, lock.pack.forge_version
    );
    println!("  2. Set Memory allocation to 8192 MB (min 6144 MB) and use Java 17.");
    println!("  3. Server is whitelist-only: ask the host to run `/whitelist add <YourName>`.");
    println!("================================================================");

    pause_if_interactive(cli.yes);
    Ok(())
}

fn pause_if_interactive(yes: bool) {
    if !yes {
        print!("\nPress Enter to exit...");
        let _ = io::stdout().flush();
        let mut buf = String::new();
        let _ = io::stdin().read_line(&mut buf);
    }
}

fn resolve_target_dir(explicit: Option<&Path>, non_interactive: bool) -> Result<PathBuf> {
    if let Some(dir) = explicit {
        return Ok(dir.to_path_buf());
    }

    let default_dir = default_minecraft_dir();
    if non_interactive {
        return Ok(default_dir);
    }

    println!("Default Minecraft folder detected: {}", default_dir.display());
    print!("Press Enter to use it, or paste a custom TLauncher game folder: ");
    io::stdout().flush()?;
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    let trimmed = input.trim().trim_matches('"');
    if trimmed.is_empty() {
        Ok(default_dir)
    } else {
        Ok(PathBuf::from(trimmed))
    }
}

fn default_minecraft_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    if let Ok(appdata) = std::env::var("APPDATA") {
        return PathBuf::from(appdata).join(".minecraft");
    }
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home).join(".minecraft");
    }
    PathBuf::from(".minecraft")
}

fn build_http_client() -> Result<Client> {
    Client::builder()
        .user_agent("AetherialSync/1.2.0 (https://github.com/uvq6unH/aetherial-forge-modpack)")
        .connect_timeout(Duration::from_secs(20))
        .timeout(Duration::from_secs(300))
        .build()
        .context("Failed to initialize HTTP client")
}

fn load_lock(source: &str, client: &Client) -> Result<PackLock> {
    let bytes = load_bytes(source, client)?;
    serde_json::from_slice(&bytes).with_context(|| format!("Invalid pack.lock.json from {}", source))
}

fn load_bytes(source: &str, client: &Client) -> Result<Vec<u8>> {
    let path = Path::new(source);
    if path.exists() {
        return fs::read(path).with_context(|| format!("Failed to read local file {}", path.display()));
    }
    const MAX_ATTEMPTS: usize = 4;
    for attempt in 1..=MAX_ATTEMPTS {
        match client.get(source).send() {
            Ok(r) if r.status().is_success() => match r.bytes() {
                Ok(b) => return Ok(b.to_vec()),
                Err(e) if attempt == MAX_ATTEMPTS => {
                    return Err(anyhow!("Failed reading body from {}: {}", source, e));
                }
                Err(_) => {}
            },
            Ok(r) => {
                let status = r.status();
                if attempt == MAX_ATTEMPTS {
                    return Err(anyhow!("HTTP {} downloading {}", status, source));
                }
            }
            Err(e) if attempt == MAX_ATTEMPTS => {
                return Err(anyhow!("Request failed for {}: {}", source, e));
            }
            Err(_) => {}
        }
        std::thread::sleep(Duration::from_millis(800 * attempt as u64));
    }
    unreachable!()
}

fn target_subdir(kind: &ArtifactKind) -> &'static str {
    match kind {
        ArtifactKind::Mod => "mods",
        ArtifactKind::ResourcePack => "resourcepacks",
        ArtifactKind::Shader => "shaderpacks",
    }
}

fn collect_expected_mod_jars(
    client_entries: &[&LockedEntry],
    overrides_zip_bytes: &[u8],
) -> Result<HashSet<String>> {
    let mut expected = HashSet::new();
    for entry in client_entries {
        if entry.kind == ArtifactKind::Mod {
            expected.insert(entry.file_name.to_ascii_lowercase());
        }
    }

    let mut archive = ZipArchive::new(Cursor::new(overrides_zip_bytes))
        .context("Failed to parse overrides zip")?;
    for i in 0..archive.len() {
        let file = archive.by_index(i)?;
        if file.is_dir() {
            continue;
        }
        let name = file.name().replace('\\', "/");
        if let Some(rest) = name.strip_prefix("mods/") {
            if !rest.contains('/') && rest.to_ascii_lowercase().ends_with(".jar") {
                expected.insert(rest.to_ascii_lowercase());
            }
        }
    }

    Ok(expected)
}

fn find_stale_jars(mods_dir: &Path, expected_jars_lower: &HashSet<String>) -> Result<Vec<String>> {
    let mut stale = Vec::new();
    if !mods_dir.exists() {
        return Ok(stale);
    }
    for entry in fs::read_dir(mods_dir)? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            let lower = name.to_ascii_lowercase();
            if lower.ends_with(".jar") && !expected_jars_lower.contains(&lower) {
                stale.push(name.to_string());
            }
        }
    }
    stale.sort();
    Ok(stale)
}

fn prune_stale_jars(mods_dir: &Path, expected_jars_lower: &HashSet<String>) -> Result<Vec<String>> {
    let stale = find_stale_jars(mods_dir, expected_jars_lower)?;
    for name in &stale {
        fs::remove_file(mods_dir.join(name))
            .with_context(|| format!("Failed to remove stale mod {}", name))?;
    }
    Ok(stale)
}

fn sync_remote_entries(
    client: &Client,
    entries: &[&LockedEntry],
    target_dir: &Path,
) -> Result<(usize, usize)> {
    let total = entries.len();
    let queue = Mutex::new(entries.iter().copied().collect::<VecDeque<_>>());
    let errors = Mutex::new(Vec::<anyhow::Error>::new());
    let cached_count = AtomicUsize::new(0);
    let downloaded_count = AtomicUsize::new(0);
    let processed = AtomicUsize::new(0);

    std::thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| loop {
                let next = {
                    let mut q = queue.lock().unwrap();
                    q.pop_front()
                };
                let Some(entry) = next else { break; };
                let dest = target_dir
                    .join(target_subdir(&entry.kind))
                    .join(&entry.file_name);

                let res = sync_single_entry(client, entry, &dest);
                let idx = processed.fetch_add(1, Ordering::Relaxed) + 1;
                match res {
                    Ok(true) => {
                        downloaded_count.fetch_add(1, Ordering::Relaxed);
                        println!("  [{}/{}] downloaded {}", idx, total, entry.file_name);
                    }
                    Ok(false) => {
                        cached_count.fetch_add(1, Ordering::Relaxed);
                    }
                    Err(e) => {
                        errors.lock().unwrap().push(e);
                    }
                }
            });
        }
    });

    let errs = errors.into_inner().unwrap();
    if let Some(first) = errs.into_iter().next() {
        return Err(first);
    }

    Ok((
        cached_count.load(Ordering::Relaxed),
        downloaded_count.load(Ordering::Relaxed),
    ))
}

/// Returns Ok(true) if downloaded, Ok(false) if already up to date with matching SHA-512.
fn sync_single_entry(client: &Client, entry: &LockedEntry, dest: &Path) -> Result<bool> {
    if let Some(expected_sha512) = &entry.sha512 {
        if dest.exists() && sha512_file(dest).map(|h| h == *expected_sha512).unwrap_or(false) {
            return Ok(false);
        }
    }

    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)?;
    }

    let bytes = load_bytes(&entry.download_url, client)?;
    if let Some(expected_sha512) = &entry.sha512 {
        let actual = hex::encode(Sha512::digest(&bytes));
        if actual != *expected_sha512 {
            return Err(anyhow!(
                "SHA-512 mismatch for {} (expected {}, got {})",
                entry.file_name,
                expected_sha512,
                actual
            ));
        }
    }

    let tmp_path = PathBuf::from(format!("{}.part", dest.display()));
    fs::write(&tmp_path, &bytes)?;
    if dest.exists() {
        fs::remove_file(dest)?;
    }
    fs::rename(&tmp_path, dest)?;
    Ok(true)
}

fn sha512_file(path: &Path) -> Result<String> {
    let mut f = File::open(path)?;
    let mut hasher = Sha512::new();
    let mut buf = [0u8; 65536];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}

fn apply_overrides_zip(
    overrides_zip_bytes: &[u8],
    target_dir: &Path,
    overwrite_options: bool,
) -> Result<(usize, bool)> {
    let mut archive = ZipArchive::new(Cursor::new(overrides_zip_bytes))
        .context("Failed to open overrides archive")?;
    let mut written = 0usize;
    let mut options_preserved = false;

    for i in 0..archive.len() {
        let mut file = archive.by_index(i)?;
        let Some(rel_path) = file.enclosed_name().map(|p| p.to_path_buf()) else {
            continue;
        };
        if file.is_dir() {
            fs::create_dir_all(target_dir.join(&rel_path))?;
            continue;
        }

        let norm = rel_path.to_string_lossy().replace('\\', "/");
        let dest = target_dir.join(&rel_path);
        if norm == "options.txt" && dest.exists() && !overwrite_options {
            options_preserved = true;
            continue;
        }

        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)?;
        }

        let mut buf = Vec::new();
        file.read_to_end(&mut buf)?;

        // Avoid unnecessary disk churn if file already has identical bytes
        if dest.exists() {
            if let Ok(existing) = fs::read(&dest) {
                if existing == buf {
                    continue;
                }
            }
        }

        let mut out = File::create(&dest)?;
        out.write_all(&buf)?;
        written += 1;
    }

    Ok((written, options_preserved))
}

#[cfg(test)]
mod tests {
    use super::*;
    use packforge::manifest::PackMetadata;
    use std::io::Write;
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

    fn make_overrides_bytes(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut cursor = Cursor::new(Vec::new());
        {
            let mut zip = ZipWriter::new(&mut cursor);
            let opts = SimpleFileOptions::default();
            for (path, data) in entries {
                zip.start_file(*path, opts).unwrap();
                zip.write_all(data).unwrap();
            }
            zip.finish().unwrap();
        }
        cursor.into_inner()
    }

    #[test]
    fn removes_stale_jars_while_keeping_expected_and_overrides() {
        let tmp = std::env::temp_dir().join("aetherial_sync_test_stale");
        let _ = fs::remove_dir_all(&tmp);
        let mods = tmp.join("mods");
        fs::create_dir_all(mods.join("nested")).unwrap();

        fs::write(mods.join("embeddium.jar"), b"ok").unwrap();
        fs::write(mods.join("aetherial_core-1.0.1.jar"), b"ok").unwrap();
        fs::write(mods.join("probejs-6.0.0-forge.jar"), b"bad").unwrap();
        fs::write(mods.join("rrls-4.0.0.jar"), b"bad").unwrap();
        fs::write(mods.join("README.txt"), b"keep").unwrap();
        fs::write(mods.join("nested/ignored.jar"), b"keep").unwrap();

        let lock_entries = vec![LockedEntry {
            id: "1".into(),
            slug: "embeddium".into(),
            name: "Embeddium".into(),
            source: "modrinth".into(),
            kind: ArtifactKind::Mod,
            side: Side::Client,
            category: "perf".into(),
            version_id: "v".into(),
            version_number: "0.3.31".into(),
            file_name: "embeddium.jar".into(),
            download_url: "u".into(),
            sha512: Some("abc".into()),
            sha1: None,
            size: 2,
            modrinth_cdn_allowed: true,
            is_dependency: false,
            required_dependencies: vec![],
        }];
        let refs: Vec<&LockedEntry> = lock_entries.iter().collect();
        let overrides = make_overrides_bytes(&[("mods/aetherial_core-1.0.1.jar", b"ok")]);

        let expected = collect_expected_mod_jars(&refs, &overrides).unwrap();
        let removed = prune_stale_jars(&mods, &expected).unwrap();

        assert_eq!(removed, vec!["probejs-6.0.0-forge.jar", "rrls-4.0.0.jar"]);
        assert!(mods.join("embeddium.jar").exists());
        assert!(mods.join("aetherial_core-1.0.1.jar").exists());
        assert!(mods.join("README.txt").exists());
        assert!(mods.join("nested/ignored.jar").exists());
        assert!(!mods.join("probejs-6.0.0-forge.jar").exists());

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn preserves_existing_options_txt_by_default() {
        let tmp = std::env::temp_dir().join("aetherial_sync_test_overrides");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();
        fs::write(tmp.join("options.txt"), b"fov:1.5\n").unwrap();

        let overrides = make_overrides_bytes(&[
            ("options.txt", b"fov:0.0\n"),
            ("config/test.toml", b"enabled = true\n"),
        ]);

        let (written, preserved) = apply_overrides_zip(&overrides, &tmp, false).unwrap();
        assert!(preserved);
        assert_eq!(written, 1);
        assert_eq!(fs::read_to_string(tmp.join("options.txt")).unwrap(), "fov:1.5\n");
        assert_eq!(
            fs::read_to_string(tmp.join("config/test.toml")).unwrap(),
            "enabled = true\n"
        );

        let (written2, preserved2) = apply_overrides_zip(&overrides, &tmp, true).unwrap();
        assert!(!preserved2);
        assert_eq!(written2, 1);
        assert_eq!(fs::read_to_string(tmp.join("options.txt")).unwrap(), "fov:0.0\n");

        let _ = fs::remove_dir_all(&tmp);
    }

    #[allow(dead_code)]
    fn _dummy_pack() -> PackMetadata {
        PackMetadata {
            name: "A".into(),
            slug: "a".into(),
            version: "1.2.0".into(),
            summary: "s".into(),
            author: "u".into(),
            minecraft_version: "1.20.1".into(),
            forge_version: "47.4.29".into(),
        }
    }
}
