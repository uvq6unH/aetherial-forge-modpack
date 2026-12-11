package com.aetherial.core.client;

import com.aetherial.core.AetherialCoreMod;
import com.aetherial.core.menu.AetherialAltarMenu;
import com.mojang.blaze3d.systems.RenderSystem;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.screens.inventory.AbstractContainerScreen;
import net.minecraft.client.renderer.GameRenderer;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.entity.player.Inventory;

public class AetherialAltarScreen extends AbstractContainerScreen<AetherialAltarMenu> {
    private static final ResourceLocation TEXTURE =
            new ResourceLocation(AetherialCoreMod.MOD_ID, "textures/gui/aetherial_altar.png");

    public AetherialAltarScreen(AetherialAltarMenu menu, Inventory playerInv, Component title) {
        super(menu, playerInv, title);
        this.imageWidth = 176;
        this.imageHeight = 166;
        this.inventoryLabelY = 73;
    }

    @Override
    protected void renderBg(GuiGraphics guiGraphics, float partialTick, int mouseX, int mouseY) {
        RenderSystem.setShader(GameRenderer::getPositionTexShader);
        RenderSystem.setShaderColor(1.0f, 1.0f, 1.0f, 1.0f);
        int x = (width - imageWidth) / 2;
        int y = (height - imageHeight) / 2;

        guiGraphics.blit(TEXTURE, x, y, 0, 0, imageWidth, imageHeight);

        // Progress arrow (103, 36) from sprite (176, 0)
        if (menu.isCrafting()) {
            int arrowW = menu.getScaledProgress();
            guiGraphics.blit(TEXTURE, x + 103, y + 36, 176, 0, arrowW, 16);
        }

        // Energy bar (12, 16) size 10x44 from sprite (176, 20)
        int energyH = menu.getScaledEnergy();
        if (energyH > 0) {
            int offset = 44 - energyH;
            guiGraphics.blit(TEXTURE, x + 12, y + 16 + offset, 176, 20 + offset, 10, energyH);
        }
    }

    @Override
    public void render(GuiGraphics guiGraphics, int mouseX, int mouseY, float partialTick) {
        renderBackground(guiGraphics);
        super.render(guiGraphics, mouseX, mouseY, partialTick);
        renderTooltip(guiGraphics, mouseX, mouseY);

        int x = (width - imageWidth) / 2;
        int y = (height - imageHeight) / 2;
        if (mouseX >= x + 11 && mouseX <= x + 23 && mouseY >= y + 15 && mouseY <= y + 61) {
            guiGraphics.renderTooltip(this.font,
                    Component.literal(menu.getEnergy() + " / " + menu.getMaxEnergy() + " FE"),
                    mouseX, mouseY);
        }
    }
}
