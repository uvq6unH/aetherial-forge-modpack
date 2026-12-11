#!/usr/bin/env bash
set -euo pipefail

cd /server

if [ "${EULA:-FALSE}" != "TRUE" ] && [ "${EULA:-false}" != "true" ]; then
  echo "ERROR: Set EULA=TRUE to accept the Minecraft EULA (https://aka.ms/MinecraftEULA)."
  exit 1
fi
echo "eula=true" > eula.txt

WIN_OR_UNIX="libraries/net/minecraftforge/forge/${MC_VERSION}-${FORGE_VERSION}/unix_args.txt"
if [ ! -f "$WIN_OR_UNIX" ]; then
  INSTALLER="forge-${MC_VERSION}-${FORGE_VERSION}-installer.jar"
  echo "Downloading Forge ${MC_VERSION}-${FORGE_VERSION} installer..."
  curl -fSL -o "/tmp/${INSTALLER}" "https://maven.minecraftforge.net/net/minecraftforge/forge/${MC_VERSION}-${FORGE_VERSION}/${INSTALLER}"
  java -jar "/tmp/${INSTALLER}" --installServer
  rm -f "/tmp/${INSTALLER}"
fi

if [ ! -f ".pack_installed_${PACK_VERSION}" ]; then
  echo "Downloading Aetherial Forge Server Pack v${PACK_VERSION}..."
  curl -fSL -o /tmp/server-pack.zip "${SERVER_PACK_URL}"
  unzip -o /tmp/server-pack.zip -d /server
  rm -f /tmp/server-pack.zip
  touch ".pack_installed_${PACK_VERSION}"
fi

cat > user_jvm_args.txt <<EOF
-Xms${JVM_XMS}
-Xmx${JVM_XMX}
-XX:+UseG1GC
-XX:+ParallelRefProcEnabled
-XX:MaxGCPauseMillis=200
-XX:+UnlockExperimentalVMOptions
-XX:+DisableExplicitGC
-XX:+AlwaysPreTouch
-XX:G1NewSizePercent=30
-XX:G1MaxNewSizePercent=40
-XX:G1HeapRegionSize=8M
-XX:G1ReservePercent=20
-XX:G1HeapWastePercent=5
-XX:G1MixedGCCountTarget=4
-XX:InitiatingHeapOccupancyPercent=15
-XX:G1MixedGCLiveThresholdPercent=90
-XX:G1RSetUpdatingPauseTimePercent=5
-XX:SurvivorRatio=32
-XX:+PerfDisableSharedMem
-XX:MaxTenuringThreshold=1
EOF

exec java @user_jvm_args.txt "@${WIN_OR_UNIX}" nogui
