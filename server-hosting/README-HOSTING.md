# Hosting an Aetherial Forge Dedicated Server (TLauncher + Low-Ping VN Guide)

## 1. Whitelist & TLauncher Security (Important!)
`server.properties` ships with:
- `online-mode=false` (allows both **TLauncher** and Premium accounts to join)
- `white-list=true` and `enforce-whitelist=true` (blocks strangers from joining with fake names)

In the server console, whitelist your exact in-game usernames before friends join:
```text
whitelist add TenCuaBan
whitelist add TenBanBe1
whitelist reload
```

---

## 2. Launching the Server

### Option A — Bare-Metal Windows / Linux (Recommended for Home Host)
1. Install **Eclipse Temurin Java 17**.
2. Download `forge-1.20.1-47.4.29-installer.jar` and run:
   ```powershell
   java -jar forge-1.20.1-47.4.29-installer.jar --installServer
   ```
3. Extract `aetherial-forge-1.2.0-server.zip` into the same folder.
4. Accept EULA (`eula=true` in `eula.txt`) and launch `start-server.bat` (Windows) or `./start-server.sh` (Linux).

### Option B — Docker Compose (Linux / VPS)
1. Ensure Docker & Docker Compose are installed.
2. From `server-hosting/`, run:
   ```bash
   docker compose up -d --build
   docker compose logs -f
   ```
3. World saves, configs, and mods persist inside `./server-data/`.

---

## 3. Low-Ping Networking (Replacing Playit.gg 300ms+ & Broken Radmin VPN)

### Method 1 — Direct Router Port Forwarding (Free, ~5–20 ms in VN)
Works if your home ISP gives you a real public IPv4 (not behind CGNAT).
1. On Windows Host PC, run `setup-windows-firewall.ps1` as Administrator (opens `25565/TCP` + `24454/UDP` and prints your LAN IP + Public IP).
2. Log into your router admin page (`192.168.1.1`) -> **NAT / Port Forwarding** and forward:
   - `25565` TCP -> `<Host LAN IP>:25565` (Minecraft)
   - `24454` UDP -> `<Host LAN IP>:24454` (Simple Voice Chat)
3. Check Router **WAN IP** vs the Public IP printed by the script: if they match, friends join `<Public IP>:25565` directly! If they differ (CGNAT, common on VNPT/FPT/Viettel mobile/fiber), use **Method 2**.

### Method 2 — Vietnam VPS + FRP Tunnel (~10–30 ms, Bypass CGNAT, No VPN on Friends' PCs)
Your home PC runs the heavy 8 GB RAM modpack server; a cheap **512 MB – 1 GB VN VPS** (~50k–100k VND/mo, HN/HCM) acts purely as a public low-ping relay using **FRP** (`frp/` folder included):
1. **On the VN VPS:**
   - Open ports `7000/tcp`, `25565/tcp`, `24454/udp` (`ufw allow 7000/tcp && ufw allow 25565/tcp && ufw allow 24454/udp`).
   - Edit `frp/frps.toml` to set a strong `auth.token`, download FRP (`frps`), and run:
     ```bash
     ./frps -c frps.toml
     ```
2. **On your Windows Home Host PC:**
   - Edit `frp/frpc.toml` with `serverAddr = "<YOUR_VN_VPS_IP>"` and the same `auth.token`.
   - Download Windows FRP (`frpc.exe`) and run alongside `start-server.bat`:
     ```powershell
     .\frpc.exe -c frpc.toml
     ```
3. **Friends connect to:** `<YOUR_VN_VPS_IP>:25565` (Simple Voice Chat UDP works automatically, ping 10–30 ms!).

---

## 4. Pre-Generating World Chunks (Recommended Before Opening)
To eliminate exploration lag when multiple players travel in different directions, run the commands in `pregen-chunky.txt` inside the server console before opening.
