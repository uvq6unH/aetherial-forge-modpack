#!/usr/bin/env bash
set -euo pipefail

# Oracle Cloud Always Free (Ubuntu 22.04/24.04 ARM64) setup script for Aetherial Forge
if [ "$(id -u)" -ne 0 ]; then
  echo "Please run with sudo: sudo bash oracle-cloud-setup.sh"
  exit 1
fi

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

echo "[1/4] Updating apt and installing Docker..."
apt-get update -y
apt-get install -y ca-certificates curl gnupg iptables-persistent netfilter-persistent

if ! command -v docker >/dev/null 2>&1; then
  curl -fsSL https://get.docker.com | sh
fi
systemctl enable --now docker

if [ -n "${SUDO_USER:-}" ]; then
  usermod -aG docker "$SUDO_USER" || true
fi

echo "[2/4] Opening Minecraft (25565/tcp) & Simple Voice Chat (24454/udp) in Oracle iptables..."
# Insert before Oracle's default REJECT rule if present, otherwise insert at position 1
for spec in "tcp 25565" "udp 24454"; do
  proto="${spec%% *}"
  port="${spec##* }"
  if ! iptables -C INPUT -p "$proto" -m state --state NEW -m "$proto" --dport "$port" -j ACCEPT 2>/dev/null; then
    iptables -I INPUT 1 -p "$proto" -m state --state NEW -m "$proto" --dport "$port" -j ACCEPT
  fi
done
netfilter-persistent save

echo "[3/4] Writing .env tuned for Oracle Always Free 24GB RAM (8G-12G JVM)..."
cat > "${SCRIPT_DIR}/.env" <<'EOF'
JVM_XMS=8G
JVM_XMX=12G
PACK_VERSION=1.1.1
EOF

echo "[4/4] Setup complete!"
echo "IMPORTANT: Also add Ingress Rules in Oracle Cloud Console -> Networking -> VCN -> Security Lists:"
echo "  - Source CIDR: 0.0.0.0/0 | IP Protocol: TCP | Destination Port: 25565"
echo "  - Source CIDR: 0.0.0.0/0 | IP Protocol: UDP | Destination Port: 24454"
echo ""
echo "Then launch the server from ${SCRIPT_DIR}:"
echo "  sudo docker compose up -d --build"
echo "  sudo docker compose logs -f"
