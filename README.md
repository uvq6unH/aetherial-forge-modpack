# Aetherial Forge: Echoes of Steel & Arcane (1.20.1 Forge)

A curated **250+ mod** Hybrid **Tech + Magic + RPG** progression modpack for **Minecraft 1.20.1 (Forge 47.3.12)**, featuring:

- **High Performance Client & Server:** Embeddium, Oculus, ModernFix, FerriteCore, Radium Reforged, ImmediatelyFast, EntityCulling, BadOptimizations, ServerCore, Spark, Chunky.
- **Fluid Combat & Animations:** Better Combat, playerAnimator, Entity Model Features (EMF), Entity Texture Features (ETF), Fresh Animations, Not Enough Animations, First-Person Model, ItemPhysic Lite, Sound Physics Remastered.
- **5-Age Hybrid Progression:** Custom `KubeJS 6` + `LootJS` cross-mod recipe and boss-essence progression bridging Create, Ars Nouveau, Botania, Mekanism, Thermal, AE2, and L_Ender's Cataclysm.
- **Bilingual Quests & Lore:** FTB Quests chapters in English (`en_us`) with optional Vietnamese Resource Pack (`Aetherial_VN_Pack` / `vi_vn`).
- **Rust Build & Lint CLI (`packforge`):** Fast resolution, conflict/side/JSON/SNBT/JS/lang linting, packaging (`.mrpack`, CurseForge `.zip`, Dedicated Server `.zip`), and automated Java 17 Forge server boot verification.

## Quick Commands (`packforge`)

```powershell
# 1. Resolve all 250+ mods & dependencies into pack.lock.json
cargo run --manifest-path tools\packforge\Cargo.toml -- resolve

# 2. Validate mod conflicts, side safety, JSON, KubeJS, FTB Quests SNBT, and EN/VI lang parity
cargo run --manifest-path tools\packforge\Cargo.toml -- lint

# 3. Build Modrinth .mrpack, CurseForge zip, and Dedicated Server zip into dist/
cargo run --manifest-path tools\packforge\Cargo.toml -- build

# 4. Boot-test the Dedicated Server headless on Java 17
cargo run --manifest-path tools\packforge\Cargo.toml -- test-server
```

## Recommended RAM & Java
- **Minecraft / Forge Requirement:** Java 17 (Temurin 17 recommended).
- **Client RAM Allocation:** `8 GB` (`-Xms6G -Xmx8G`).
- **Dedicated Server RAM:** `6–10 GB` (pre-configured in `user_jvm_args.txt` inside the Server Pack).

