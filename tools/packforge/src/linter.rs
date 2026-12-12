use crate::manifest::{ArtifactKind, PackLock, Side};
use anyhow::{anyhow, Context, Result};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;
use walkdir::WalkDir;

#[derive(Debug, Default)]
pub struct LintReport {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    pub checked_files: usize,
}

impl LintReport {
    pub fn is_ok(&self) -> bool {
        self.errors.is_empty()
    }
}

pub fn lint_workspace(lock: &PackLock, modpack_dir: &Path) -> Result<LintReport> {
    let mut report = LintReport::default();

    lint_mod_lock(lock, &mut report);
    lint_json_files(modpack_dir, &mut report)?;
    lint_kubejs_scripts(&modpack_dir.join("kubejs"), &mut report)?;
    lint_ftb_quests(&modpack_dir.join("config/ftbquests/quests"), &mut report)?;
    lint_lang_parity(modpack_dir, &mut report)?;

    Ok(report)
}

pub fn lint_mod_lock(lock: &PackLock, report: &mut LintReport) {
    let slugs: HashSet<&str> = lock.entries.iter().map(|e| e.slug.as_str()).collect();
    let mut seen_filenames = HashSet::new();

    for entry in &lock.entries {
        if !seen_filenames.insert(entry.file_name.as_str()) {
            report
                .errors
                .push(format!("Duplicate mod filename in lockfile: {}", entry.file_name));
        }
        if entry.kind != ArtifactKind::Mod && entry.side != Side::Client {
            report.errors.push(format!(
                "Non-mod asset '{}' must have side=client",
                entry.slug
            ));
        }
    }

    // Mutually incompatible or known client-crashing mod pairs/mods
    let incompatible_pairs: &[(&str, &str, &str)] = &[
        ("radium", "canary", "Both are Lithium Forge ports and crash/conflict together"),
        ("embeddium", "rubidium", "Both replace Sodium rendering on Forge"),
        ("embeddium", "sodium", "Cannot mix Embeddium and Sodium"),
        ("embeddium", "textrues-embeddium-options", "Embeddium 0.3.31 marks textrues_embeddium_options [0.0.0-NOT-COMPATIBLE]"),
        ("modernfix", "rrls", "RRLS causes async resource-reload race crashes with ModernFix on 250+ modpacks"),
        ("modern-ui", "immediatelyfast", "ModernUI conflicts with ImmediatelyFast hud_batching/font_atlas_resizing unless heavily disabled"),
        ("oculus", "optifine", "Oculus is incompatible with OptiFine"),
        ("modernfix", "optifine", "OptiFine breaks ModernFix mixins"),
    ];

    for (a, b, reason) in incompatible_pairs {
        if slugs.contains(a) && slugs.contains(b) {
            report
                .errors
                .push(format!("Incompatible mods '{}' + '{}': {}", a, b, reason));
        }
    }

    for forbidden_prod in ["probejs", "cameraoverhaul", "particular-reforged", "loot-beams"] {
        if slugs.contains(forbidden_prod) {
            report.errors.push(format!(
                "Mod '{}' is blocked from production release due to client stability issues",
                forbidden_prod
            ));
        }
    }

    // Required companions
    if slugs.contains("kubejs") && (!slugs.contains("rhino") || !slugs.contains("architectury-api")) {
        report.errors.push("kubejs requires both rhino and architectury-api".to_string());
    }
    if slugs.contains("oculus") && !slugs.contains("embeddium") {
        report.errors.push("oculus requires embeddium on 1.20.1 Forge".to_string());
    }
    if slugs.contains("better-combat") && !slugs.contains("playeranimator") {
        report
            .errors
            .push("better-combat requires playeranimator".to_string());
    }

    let mod_count = lock
        .entries
        .iter()
        .filter(|e| e.kind == ArtifactKind::Mod)
        .count();
    if mod_count < 200 {
        report.warnings.push(format!(
            "Resolved mod count is {} (target scale is 250+ mods)",
            mod_count
        ));
    }
}

fn lint_json_files(modpack_dir: &Path, report: &mut LintReport) -> Result<()> {
    if !modpack_dir.exists() {
        report
            .errors
            .push(format!("Missing modpack directory: {}", modpack_dir.display()));
        return Ok(());
    }

    for entry in WalkDir::new(modpack_dir).into_iter().filter_map(|e| e.ok()) {
        if entry.file_type().is_file()
            && entry.path().extension().and_then(|s| s.to_str()) == Some("json")
        {
            report.checked_files += 1;
            let raw = fs::read_to_string(entry.path())
                .with_context(|| format!("Read JSON {}", entry.path().display()))?;
            if let Err(e) = serde_json::from_str::<Value>(&raw) {
                report.errors.push(format!(
                    "Invalid JSON in {}: {}",
                    entry.path().display(),
                    e
                ));
            }
        }
    }
    Ok(())
}

fn lint_kubejs_scripts(kubejs_dir: &Path, report: &mut LintReport) -> Result<()> {
    if !kubejs_dir.exists() {
        report
            .errors
            .push(format!("Missing kubejs directory: {}", kubejs_dir.display()));
        return Ok(());
    }

    for entry in WalkDir::new(kubejs_dir).into_iter().filter_map(|e| e.ok()) {
        if entry.file_type().is_file()
            && entry.path().extension().and_then(|s| s.to_str()) == Some("js")
        {
            report.checked_files += 1;
            let src = fs::read_to_string(entry.path())
                .with_context(|| format!("Read JS {}", entry.path().display()))?;
            if let Err(msg) = check_js_delimiters(&src) {
                report.errors.push(format!(
                    "JS syntax balance error in {}: {}",
                    entry.path().display(),
                    msg
                ));
            }
        }
    }
    Ok(())
}

pub fn check_js_delimiters(src: &str) -> std::result::Result<(), String> {
    let mut stack: Vec<char> = Vec::new();
    let chars: Vec<char> = src.chars().collect();
    let mut i = 0;
    let mut in_string: Option<char> = None;
    let mut in_line_comment = false;
    let mut in_block_comment = false;

    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();

        if in_line_comment {
            if c == '\n' {
                in_line_comment = false;
            }
            i += 1;
            continue;
        }
        if in_block_comment {
            if c == '*' && next == Some('/') {
                in_block_comment = false;
                i += 2;
                continue;
            }
            i += 1;
            continue;
        }
        if let Some(q) = in_string {
            if c == '\\' {
                i += 2;
                continue;
            }
            if c == q {
                in_string = None;
            }
            i += 1;
            continue;
        }

        if c == '/' && next == Some('/') {
            in_line_comment = true;
            i += 2;
            continue;
        }
        if c == '/' && next == Some('*') {
            in_block_comment = true;
            i += 2;
            continue;
        }
        if c == '"' || c == '\'' || c == '`' {
            in_string = Some(c);
            i += 1;
            continue;
        }

        match c {
            '{' | '(' | '[' => stack.push(c),
            '}' => {
                if stack.pop() != Some('{') {
                    return Err("Unmatched '}'".to_string());
                }
            }
            ')' => {
                if stack.pop() != Some('(') {
                    return Err("Unmatched ')'".to_string());
                }
            }
            ']' => {
                if stack.pop() != Some('[') {
                    return Err("Unmatched ']'".to_string());
                }
            }
            _ => {}
        }
        i += 1;
    }

    if let Some(q) = in_string {
        return Err(format!("Unterminated string literal ({})", q));
    }
    if in_block_comment {
        return Err("Unterminated block comment".to_string());
    }
    if let Some(open) = stack.pop() {
        return Err(format!("Unclosed delimiter '{}'", open));
    }
    Ok(())
}

fn lint_ftb_quests(quests_dir: &Path, report: &mut LintReport) -> Result<()> {
    if !quests_dir.exists() {
        report.warnings.push(format!(
            "FTB Quests directory not found yet: {}",
            quests_dir.display()
        ));
        return Ok(());
    }

    let mut all_ids: HashMap<String, String> = HashMap::new();
    let mut deps_to_verify: Vec<(String, String)> = Vec::new();

    for entry in WalkDir::new(quests_dir).into_iter().filter_map(|e| e.ok()) {
        if entry.file_type().is_file()
            && entry.path().extension().and_then(|s| s.to_str()) == Some("snbt")
        {
            report.checked_files += 1;
            let raw = fs::read_to_string(entry.path())
                .with_context(|| format!("Read SNBT {}", entry.path().display()))?;
            if let Err(e) = check_snbt_structure(&raw) {
                report.errors.push(format!(
                    "SNBT syntax error in {}: {}",
                    entry.path().display(),
                    e
                ));
            }
            let file_label = entry.path().display().to_string();
            for id in extract_snbt_ids(&raw) {
                if let Some(prev) = all_ids.insert(id.clone(), file_label.clone()) {
                    report.errors.push(format!(
                        "Duplicate FTB Quests ID '{}' in {} and {}",
                        id, prev, file_label
                    ));
                }
            }
            for dep in extract_snbt_dependencies(&raw) {
                deps_to_verify.push((dep, file_label.clone()));
            }
        }
    }

    for (dep, src) in deps_to_verify {
        if !all_ids.contains_key(&dep) {
            report.errors.push(format!(
                "FTB Quest dependency '{}' referenced in {} does not exist",
                dep, src
            ));
        }
    }
    Ok(())
}

pub fn check_snbt_structure(src: &str) -> std::result::Result<(), String> {
    let mut stack: Vec<char> = Vec::new();
    let chars: Vec<char> = src.chars().collect();
    let mut i = 0;
    let mut in_quotes = false;

    while i < chars.len() {
        let c = chars[i];
        if in_quotes {
            if c == '\\' {
                i += 2;
                continue;
            }
            if c == '"' {
                in_quotes = false;
            }
            i += 1;
            continue;
        }
        if c == '"' {
            in_quotes = true;
            i += 1;
            continue;
        }
        match c {
            '{' | '[' => stack.push(c),
            '}' => {
                if stack.pop() != Some('{') {
                    return Err("Unmatched '}' in SNBT".to_string());
                }
            }
            ']' => {
                if stack.pop() != Some('[') {
                    return Err("Unmatched ']' in SNBT".to_string());
                }
            }
            _ => {}
        }
        i += 1;
    }
    if in_quotes {
        return Err("Unterminated quote in SNBT".to_string());
    }
    if let Some(open) = stack.pop() {
        return Err(format!("Unclosed '{}' in SNBT", open));
    }
    Ok(())
}

pub fn extract_snbt_ids(src: &str) -> Vec<String> {
    let mut ids = Vec::new();
    let bytes = src.as_bytes();
    let mut i = 0;
    while i + 4 < bytes.len() {
        if &bytes[i..i + 3] == b"id:" {
            let prev_ok = i == 0 || matches!(bytes[i - 1], b' ' | b'\t' | b'\n' | b'\r' | b'{' | b',');
            if prev_ok {
                let mut j = i + 3;
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                if j < bytes.len() && bytes[j] == b'"' {
                    j += 1;
                    let start = j;
                    while j < bytes.len() && bytes[j] != b'"' {
                        j += 1;
                    }
                    if j > start && j < bytes.len() {
                        ids.push(src[start..j].to_string());
                        i = j + 1;
                        continue;
                    }
                }
            }
        }
        i += 1;
    }
    ids
}

pub fn extract_snbt_dependencies(src: &str) -> Vec<String> {
    let mut deps = Vec::new();
    let mut in_deps = false;
    for line in src.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("dependencies:") {
            if trimmed.contains('[') && trimmed.contains(']') {
                if let (Some(s), Some(e)) = (trimmed.find('['), trimmed.rfind(']')) {
                    for part in trimmed[s + 1..e].split(',') {
                        let id = part.trim().trim_matches('"');
                        if !id.is_empty() {
                            deps.push(id.to_string());
                        }
                    }
                }
            } else if trimmed.contains('[') {
                in_deps = true;
            }
            continue;
        }
        if in_deps {
            if trimmed.contains(']') {
                in_deps = false;
                continue;
            }
            let id = trimmed.trim_matches(',').trim().trim_matches('"');
            if !id.is_empty() {
                deps.push(id.to_string());
            }
        }
    }
    deps
}

fn lint_lang_parity(modpack_dir: &Path, report: &mut LintReport) -> Result<()> {
    let en_path = modpack_dir.join("kubejs/assets/aetherial/lang/en_us.json");
    let vi_path = modpack_dir.join("kubejs/assets/aetherial/lang/vi_vn.json");
    if !en_path.exists() || !vi_path.exists() {
        report.errors.push(format!(
            "Missing EN/VI lang files: {} / {}",
            en_path.display(),
            vi_path.display()
        ));
        return Ok(());
    }
    check_lang_pair(&en_path, &vi_path, report)?;

    let vn_pack_vi = modpack_dir.join("resourcepacks/Aetherial_VN_Pack/assets/aetherial/lang/vi_vn.json");
    if vn_pack_vi.exists() {
        check_lang_pair(&en_path, &vn_pack_vi, report)?;
    } else {
        report.errors.push(format!(
            "Missing optional Vietnamese resource pack lang file: {}",
            vn_pack_vi.display()
        ));
    }
    Ok(())
}

fn check_lang_pair(en_path: &Path, vi_path: &Path, report: &mut LintReport) -> Result<()> {
    let en: HashMap<String, String> = serde_json::from_str(&fs::read_to_string(en_path)?)
        .map_err(|e| anyhow!("Parse {}: {}", en_path.display(), e))?;
    let vi: HashMap<String, String> = serde_json::from_str(&fs::read_to_string(vi_path)?)
        .map_err(|e| anyhow!("Parse {}: {}", vi_path.display(), e))?;

    for k in en.keys() {
        if !vi.contains_key(k) {
            report.errors.push(format!(
                "Missing Vietnamese translation key '{}' in {}",
                k,
                vi_path.display()
            ));
        }
    }
    for k in vi.keys() {
        if !en.contains_key(k) {
            report.warnings.push(format!(
                "Extra key '{}' in {} not present in en_us.json",
                k,
                vi_path.display()
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::{LockedEntry, PackMetadata};

    #[test]
    fn test_js_balance_check() {
        assert!(check_js_delimiters("ServerEvents.recipes(e => { e.shaped('a', ['b']); })").is_ok());
        assert!(check_js_delimiters("const s = '{unclosed in string';").is_ok());
        assert!(check_js_delimiters("function f() { return [1, 2; }").is_err());
    }

    #[test]
    fn test_snbt_ids_and_deps() {
        let snbt = r#"{
            id: "1000000000000002"
            dependencies: ["1000000000000001"]
            tasks: [{ id: "1000000000000003" }]
        }"#;
        assert!(check_snbt_structure(snbt).is_ok());
        assert_eq!(
            extract_snbt_ids(snbt),
            vec!["1000000000000002", "1000000000000003"]
        );
        assert_eq!(extract_snbt_dependencies(snbt), vec!["1000000000000001"]);
    }

    #[test]
    fn test_conflict_detector_catches_radium_canary() {
        let lock = PackLock {
            pack: PackMetadata {
                name: "Test".into(),
                slug: "test".into(),
                version: "1.0.0".into(),
                author: "Test".into(),
                summary: "Test".into(),
                minecraft_version: "1.20.1".into(),
                forge_version: "47.3.12".into(),
            },
            resolved_count: 2,
            warnings: vec![],
            entries: vec![
                LockedEntry {
                    id: "1".into(),
                    slug: "radium".into(),
                    name: "Radium".into(),
                    source: "modrinth".into(),
                    kind: ArtifactKind::Mod,
                    side: Side::Both,
                    category: "perf".into(),
                    version_id: "v1".into(),
                    version_number: "1.0".into(),
                    file_name: "radium.jar".into(),
                    download_url: "https://cdn.modrinth.com/a.jar".into(),
                    sha512: None,
                    sha1: None,
                    size: 10,
                    modrinth_cdn_allowed: true,
                    is_dependency: false,
                    required_dependencies: vec![],
                },
                LockedEntry {
                    id: "2".into(),
                    slug: "canary".into(),
                    name: "Canary".into(),
                    source: "modrinth".into(),
                    kind: ArtifactKind::Mod,
                    side: Side::Both,
                    category: "perf".into(),
                    version_id: "v1".into(),
                    version_number: "1.0".into(),
                    file_name: "canary.jar".into(),
                    download_url: "https://cdn.modrinth.com/b.jar".into(),
                    sha512: None,
                    sha1: None,
                    size: 10,
                    modrinth_cdn_allowed: true,
                    is_dependency: false,
                    required_dependencies: vec![],
                },
            ],
        };
        let mut rep = LintReport::default();
        lint_mod_lock(&lock, &mut rep);
        assert!(!rep.is_ok());
    }
}
