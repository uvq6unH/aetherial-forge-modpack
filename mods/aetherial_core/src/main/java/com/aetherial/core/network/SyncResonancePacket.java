package com.aetherial.core.network;

import com.aetherial.core.client.ClientResonanceCache;
import net.minecraft.network.FriendlyByteBuf;
import net.minecraftforge.api.distmarker.Dist;
import net.minecraftforge.fml.DistExecutor;
import net.minecraftforge.network.NetworkEvent;

import java.util.function.Supplier;

public class SyncResonancePacket {
    private final int tier;

    public SyncResonancePacket(int tier) {
        this.tier = tier;
    }

    public SyncResonancePacket(FriendlyByteBuf buf) {
        this.tier = buf.readVarInt();
    }

    public void toBytes(FriendlyByteBuf buf) {
        buf.writeVarInt(tier);
    }

    public void handle(Supplier<NetworkEvent.Context> ctx) {
        ctx.get().enqueueWork(() ->
                DistExecutor.unsafeRunWhenOn(Dist.CLIENT, () -> () -> ClientResonanceCache.setTier(tier))
        );
        ctx.get().setPacketHandled(true);
    }
}
