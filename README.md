# Aetherial Forge: Echoes of Steel & Arcane (1.20.1 Forge)

A curated **260-mod** Hybrid **Tech + Magic + RPG** progression modpack for **Minecraft 1.20.1 (Forge 47.4.29)**, built and verified with a custom **Rust CLI (`packforge`)**.

## Key Features
- **High Performance Client & Server:** Embeddium, Oculus, ModernFix, FerriteCore, Radium Reforged, ImmediatelyFast, EntityCulling, BadOptimizations, ServerCore, Spark, Chunky.
- **Fluid Combat & Animations:** Better Combat, playerAnimator, Entity Model Features (EMF), Entity Texture Features (ETF), **Fresh Animations (enabled by default)**, Not Enough Animations, First-Person Model, Sound Physics Remastered, plus pre-configured **Complementary Unbound** shader profile (toggled OFF by default for high baseline FPS).
- **5-Age Hybrid Progression:** Custom `KubeJS 6` + `LootJS` cross-mod recipe and boss-essence progression with custom 16x16 pixel-art item icons bridging Create, Ars Nouveau, Botania, Mekanism, Thermal, Powah, Mystical Agriculture, AE2, Ad Astra, and L_Ender's Cataclysm.
- **70+ Bilingual Quests & 4 Reward Tables:** 7 FTB Quests chapters (`Codex`, `Ages I–V`, `Boss Bounties`) in English (`en_us`) with optional Vietnamese Resource Pack (`Aetherial_VN_Pack` / `vi_vn`).
- **Co-op Multiplayer Ready:** FTB Chunks protection (`per_team` PvP, anti-explosion/griefing), reduced Ice & Fire dragon spawn griefing (`1500` block safe zone), instanced Lootr dungeon chests, and Simple Voice Chat.

## Quick Commands (`packforge`)

```powershell
# 1. Resolve all 260 mods & dependencies into pack.lock.json
cargo run --manifest-path tools\packforge\Cargo.toml -- resolve

# 2. Validate mod conflicts, side safety, JSON, KubeJS, FTB Quests SNBT, and EN/VI lang parity
cargo run --manifest-path tools\packforge\Cargo.toml -- lint

# 3. Build Modrinth .mrpack, CurseForge zip, and Dedicated Server zip into dist/
cargo run --manifest-path tools\packforge\Cargo.toml -- build

# 4. Boot-test the Dedicated Server headless on Java 17
cargo run --manifest-path tools\packforge\Cargo.toml -- test-server
```

## Recommended RAM & Java
- **Minecraft / Forge Requirement:** Java 17 (Eclipse Temurin 17 recommended).
- **Client RAM Allocation:** `8 GB` (`-Xms6G -Xmx8G`).
- **Dedicated Server RAM:** `6–10 GB` (pre-configured in `user_jvm_args.txt` inside the Server Pack).
