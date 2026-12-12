use packforge::{builder, linter, manifest, resolver, server_tester};

use anyhow::{anyhow, Context, Result};
use clap::{Parser, Subcommand};
use manifest::{PackConfig, PackLock};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Parser)]
#[command(name = "packforge", version, about = "Rust build/lint/test CLI for Aetherial Forge")]
struct Cli {
    #[arg(long, default_value = ".")]
    root: PathBuf,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Resolve pack.toml mods & dependencies from Modrinth + FTB Maven into pack.lock.json
    Resolve,
    /// Validate mod compatibility, side safety, JSON, KubeJS, FTB Quests SNBT, and EN/VI lang parity
    Lint,
    /// Download verified jars and build .mrpack, CurseForge zip, and Dedicated Server zip
    Build,
    /// Install Forge 1.20.1 server on Java 17 and boot-test the Server Pack headless
    TestServer {
        #[arg(long, default_value_t = 300)]
        timeout: u64,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let raw_root = fs::canonicalize(&cli.root).unwrap_or(cli.root);
    let root_str = raw_root.to_string_lossy();
    let root = PathBuf::from(root_str.strip_prefix(r"\\?\").unwrap_or(&root_str));
    let pack_toml = root.join("pack.toml");
    let lock_path = root.join("pack.lock.json");
    let modpack_dir = root.join("modpack");
    let cache_dir = root.join(".cache");
    let dist_dir = root.join("dist");
    let test_server_dir = root.join(".test-server");

    match cli.command {
        Commands::Resolve => {
            let raw = fs::read_to_string(&pack_toml)
                .with_context(|| format!("Failed to read {}", pack_toml.display()))?;
            let config: PackConfig = toml::from_str(&raw)?;
            println!("Resolving '{}' ({} + Forge {})...", config.pack.name, config.pack.minecraft_version, config.pack.forge_version);
            let lock = resolver::resolve_pack(&config)?;
            fs::write(&lock_path, serde_json::to_string_pretty(&lock)?)?;
            println!(
                "Resolved {} mods ({} total entries incl. packs) -> {}",
                lock.resolved_count,
                lock.entries.len(),
                lock_path.display()
            );
            if !lock.warnings.is_empty() {
                for w in &lock.warnings {
                    println!("  [WARN] {}", w);
                }
            }
        }
        Commands::Lint => {
            let lock = load_lock(&lock_path)?;
            let report = linter::lint_workspace(&lock, &modpack_dir)?;
            println!(
                "Lint checked {} files | {} warnings | {} errors",
                report.checked_files,
                report.warnings.len(),
                report.errors.len()
            );
            for w in &report.warnings {
                println!("  [WARN] {}", w);
            }
            for e in &report.errors {
                eprintln!("  [ERROR] {}", e);
            }
            if !report.is_ok() {
                return Err(anyhow!("Lint failed with {} error(s)", report.errors.len()));
            }
        }
        Commands::Build => {
            let lock = load_lock(&lock_path)?;
            let report = linter::lint_workspace(&lock, &modpack_dir)?;
            if !report.is_ok() {
                for e in &report.errors {
                    eprintln!("  [ERROR] {}", e);
                }
                return Err(anyhow!("Refusing to build: lint failed"));
            }
            let outputs = builder::build_all(&lock, &modpack_dir, &cache_dir.join("downloads"), &dist_dir)?;
            println!("Build complete:");
            println!("  Modrinth:   {}", outputs.mrpack_path.display());
            println!("  CurseForge: {}", outputs.curseforge_path.display());
            println!("  Server:     {}", outputs.server_pack_path.display());
            println!("  Overrides:  {}", outputs.overrides_path.display());
            println!("  TLauncher:  {}", outputs.tlauncher_path.display());
        }
        Commands::TestServer { timeout } => {
            let lock = load_lock(&lock_path)?;
            let server_zip = dist_dir.join(format!("{}-{}-server.zip", lock.pack.slug, lock.pack.version));
            if !server_zip.exists() {
                return Err(anyhow!(
                    "Server pack not found at {}. Run `packforge build` first.",
                    server_zip.display()
                ));
            }
            server_tester::run_server_test(&lock, &server_zip, &cache_dir, &test_server_dir, timeout)?;
        }
    }

    Ok(())
}

fn load_lock(path: &Path) -> Result<PackLock> {
    let raw = fs::read_to_string(path)
        .with_context(|| format!("Failed to read {}. Run `packforge resolve` first.", path.display()))?;
    serde_json::from_str(&raw).context("Invalid pack.lock.json")
}

