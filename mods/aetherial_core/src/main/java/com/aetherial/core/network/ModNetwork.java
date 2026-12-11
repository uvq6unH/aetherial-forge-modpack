package com.aetherial.core.network;

import com.aetherial.core.AetherialCoreMod;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.server.level.ServerPlayer;
import net.minecraftforge.network.NetworkDirection;
import net.minecraftforge.network.NetworkRegistry;
import net.minecraftforge.network.PacketDistributor;
import net.minecraftforge.network.simple.SimpleChannel;

public final class ModNetwork {
    private static final String PROTOCOL_VERSION = "1";
    private static SimpleChannel channel;
    private static int packetId = 0;

    private ModNetwork() {}

    public static void register() {
        channel = NetworkRegistry.ChannelBuilder
                .named(new ResourceLocation(AetherialCoreMod.MOD_ID, "messages"))
                .networkProtocolVersion(() -> PROTOCOL_VERSION)
                .clientAcceptedVersions(PROTOCOL_VERSION::equals)
                .serverAcceptedVersions(PROTOCOL_VERSION::equals)
                .simpleChannel();

        channel.messageBuilder(SyncResonancePacket.class, packetId++, NetworkDirection.PLAY_TO_CLIENT)
                .decoder(SyncResonancePacket::new)
                .encoder(SyncResonancePacket::toBytes)
                .consumerMainThread(SyncResonancePacket::handle)
                .add();
    }

    public static void sendToPlayer(ServerPlayer player, Object packet) {
        if (channel != null) {
            channel.send(PacketDistributor.PLAYER.with(() -> player), packet);
        }
    }
}
