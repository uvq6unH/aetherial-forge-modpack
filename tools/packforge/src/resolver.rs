use crate::manifest::{
    ArtifactKind, LockedEntry, MavenModSpec, PackConfig, PackLock, Side,
};
use anyhow::{anyhow, Context, Result};
use quick_xml::events::Event;
use quick_xml::Reader;
use reqwest::blocking::Client;
use serde::Deserialize;
use sha1::Digest as _;
use sha2::Sha512;
use std::collections::{BTreeMap, HashSet, VecDeque};
use std::time::Duration;

const MODRINTH_API: &str = "https://api.modrinth.com/v2";

#[derive(Debug, Deserialize)]
struct MrProject {
    id: String,
    slug: String,
    title: String,
    #[serde(default)]
    client_side: String,
    #[serde(default)]
    server_side: String,
    #[serde(default)]
    project_type: String,
}

#[derive(Debug, Clone, Deserialize)]
struct MrVersion {
    id: String,
    version_number: String,
    #[serde(default)]
    version_type: String,
    #[serde(default)]
    files: Vec<MrVersionFile>,
    #[serde(default)]
    dependencies: Vec<MrDependency>,
    #[serde(default)]
    loaders: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct MrVersionFile {
    url: String,
    filename: String,
    primary: bool,
    size: u64,
    hashes: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Deserialize)]
struct MrDependency {
    project_id: Option<String>,
    version_id: Option<String>,
    dependency_type: String,
}

#[derive(Clone)]
struct QueueItem {
    id_or_slug: String,
    kind: ArtifactKind,
    requested_side: Side,
    category: String,
    pinned_version_id: Option<String>,
    is_dependency: bool,
}

pub fn build_http_client() -> Result<Client> {
    Client::builder()
        .user_agent("AetherialForge-Packforge/0.1.0 (https://github.com/aetherial-forge)")
        .connect_timeout(Duration::from_secs(20))
        .timeout(Duration::from_secs(300))
        .build()
        .context("Failed to create HTTP client")
}

pub fn resolve_pack(config: &PackConfig) -> Result<PackLock> {
    let client = build_http_client()?;
    let mut queue: VecDeque<QueueItem> = VecDeque::new();
    let mut resolved_by_id: BTreeMap<String, LockedEntry> = BTreeMap::new();
    let mut visited_slugs: HashSet<String> = HashSet::new();
    let mut warnings: Vec<String> = Vec::new();

    for m in &config.mods {
        queue.push_back(QueueItem {
            id_or_slug: m.slug.clone(),
            kind: ArtifactKind::Mod,
            requested_side: m.side.clone(),
            category: m.category.clone(),
            pinned_version_id: m.pinned_version_id.clone(),
            is_dependency: false,
        });
    }

    for a in &config.assets {
        queue.push_back(QueueItem {
            id_or_slug: a.slug.clone(),
            kind: a.kind.clone(),
            requested_side: a.side.clone(),
            category: "assets".to_string(),
            pinned_version_id: None,
            is_dependency: false,
        });
    }

    while let Some(item) = queue.pop_front() {
        let key_lower = item.id_or_slug.to_lowercase();
        if visited_slugs.contains(&key_lower) {
            // Upgrade side if a `both`/`server` mod depends on a previously `client`-marked lib
            if let Some(existing) = resolved_by_id
                .values_mut()
                .find(|e| e.id == item.id_or_slug || e.slug.eq_ignore_ascii_case(&item.id_or_slug))
            {
                if existing.side == Side::Client && item.requested_side != Side::Client {
                    existing.side = item.requested_side.clone();
                }
            }
            continue;
        }

        let project = match fetch_mr_project(&client, &item.id_or_slug) {
            Ok(p) => p,
            Err(e) => {
                if item.is_dependency {
                    warnings.push(format!(
                        "Could not resolve dependency '{}': {}",
                        item.id_or_slug, e
                    ));
                    continue;
                }
                return Err(e).with_context(|| format!("Failed to fetch project {}", item.id_or_slug));
            }
        };

        visited_slugs.insert(key_lower);
        visited_slugs.insert(project.id.to_lowercase());
        visited_slugs.insert(project.slug.to_lowercase());

        if let Some(existing) = resolved_by_id.get_mut(&project.id) {
            if existing.side == Side::Client && item.requested_side != Side::Client {
                existing.side = item.requested_side.clone();
            }
            continue;
        }

        let detected_kind = match project.project_type.as_str() {
            "resourcepack" => ArtifactKind::ResourcePack,
            "shader" => ArtifactKind::Shader,
            _ => item.kind.clone(),
        };

        let version = match pick_best_version(
            &client,
            &project.id,
            &config.pack.minecraft_version,
            &detected_kind,
            item.pinned_version_id.as_deref(),
        ) {
            Ok(v) => v,
            Err(e) => {
                if item.is_dependency {
                    warnings.push(format!(
                        "Skipping unresolved optional/transitive version for {} ({}): {}",
                        project.slug, project.id, e
                    ));
                    continue;
                }
                return Err(e).with_context(|| {
                    format!(
                        "No compatible 1.20.1 version found for {} ({})",
                        project.slug, project.id
                    )
                });
            }
        };

        let file = select_primary_file(&version.files).ok_or_else(|| {
            anyhow!(
                "Version {} of {} has no downloadable file",
                version.id,
                project.slug
            )
        })?;

        let effective_side = resolve_effective_side(
            &item.requested_side,
            &project.client_side,
            &project.server_side,
            &detected_kind,
        );

        let mut req_deps = Vec::new();
        for dep in &version.dependencies {
            if dep.dependency_type == "required" {
                if let Some(dep_proj_id) = &dep.project_id {
                    req_deps.push(dep_proj_id.clone());
                    queue.push_back(QueueItem {
                        id_or_slug: dep_proj_id.clone(),
                        kind: ArtifactKind::Mod,
                        requested_side: effective_side.clone(),
                        category: "library".to_string(),
                        pinned_version_id: dep.version_id.clone(),
                        is_dependency: true,
                    });
                }
            }
        }

        let cdn_allowed = is_modrinth_allowed_url(&file.url);
        let entry = LockedEntry {
            id: project.id.clone(),
            slug: project.slug.clone(),
            name: project.title,
            source: "modrinth".to_string(),
            kind: detected_kind,
            side: effective_side,
            category: item.category,
            version_id: version.id,
            version_number: version.version_number,
            file_name: file.filename.clone(),
            download_url: file.url.clone(),
            sha512: file.hashes.get("sha512").cloned(),
            sha1: file.hashes.get("sha1").cloned(),
            size: file.size,
            modrinth_cdn_allowed: cdn_allowed,
            is_dependency: item.is_dependency,
            required_dependencies: req_deps,
        };

        println!(
            "  [modrinth] {} ({}) -> {} [{}]",
            entry.slug,
            entry.version_number,
            entry.file_name,
            side_label(&entry.side)
        );
        resolved_by_id.insert(project.id, entry);
    }

    // Resolve Maven mods (FTB Quests, FTB Teams, FTB Library, FTB XMod Compat, etc.)
    for mm in &config.maven_mods {
        let entry = resolve_maven_mod(&client, mm)?;
        println!(
            "  [maven]    {} ({}) -> {} [{}]",
            entry.slug,
            entry.version_number,
            entry.file_name,
            side_label(&entry.side)
        );
        resolved_by_id.insert(entry.id.clone(), entry);
    }

    let entries: Vec<LockedEntry> = resolved_by_id.into_values().collect();
    let mod_count = entries
        .iter()
        .filter(|e| e.kind == ArtifactKind::Mod)
        .count();

    Ok(PackLock {
        pack: config.pack.clone(),
        resolved_count: mod_count,
        entries,
        warnings,
    })
}

fn side_label(side: &Side) -> &'static str {
    match side {
        Side::Both => "both",
        Side::Client => "client",
        Side::Server => "server",
    }
}

pub fn resolve_effective_side(
    requested: &Side,
    _mr_client_side: &str,
    mr_server_side: &str,
    kind: &ArtifactKind,
) -> Side {
    if *kind != ArtifactKind::Mod {
        return Side::Client;
    }
    if *requested == Side::Server {
        return Side::Server;
    }
    if *requested == Side::Client || mr_server_side == "unsupported" {
        return Side::Client;
    }
    Side::Both
}

pub fn is_modrinth_allowed_url(url: &str) -> bool {
    url.starts_with("https://cdn.modrinth.com/")
        || url.starts_with("https://github.com/")
        || url.starts_with("https://raw.githubusercontent.com/")
        || url.starts_with("https://gitlab.com/")
}

fn fetch_mr_project(client: &Client, id_or_slug: &str) -> Result<MrProject> {
    let url = format!("{}/project/{}", MODRINTH_API, id_or_slug);
    let resp = get_with_retry(client, &url)?;
    resp.json::<MrProject>()
        .with_context(|| format!("Invalid Modrinth project JSON for {}", id_or_slug))
}

fn pick_best_version(
    client: &Client,
    project_id: &str,
    mc_version: &str,
    kind: &ArtifactKind,
    pinned_version_id: Option<&str>,
) -> Result<MrVersion> {
    if let Some(vid) = pinned_version_id {
        let url = format!("{}/version/{}", MODRINTH_API, vid);
        if let Ok(resp) = get_with_retry(client, &url) {
            if let Ok(v) = resp.json::<MrVersion>() {
                return Ok(v);
            }
        }
    }

    let url = match kind {
        ArtifactKind::Mod => format!(
            "{}/project/{}/version?game_versions=[\"{}\"]&loaders=[\"forge\"]",
            MODRINTH_API, project_id, mc_version
        ),
        ArtifactKind::ResourcePack | ArtifactKind::Shader => format!(
            "{}/project/{}/version?game_versions=[\"{}\"]",
            MODRINTH_API, project_id, mc_version
        ),
    };

    let resp = get_with_retry(client, &url)?;
    let versions: Vec<MrVersion> = resp
        .json()
        .with_context(|| format!("Invalid versions JSON for {}", project_id))?;

    if versions.is_empty() {
        return Err(anyhow!(
            "Empty version list for {} on {}",
            project_id,
            mc_version
        ));
    }

    // Prefer release versions over beta/alpha, and for shaders prefer oculus/iris loaders
    let preferred = versions.iter().find(|v| {
        let type_ok = v.version_type == "release";
        let loader_ok = match kind {
            ArtifactKind::Shader => v
                .loaders
                .iter()
                .any(|l| l == "oculus" || l == "iris" || l == "minecraft"),
            _ => true,
        };
        type_ok && loader_ok
    });

    Ok(preferred
        .or_else(|| versions.first())
        .cloned()
        .ok_or_else(|| anyhow!("No matching version"))?)
}

fn select_primary_file(files: &[MrVersionFile]) -> Option<&MrVersionFile> {
    files
        .iter()
        .find(|f| f.primary)
        .or_else(|| files.first())
}

fn resolve_maven_mod(client: &Client, spec: &MavenModSpec) -> Result<LockedEntry> {
    let group_path = spec.group.replace('.', "/");
    let base_repo = spec.repo_url.trim_end_matches('/');
    let metadata_url = format!(
        "{}/{}/{}/maven-metadata.xml",
        base_repo, group_path, spec.artifact
    );
    let xml_text = get_with_retry(client, &metadata_url)?
        .text()
        .context("Failed to read maven-metadata.xml")?;

    let versions = parse_maven_versions(&xml_text)?;
    let chosen_version = versions
        .iter()
        .rev()
        .find(|v| v.starts_with(&spec.version_prefix))
        .ok_or_else(|| {
            anyhow!(
                "No Maven version matching prefix '{}' for {}:{}",
                spec.version_prefix,
                spec.group,
                spec.artifact
            )
        })?
        .clone();

    let file_name = format!("{}-{}.jar", spec.artifact, chosen_version);
    let jar_url = format!(
        "{}/{}/{}/{}/{}",
        base_repo, group_path, spec.artifact, chosen_version, file_name
    );

    // Fetch jar bytes once to determine exact size + SHA1 + SHA512
    let bytes = get_with_retry(client, &jar_url)?
        .bytes()
        .with_context(|| format!("Failed to download Maven jar {}", jar_url))?;
    let size = bytes.len() as u64;
    let sha1 = hex::encode(sha1::Sha1::digest(&bytes));
    let sha512 = hex::encode(Sha512::digest(&bytes));

    Ok(LockedEntry {
        id: spec.id.clone(),
        slug: spec.artifact.clone(),
        name: spec.id.clone(),
        source: "maven".to_string(),
        kind: ArtifactKind::Mod,
        side: spec.side.clone(),
        category: spec.category.clone(),
        version_id: chosen_version.clone(),
        version_number: chosen_version,
        file_name,
        download_url: jar_url,
        sha512: Some(sha512),
        sha1: Some(sha1),
        size,
        modrinth_cdn_allowed: false,
        is_dependency: false,
        required_dependencies: Vec::new(),
    })
}

pub fn parse_maven_versions(xml_text: &str) -> Result<Vec<String>> {
    let mut reader = Reader::from_str(xml_text);
    reader.config_mut().trim_text(true);
    let mut in_version = false;
    let mut versions = Vec::new();
    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) if e.name().as_ref() == b"version" => in_version = true,
            Ok(Event::End(e)) if e.name().as_ref() == b"version" => in_version = false,
            Ok(Event::Text(t)) if in_version => {
                versions.push(t.unescape()?.into_owned());
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(anyhow!("Malformed maven-metadata.xml: {}", e)),
            _ => {}
        }
        buf.clear();
    }
    Ok(versions)
}

pub fn get_with_retry(client: &Client, url: &str) -> Result<reqwest::blocking::Response> {
    let mut last_err = None;
    for attempt in 0..4 {
        match client.get(url).send() {
            Ok(resp) => {
                if resp.status().as_u16() == 429 {
                    std::thread::sleep(Duration::from_millis(1200 * (attempt + 1) as u64));
                    continue;
                }
                if resp.status().is_success() {
                    return Ok(resp);
                }
                last_err = Some(anyhow!("HTTP {} for {}", resp.status(), url));
                if resp.status().is_client_error() && resp.status().as_u16() != 408 {
                    break;
                }
            }
            Err(e) => {
                last_err = Some(anyhow!("Request failed for {}: {}", url, e));
            }
        }
        std::thread::sleep(Duration::from_millis(400 * (attempt + 1) as u64));
    }
    Err(last_err.unwrap_or_else(|| anyhow!("Unknown HTTP error for {}", url)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_maven_versions() {
        let xml = r#"<metadata><versioning><versions><version>2001.4.20</version><version>2001.4.22</version></versions></versioning></metadata>"#;
        let versions = parse_maven_versions(xml).unwrap();
        assert_eq!(versions, vec!["2001.4.20", "2001.4.22"]);
    }

    #[test]
    fn test_effective_side_client_only_detection() {
        assert_eq!(
            resolve_effective_side(&Side::Both, "required", "unsupported", &ArtifactKind::Mod),
            Side::Client
        );
        assert_eq!(
            resolve_effective_side(&Side::Both, "required", "required", &ArtifactKind::Mod),
            Side::Both
        );
        assert_eq!(
            resolve_effective_side(&Side::Both, "required", "required", &ArtifactKind::ResourcePack),
            Side::Client
        );
    }
}
