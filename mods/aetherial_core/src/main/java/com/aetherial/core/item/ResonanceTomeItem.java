package com.aetherial.core.item;

import com.aetherial.core.resonance.ResonanceEvents;
import com.aetherial.core.resonance.ResonanceProvider;
import net.minecraft.network.chat.Component;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.InteractionResultHolder;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.TooltipFlag;
import net.minecraft.world.level.Level;
import org.jetbrains.annotations.Nullable;

import java.util.List;

public class ResonanceTomeItem extends Item {
    public ResonanceTomeItem(Properties properties) {
        super(properties);
    }

    @Override
    public InteractionResultHolder<ItemStack> use(Level level, Player player, InteractionHand hand) {
        ItemStack stack = player.getItemInHand(hand);
        if (!level.isClientSide && player instanceof ServerPlayer sp) {
            ResonanceEvents.scanAndUpgradePlayer(sp);
            sp.getCapability(ResonanceProvider.RESONANCE_CAPABILITY).ifPresent(cap -> {
                int tier = cap.getTier();
                sp.sendSystemMessage(Component.translatable(
                        "msg.aetherial_core.tome_status",
                        tier,
                        tier * 2,
                        tier * 3,
                        tier,
                        tier * 3,
                        tier
                ));
            });
        }
        return InteractionResultHolder.sidedSuccess(stack, level.isClientSide);
    }

    @Override
    public void appendHoverText(ItemStack stack, @Nullable Level level, List<Component> tooltip, TooltipFlag flag) {
        tooltip.add(Component.translatable("item.aetherial_core.resonance_tome.tooltip"));
    }
}
