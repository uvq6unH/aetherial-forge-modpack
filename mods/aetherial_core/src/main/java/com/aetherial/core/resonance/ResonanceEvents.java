package com.aetherial.core.resonance;

import com.aetherial.core.AetherialCoreMod;
import com.aetherial.core.network.ModNetwork;
import com.aetherial.core.network.SyncResonancePacket;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.sounds.SoundEvents;
import net.minecraft.sounds.SoundSource;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.ai.attributes.Attribute;
import net.minecraft.world.entity.ai.attributes.AttributeInstance;
import net.minecraft.world.entity.ai.attributes.AttributeModifier;
import net.minecraft.world.entity.ai.attributes.Attributes;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraftforge.common.capabilities.RegisterCapabilitiesEvent;
import net.minecraftforge.event.AttachCapabilitiesEvent;
import net.minecraftforge.event.TickEvent;
import net.minecraftforge.event.entity.player.PlayerEvent;
import net.minecraftforge.eventbus.api.SubscribeEvent;
import net.minecraftforge.fml.common.Mod;
import net.minecraftforge.registries.ForgeRegistries;

import java.util.Map;
import java.util.UUID;

@Mod.EventBusSubscriber(modid = AetherialCoreMod.MOD_ID)
public final class ResonanceEvents {
    private static final ResourceLocation CAP_ID = new ResourceLocation(AetherialCoreMod.MOD_ID, "resonance");

    private static final UUID HEALTH_UUID = UUID.fromString("3e71b160-85f8-4510-80f3-f763be0b1001");
    private static final UUID SPEED_UUID = UUID.fromString("3e71b160-85f8-4510-80f3-f763be0b1002");
    private static final UUID TOUGHNESS_UUID = UUID.fromString("3e71b160-85f8-4510-80f3-f763be0b1003");
    private static final UUID ATK_SPD_UUID = UUID.fromString("3e71b160-85f8-4510-80f3-f763be0b1004");
    private static final UUID ATK_DMG_UUID = UUID.fromString("3e71b160-85f8-4510-80f3-f763be0b1005");

    private static final Map<ResourceLocation, Integer> CATALYST_TIERS = Map.of(
            new ResourceLocation("aetherial", "arcane_andesite_core"), 1,
            new ResourceLocation("aetherial", "runic_mana_matrix"), 2,
            new ResourceLocation("aetherial", "alchemical_alloy_frame"), 3,
            new ResourceLocation("aetherial", "cataclysmic_heart_shard"), 4,
            new ResourceLocation("aetherial", "aetherial_singularity"), 5
    );

    private ResonanceEvents() {}

    @SubscribeEvent
    public static void onAttachCapabilities(AttachCapabilitiesEvent<Entity> event) {
        if (event.getObject() instanceof Player) {
            if (!event.getObject().getCapability(ResonanceProvider.RESONANCE_CAPABILITY).isPresent()) {
                event.addCapability(CAP_ID, new ResonanceProvider());
            }
        }
    }

    @SubscribeEvent
    public static void onPlayerClone(PlayerEvent.Clone event) {
        event.getOriginal().reviveCaps();
        event.getOriginal().getCapability(ResonanceProvider.RESONANCE_CAPABILITY).ifPresent(oldCap ->
                event.getEntity().getCapability(ResonanceProvider.RESONANCE_CAPABILITY).ifPresent(newCap -> {
                    newCap.copyFrom(oldCap);
                    if (event.getEntity() instanceof ServerPlayer sp) {
                        applyAttributesAndSync(sp, newCap.getTier());
                    }
                })
        );
        event.getOriginal().invalidateCaps();
    }

    @SubscribeEvent
    public static void onPlayerLoggedIn(PlayerEvent.PlayerLoggedInEvent event) {
        if (event.getEntity() instanceof ServerPlayer sp) {
            sp.getCapability(ResonanceProvider.RESONANCE_CAPABILITY)
                    .ifPresent(cap -> applyAttributesAndSync(sp, cap.getTier()));
        }
    }

    @SubscribeEvent
    public static void onPlayerRespawn(PlayerEvent.PlayerRespawnEvent event) {
        if (event.getEntity() instanceof ServerPlayer sp) {
            sp.getCapability(ResonanceProvider.RESONANCE_CAPABILITY)
                    .ifPresent(cap -> applyAttributesAndSync(sp, cap.getTier()));
        }
    }

    @SubscribeEvent
    public static void onPlayerChangedDimension(PlayerEvent.PlayerChangedDimensionEvent event) {
        if (event.getEntity() instanceof ServerPlayer sp) {
            sp.getCapability(ResonanceProvider.RESONANCE_CAPABILITY)
                    .ifPresent(cap -> ModNetwork.sendToPlayer(sp, new SyncResonancePacket(cap.getTier())));
        }
    }

    @SubscribeEvent
    public static void onPlayerTick(TickEvent.PlayerTickEvent event) {
        if (event.phase != TickEvent.Phase.END || event.player.level().isClientSide) {
            return;
        }
        if (event.player.tickCount % 40 == 0 && event.player instanceof ServerPlayer sp) {
            scanAndUpgradePlayer(sp);
        }
    }

    public static void scanAndUpgradePlayer(ServerPlayer sp) {
        int highestFound = 0;
        for (int i = 0; i < sp.getInventory().getContainerSize(); i++) {
            ItemStack stack = sp.getInventory().getItem(i);
            if (stack.isEmpty()) continue;
            ResourceLocation id = ForgeRegistries.ITEMS.getKey(stack.getItem());
            if (id != null && CATALYST_TIERS.containsKey(id)) {
                highestFound = Math.max(highestFound, CATALYST_TIERS.get(id));
            }
        }
        if (highestFound > 0) {
            final int target = highestFound;
            sp.getCapability(ResonanceProvider.RESONANCE_CAPABILITY).ifPresent(cap -> {
                if (target > cap.getTier()) {
                    setPlayerTier(sp, target, true);
                }
            });
        }
    }

    public static void setPlayerTier(ServerPlayer sp, int tier, boolean announce) {
        int clamped = Math.max(0, Math.min(5, tier));
        sp.getCapability(ResonanceProvider.RESONANCE_CAPABILITY).ifPresent(cap -> {
            cap.setTier(clamped);
            applyAttributesAndSync(sp, clamped);
            if (announce && clamped > 0) {
                sp.level().playSound(null, sp.blockPosition(), SoundEvents.BEACON_ACTIVATE, SoundSource.PLAYERS, 0.7f, 1.25f);
                sp.sendSystemMessage(Component.translatable("msg.aetherial_core.tier_up", clamped,
                        Component.translatable("hud.aetherial_core.age" + clamped)));
            }
        });
    }

    public static void applyAttributesAndSync(ServerPlayer sp, int tier) {
        updateModifier(sp, Attributes.MAX_HEALTH, HEALTH_UUID, "aetherial_health", tier * 2.0, AttributeModifier.Operation.ADDITION);
        updateModifier(sp, Attributes.MOVEMENT_SPEED, SPEED_UUID, "aetherial_speed", tier * 0.03, AttributeModifier.Operation.MULTIPLY_TOTAL);
        updateModifier(sp, Attributes.ARMOR_TOUGHNESS, TOUGHNESS_UUID, "aetherial_toughness", tier * 1.0, AttributeModifier.Operation.ADDITION);
        updateModifier(sp, Attributes.ATTACK_SPEED, ATK_SPD_UUID, "aetherial_atk_spd", tier * 0.03, AttributeModifier.Operation.MULTIPLY_TOTAL);
        updateModifier(sp, Attributes.ATTACK_DAMAGE, ATK_DMG_UUID, "aetherial_atk_dmg", tier * 1.0, AttributeModifier.Operation.ADDITION);
        if (sp.getHealth() > sp.getMaxHealth()) {
            sp.setHealth(sp.getMaxHealth());
        }
        ModNetwork.sendToPlayer(sp, new SyncResonancePacket(tier));
    }

    private static void updateModifier(ServerPlayer sp, Attribute attr, UUID uuid, String name,
                                       double amount, AttributeModifier.Operation op) {
        AttributeInstance inst = sp.getAttribute(attr);
        if (inst == null) return;
        inst.removeModifier(uuid);
        if (amount > 0.0) {
            inst.addPermanentModifier(new AttributeModifier(uuid, name, amount, op));
        }
    }

    @Mod.EventBusSubscriber(modid = AetherialCoreMod.MOD_ID, bus = Mod.EventBusSubscriber.Bus.MOD)
    public static class ModBusEvents {
        @SubscribeEvent
        public static void onRegisterCapabilities(RegisterCapabilitiesEvent event) {
            event.register(ResonanceData.class);
        }
    }
}
