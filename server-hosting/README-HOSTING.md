# Hosting an Aetherial Forge Dedicated Server

## Option A — Docker Compose (Recommended)
1. Ensure Docker & Docker Compose are installed, and open firewall ports:
   - `25565/TCP` (Minecraft)
   - `24454/UDP` (Simple Voice Chat)
2. From `server-hosting/`, run:
   ```bash
   docker compose up -d --build
   docker compose logs -f
   ```
3. World saves, configs, and mods persist inside `./server-data/`.

## Option B — Bare-Metal Windows / Linux
1. Install **Eclipse Temurin Java 17**.
2. Download `forge-1.20.1-47.4.29-installer.jar` and run `java -jar forge-1.20.1-47.4.29-installer.jar --installServer` inside an empty folder.
3. Extract `aetherial-forge-1.1.1-server.zip` into the same folder.
4. Accept EULA (`eula=true` in `eula.txt`) and launch `start-server.bat` (Windows) or `chmod +x start-server.sh && ./start-server.sh` (Linux).

## Pre-Generating World Chunks (Recommended for 260-Mod Multiplayer)
To eliminate exploration lag when multiple players travel in different directions, run the commands in `pregen-chunky.txt` inside the server console (`docker attach aetherial-forge-server`) before opening the server.
