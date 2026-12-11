use crate::manifest::PackLock;
use crate::resolver::{build_http_client, get_with_retry};
use anyhow::{anyhow, Context, Result};
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};
use zip::ZipArchive;

pub fn find_java17() -> Result<PathBuf> {
    if let Ok(home) = std::env::var("JAVA_17_HOME") {
        let p = PathBuf::from(home).join("bin").join("java.exe");
        if p.exists() {
            return Ok(p);
        }
    }

    let search_roots = [
        r"C:\Program Files\Eclipse Adoptium",
        r"C:\Program Files\Java",
        r"C:\Program Files\Microsoft",
        r"C:\Program Files\BellSoft",
    ];
    for root in search_roots {
        let root_path = Path::new(root);
        if !root_path.exists() {
            continue;
        }
        if let Ok(entries) = fs::read_dir(root_path) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_lowercase();
                if name.contains("17") {
                    let exe = entry.path().join("bin").join("java.exe");
                    if exe.exists() {
                        return Ok(exe);
                    }
                }
            }
        }
    }

    Err(anyhow!(
        "Java 17 (Temurin 17) not found. Forge 1.20.1 requires Java 17."
    ))
}

pub fn run_server_test(
    lock: &PackLock,
    server_zip: &Path,
    cache_dir: &Path,
    work_dir: &Path,
    timeout_secs: u64,
) -> Result<()> {
    let java17 = find_java17()?;
    println!("Using Java 17: {}", java17.display());

    let forge_cache = cache_dir.join("forge");
    fs::create_dir_all(&forge_cache)?;
    fs::create_dir_all(work_dir)?;

    let mc = &lock.pack.minecraft_version;
    let fv = &lock.pack.forge_version;
    let installer_name = format!("forge-{}-{}-installer.jar", mc, fv);
    let installer_path = forge_cache.join(&installer_name);

    if !installer_path.exists() {
        let url = format!(
            "https://maven.minecraftforge.net/net/minecraftforge/forge/{}-{}/{}",
            mc, fv, installer_name
        );
        println!("Downloading Forge installer: {}", url);
        let client = build_http_client()?;
        let bytes = get_with_retry(&client, &url)?.bytes()?;
        fs::write(&installer_path, &bytes)?;
    }

    let win_args = work_dir
        .join("libraries/net/minecraftforge/forge")
        .join(format!("{}-{}", mc, fv))
        .join("win_args.txt");

    if !win_args.exists() {
        println!("Installing Forge {}-{} headless server...", mc, fv);
        let status = Command::new(&java17)
            .current_dir(work_dir)
            .arg("-jar")
            .arg(&installer_path)
            .arg("--installServer")
            .status()
            .context("Failed to execute Forge installer")?;
        if !status.success() {
            return Err(anyhow!("Forge installer failed with status {}", status));
        }
    }

    // Clean stale pack folders before extracting fresh Server Pack
    for dir in ["mods", "config", "defaultconfigs", "kubejs", "logs"] {
        let p = work_dir.join(dir);
        if p.exists() {
            fs::remove_dir_all(&p)?;
        }
    }

    println!("Extracting Server Pack {}...", server_zip.display());
    extract_zip(server_zip, work_dir)?;

    fs::write(work_dir.join("eula.txt"), "eula=true\n")?;
    // Adjust user_jvm_args.txt safely for test environment
    fs::write(
        work_dir.join("user_jvm_args.txt"),
        "-Xms4G\n-Xmx6G\n-XX:+UseG1GC\n-XX:+ParallelRefProcEnabled\n-XX:MaxGCPauseMillis=200\n",
    )?;

    println!("Booting Minecraft 1.20.1 Forge Dedicated Server (timeout {}s)...", timeout_secs);
    let win_args_rel = format!("@libraries/net/minecraftforge/forge/{}-{}/win_args.txt", mc, fv);
    let mut child = Command::new(&java17)
        .current_dir(work_dir)
        .arg("@user_jvm_args.txt")
        .arg(&win_args_rel)
        .arg("nogui")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("Failed to spawn Forge Dedicated Server")?;

    let stdout = child.stdout.take().unwrap();
    let stderr = child.stderr.take().unwrap();
    let mut stdin = child.stdin.take().unwrap();

    let (tx, rx) = mpsc::channel::<String>();
    let tx_out = tx.clone();
    std::thread::spawn(move || {
        let reader = BufReader::new(stdout);
        for line in reader.lines().map_while(Result::ok) {
            let _ = tx_out.send(line);
        }
    });
    std::thread::spawn(move || {
        let reader = BufReader::new(stderr);
        for line in reader.lines().map_while(Result::ok) {
            let _ = tx.send(format!("[STDERR] {}", line));
        }
    });

    let start = Instant::now();
    let mut booted = false;
    let mut fatal_errors: Vec<String> = Vec::new();
    let mut kubejs_errors: Vec<String> = Vec::new();

    while start.elapsed() < Duration::from_secs(timeout_secs) {
        match rx.recv_timeout(Duration::from_millis(500)) {
            Ok(line) => {
                if line.contains("ModLoadingException")
                    || line.contains("Missing or unsupported mandatory dependencies")
                    || line.contains("Mixin apply failed")
                    || line.contains("Failed to start the minecraft server")
                    || line.contains("This crash report has been saved to")
                {
                    fatal_errors.push(line.clone());
                    if line.contains("Failed to start the minecraft server") {
                        break;
                    }
                }
                if (line.contains("[KubeJS/")
                    || line.contains("[KubeJS Server/")
                    || line.contains("[KubeJS Startup/")
                    || line.contains("ScriptException"))
                    && (line.contains("/ERROR]") || line.contains("ScriptException"))
                {
                    kubejs_errors.push(line.clone());
                }
                if line.contains("ERROR")
                    || line.contains("KubeJS")
                    || line.contains("FTB")
                    || line.contains("ModLauncher running")
                    || line.contains("Preparing spawn area")
                    || line.contains("For help, type \"help\"")
                    || line.contains("Stopping server")
                {
                    println!("[server] {}", line);
                }
                if line.contains("For help, type \"help\"") && line.contains("Done (") {
                    booted = true;
                    println!("Server reached READY state! Sending 'stop'...");
                    let _ = stdin.write_all(b"stop\r\n");
                    let _ = stdin.flush();
                    break;
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                if let Some(status) = child.try_wait()? {
                    if !booted {
                        return Err(anyhow!(
                            "Server exited prematurely with status {} before reaching READY. Fatal errors: {:?}",
                            status,
                            fatal_errors
                        ));
                    }
                    break;
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }

    if !booted {
        let _ = child.kill();
        return Err(anyhow!(
            "Server did not finish booting within {}s. Fatal errors: {:?}",
            timeout_secs,
            fatal_errors
        ));
    }

    // Wait briefly for graceful shutdown
    let shutdown_deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < shutdown_deadline {
        if child.try_wait()?.is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(300));
    }
    let _ = child.kill();

    // Check KubeJS logs directly as well
    for kjs_log in ["logs/kubejs/startup.log", "logs/kubejs/server.log"] {
        let p = work_dir.join(kjs_log);
        if p.exists() {
            let txt = fs::read_to_string(&p)?;
            for line in txt.lines() {
                if line.contains("[ERR") || line.contains("ERROR") || line.contains("Exception") {
                    kubejs_errors.push(format!("{}: {}", kjs_log, line));
                }
            }
        }
    }

    if !fatal_errors.is_empty() {
        return Err(anyhow!("Fatal server errors detected: {:?}", fatal_errors));
    }
    if !kubejs_errors.is_empty() {
        return Err(anyhow!("KubeJS script errors detected: {:?}", kubejs_errors));
    }

    println!("Server boot verification PASSED with 0 fatal & 0 KubeJS errors!");
    Ok(())
}

fn extract_zip(zip_path: &Path, dest_dir: &Path) -> Result<()> {
    let f = File::open(zip_path)?;
    let mut archive = ZipArchive::new(f)?;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let out_path = match entry.enclosed_name() {
            Some(p) => dest_dir.join(p),
            None => continue,
        };
        if entry.is_dir() {
            fs::create_dir_all(&out_path)?;
        } else {
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent)?;
            }
            let mut out_file = File::create(&out_path)?;
            std::io::copy(&mut entry, &mut out_file)?;
        }
    }
    Ok(())
}

