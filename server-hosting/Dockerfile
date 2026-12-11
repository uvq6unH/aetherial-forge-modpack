FROM eclipse-temurin:17-jre-jammy

RUN apt-get update && apt-get install -y --no-install-recommends curl unzip bash && rm -rf /var/lib/apt/lists/*

WORKDIR /server

ENV MC_VERSION=1.20.1
ENV FORGE_VERSION=47.4.29
ENV PACK_VERSION=1.1.1
ENV SERVER_PACK_URL="https://github.com/uvq6unH/aetherial-forge-modpack/releases/download/v${PACK_VERSION}/aetherial-forge-${PACK_VERSION}-server.zip"
ENV EULA=FALSE
ENV JVM_XMS=6G
ENV JVM_XMX=8G

COPY entrypoint.sh /usr/local/bin/entrypoint.sh
RUN chmod +x /usr/local/bin/entrypoint.sh

EXPOSE 25565/tcp
EXPOSE 24454/udp

ENTRYPOINT ["/usr/local/bin/entrypoint.sh"]
