package com.aetherial.core.client;

import net.minecraft.client.Minecraft;
import net.minecraft.network.chat.Component;
import net.minecraftforge.client.gui.overlay.IGuiOverlay;

public final class ResonanceHudOverlay {
    public static final IGuiOverlay HUD = (gui, guiGraphics, partialTick, screenWidth, screenHeight) -> {
        Minecraft mc = Minecraft.getInstance();
        if (mc.player == null || mc.options.hideGui || mc.options.renderDebug) {
            return;
        }
        int tier = ClientResonanceCache.getTier();
        if (tier <= 0) {
            return;
        }
        String label = Component.translatable("hud.aetherial_core.age" + tier).getString();
        String badge = "✦ " + label + " [T" + tier + "]";
        int textW = mc.font.width(badge);
        int x = 8;
        int y = screenHeight - 20;
        guiGraphics.fill(x - 3, y - 2, x + textW + 4, y + 11, 0x99140F22);
        guiGraphics.drawString(mc.font, badge, x, y, 0xFF7BE8FF, true);
    };

    private ResonanceHudOverlay() {}
}
