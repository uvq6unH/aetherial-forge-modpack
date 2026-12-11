package com.aetherial.core.command;

import com.aetherial.core.AetherialCoreMod;
import com.aetherial.core.resonance.ResonanceEvents;
import com.aetherial.core.resonance.ResonanceProvider;
import com.mojang.brigadier.arguments.IntegerArgumentType;
import net.minecraft.commands.Commands;
import net.minecraft.commands.arguments.EntityArgument;
import net.minecraft.network.chat.Component;
import net.minecraft.server.level.ServerPlayer;
import net.minecraftforge.event.RegisterCommandsEvent;
import net.minecraftforge.eventbus.api.SubscribeEvent;
import net.minecraftforge.fml.common.Mod;

@Mod.EventBusSubscriber(modid = AetherialCoreMod.MOD_ID)
public final class AetherialCommand {
    private AetherialCommand() {}

    @SubscribeEvent
    public static void onRegisterCommands(RegisterCommandsEvent event) {
        event.getDispatcher().register(
                Commands.literal("aetherial")
                        .then(Commands.literal("resonance")
                                .then(Commands.literal("get")
                                        .executes(ctx -> {
                                            ServerPlayer sp = ctx.getSource().getPlayerOrException();
                                            sp.getCapability(ResonanceProvider.RESONANCE_CAPABILITY).ifPresent(cap ->
                                                    ctx.getSource().sendSuccess(() -> Component.literal(
                                                            "Resonance Tier for " + sp.getName().getString() + ": " + cap.getTier() + "/5"), false)
                                            );
                                            return 1;
                                        })
                                        .then(Commands.argument("player", EntityArgument.player())
                                                .requires(src -> src.hasPermission(2))
                                                .executes(ctx -> {
                                                    ServerPlayer target = EntityArgument.getPlayer(ctx, "player");
                                                    target.getCapability(ResonanceProvider.RESONANCE_CAPABILITY).ifPresent(cap ->
                                                            ctx.getSource().sendSuccess(() -> Component.literal(
                                                                    "Resonance Tier for " + target.getName().getString() + ": " + cap.getTier() + "/5"), false)
                                                    );
                                                    return 1;
                                                })))
                                .then(Commands.literal("set")
                                        .requires(src -> src.hasPermission(2))
                                        .then(Commands.argument("player", EntityArgument.player())
                                                .then(Commands.argument("tier", IntegerArgumentType.integer(0, 5))
                                                        .executes(ctx -> {
                                                            ServerPlayer target = EntityArgument.getPlayer(ctx, "player");
                                                            int tier = IntegerArgumentType.getInteger(ctx, "tier");
                                                            ResonanceEvents.setPlayerTier(target, tier, false);
                                                            ctx.getSource().sendSuccess(() -> Component.literal(
                                                                    "Set Resonance Tier for " + target.getName().getString() + " to " + tier), true);
                                                            return 1;
                                                        })))))
        );
    }
}
