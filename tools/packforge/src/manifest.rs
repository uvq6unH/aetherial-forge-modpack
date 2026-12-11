use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    Both,
    Client,
    Server,
}

impl Default for Side {
    fn default() -> Self {
        Side::Both
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ArtifactKind {
    Mod,
    ResourcePack,
    Shader,
}

impl Default for ArtifactKind {
    fn default() -> Self {
        ArtifactKind::Mod
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackConfig {
    pub pack: PackMetadata,
    #[serde(default)]
    pub mods: Vec<ModSpec>,
    #[serde(default)]
    pub maven_mods: Vec<MavenModSpec>,
    #[serde(default)]
    pub assets: Vec<AssetSpec>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackMetadata {
    pub name: String,
    pub slug: String,
    pub version: String,
    pub author: String,
    pub summary: String,
    pub minecraft_version: String,
    pub forge_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModSpec {
    pub slug: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub side: Side,
    #[serde(default)]
    pub pinned_version_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MavenModSpec {
    pub id: String,
    pub repo_url: String,
    pub group: String,
    pub artifact: String,
    pub version_prefix: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub side: Side,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetSpec {
    pub slug: String,
    pub kind: ArtifactKind,
    #[serde(default = "default_client_side")]
    pub side: Side,
}

fn default_client_side() -> Side {
    Side::Client
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackLock {
    pub pack: PackMetadata,
    pub resolved_count: usize,
    pub entries: Vec<LockedEntry>,
    #[serde(default)]
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LockedEntry {
    pub id: String,
    pub slug: String,
    pub name: String,
    pub source: String, // "modrinth" | "maven"
    pub kind: ArtifactKind,
    pub side: Side,
    pub category: String,
    pub version_id: String,
    pub version_number: String,
    pub file_name: String,
    pub download_url: String,
    pub sha512: Option<String>,
    pub sha1: Option<String>,
    pub size: u64,
    pub modrinth_cdn_allowed: bool,
    pub is_dependency: bool,
    #[serde(default)]
    pub required_dependencies: Vec<String>,
}

/// Modrinth `.mrpack` index.json schema
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MrpackIndex {
    pub format_version: u32,
    pub game: String,
    pub version_id: String,
    pub name: String,
    pub summary: String,
    pub files: Vec<MrpackFile>,
    pub dependencies: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MrpackFile {
    pub path: String,
    pub hashes: BTreeMap<String, String>,
    pub env: MrpackEnv,
    pub downloads: Vec<String>,
    pub file_size: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MrpackEnv {
    pub client: String,
    pub server: String,
}

/// CurseForge manifest.json schema
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurseForgeManifest {
    pub minecraft: CfMinecraft,
    pub manifest_type: String,
    pub manifest_version: u32,
    pub name: String,
    pub version: String,
    pub author: String,
    pub files: Vec<serde_json::Value>,
    pub overrides: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CfMinecraft {
    pub version: String,
    pub mod_loaders: Vec<CfModLoader>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CfModLoader {
    pub id: String,
    pub primary: bool,
}

