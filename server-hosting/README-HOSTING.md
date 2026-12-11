# Hosting an Aetherial Forge Dedicated Server

## Option A — Oracle Cloud Always Free (ARM64, 4 OCPU / 24 GB RAM — $0/month 24/7)
1. Create an Ampere A1 instance (`VM.Standard.A1.Flex`, 4 OCPU, 24 GB RAM, 100+ GB Boot Volume, Ubuntu 22.04/24.04).
2. In **Oracle Cloud Console -> Networking -> Virtual Cloud Networks -> Subnet -> Security Lists**, add two **Ingress Rules**:
   - `Source CIDR: 0.0.0.0/0`, `Protocol: TCP`, `Destination Port: 25565` (Minecraft)
   - `Source CIDR: 0.0.0.0/0`, `Protocol: UDP`, `Destination Port: 24454` (Simple Voice Chat)
3. SSH into the VM and run:
   ```bash
   git clone https://github.com/uvq6unH/aetherial-forge-modpack.git
   cd aetherial-forge-modpack/server-hosting
   sudo bash oracle-cloud-setup.sh
   sudo docker compose up -d --build
   sudo docker compose logs -f
   ```
4. Wait until you see `Done (...)! For help, type "help"`, then run the `pregen-chunky.txt` commands inside the console (`sudo docker attach aetherial-forge-server`, detach safely with `Ctrl+P` then `Ctrl+Q`).

## Option B — Any x86_64/ARM64 VPS with Docker Compose
1. Ensure Docker & Docker Compose are installed, and open `25565/TCP` and `24454/UDP`.
2. From `server-hosting/`, run:
   ```bash
   docker compose up -d --build
   docker compose logs -f
   ```
3. World saves, configs, and mods persist inside `./server-data/`.

## Option C — Bare-Metal Windows / Linux (Home PC or Local Server)
1. Install **Eclipse Temurin Java 17**.
2. Download `forge-1.20.1-47.4.29-installer.jar` and run `java -jar forge-1.20.1-47.4.29-installer.jar --installServer` inside an empty folder.
3. Extract `aetherial-forge-1.1.1-server.zip` into the same folder.
4. Accept EULA (`eula=true` in `eula.txt`) and launch `start-server.bat` (Windows) or `chmod +x start-server.sh && ./start-server.sh` (Linux).

## Pre-Generating World Chunks (Recommended for 260-Mod Multiplayer)
To eliminate exploration lag when multiple players travel in different directions, run the commands in `pregen-chunky.txt` inside the server console before opening the server.
