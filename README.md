# Aetherial Forge: Echoes of Steel & Arcane (1.20.1 Forge)

A curated Hybrid **Tech + Magic + RPG** progression modpack for **Minecraft 1.20.1 (Forge 47.4.29)**, built and verified with a custom **Rust CLI (`packforge` & `aetherial-sync`)**.

## Key Features
- **High Performance Client & Server:** Embeddium, Oculus, ModernFix, FerriteCore, Radium Reforged, ImmediatelyFast, EntityCulling, BadOptimizations, ServerCore, Spark, Chunky — statically audited and runtime-verified for 1.20.1 compatibility.
- **Fluid Combat & Animations:** Better Combat, playerAnimator, Entity Model Features (EMF), Entity Texture Features (ETF), **Fresh Animations (enabled by default)**, Not Enough Animations, First-Person Model, Sound Physics Remastered, plus pre-configured **Complementary Unbound** shader profile (toggled OFF by default for high baseline FPS).
- **5-Age Hybrid Progression:** Custom `KubeJS 6` + `LootJS` cross-mod recipe and boss-essence progression with custom 16x16 pixel-art item icons bridging Create, Ars Nouveau, Botania, Mekanism, Thermal, Powah, Mystical Agriculture, AE2, Ad Astra, and L_Ender's Cataclysm.
- **72 Bilingual Quests & 4 Reward Tables:** 7 FTB Quests chapters (`Codex`, `Ages I–V`, `Boss Bounties`) in English (`en_us`) with optional Vietnamese Resource Pack (`Aetherial_VN_Pack` / `vi_vn`).
- **Co-op Multiplayer Ready (TLauncher + Whitelist):** `online-mode=false` + `white-list=true`, FTB Chunks protection, instanced Lootr dungeon chests, Simple Voice Chat, and low-ping VN VPS + FRP relay configs.

## Client Installation & Updates

### Option 1 — TLauncher / Standalone (Recommended: 1-Click Delta Updater `aetherial-sync.exe`)
1. In TLauncher, install/select **Forge 1.20.1 (47.4.29)**, allocate **8192 MB RAM** (`-Xmx8G`), and ensure **Java 17**.
2. Download **`aetherial-sync.exe`** from the [latest GitHub Release](https://github.com/uvq6unH/aetherial-forge-modpack/releases) and double-click it (defaults to `%APPDATA%\.minecraft`).
   - Automatically verifies existing mods via SHA-512, **deletes removed/conflicting `.jar` files**, downloads only new/changed mods from Modrinth CDN, and syncs configs/KubeJS/resourcepacks while keeping your local `options.txt`.
3. Alternatively, for offline sharing, extract **`aetherial-forge-1.2.0-tlauncher.zip`** directly into `%APPDATA%\.minecraft`.

### Option 2 — Modrinth App / Prism Launcher
Import **`aetherial-forge-1.2.0.mrpack`** from the latest GitHub Release directly into Modrinth App or Prism Launcher.

## Hosting & Low-Ping VN Setup
See [server-hosting/README-HOSTING.md](server-hosting/README-HOSTING.md) for:
- Whitelist commands (`/whitelist add <name>`)
- Direct Router Port Forwarding + [setup-windows-firewall.ps1](server-hosting/setup-windows-firewall.ps1)
- Low-ping VN VPS + FRP reverse tunnel ([frps.toml](server-hosting/frp/frps.toml) / [frpc.toml](server-hosting/frp/frpc.toml)) replacing high-latency relays.

## Quick Commands (`packforge`)

```powershell
# 1. Resolve all mods & dependencies into pack.lock.json
cargo run --manifest-path tools\packforge\Cargo.toml --bin packforge -- resolve

# 2. Validate mod conflicts, side safety, JSON, KubeJS, FTB Quests SNBT, and EN/VI lang parity
cargo run --manifest-path tools\packforge\Cargo.toml --bin packforge -- lint

# 3. Build .mrpack, CurseForge zip, Server zip, Overrides zip, and TLauncher zip into dist/
cargo run --manifest-path tools\packforge\Cargo.toml --bin packforge -- build

# 4. Boot-test the Dedicated Server headless on Java 17
cargo run --manifest-path tools\packforge\Cargo.toml --bin packforge -- test-server

# 5. Fast-sync a local Minecraft folder using pack.lock.json + overrides zip
cargo run --manifest-path tools\packforge\Cargo.toml --bin aetherial-sync -- --dir C:\path\to\.minecraft
```

## Recommended RAM & Java
- **Minecraft / Forge Requirement:** Java 17 (Eclipse Temurin 17 recommended).
- **Client RAM Allocation:** `8 GB` (`-Xms6G -Xmx8G`).
- **Dedicated Server RAM:** `6–10 GB` (pre-configured in `user_jvm_args.txt` inside the Server Pack).
