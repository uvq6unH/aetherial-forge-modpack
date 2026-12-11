package com.aetherial.core.compat.jei;

import com.aetherial.core.AetherialCoreMod;
import com.aetherial.core.recipe.AltarRecipe;
import com.aetherial.core.registry.ModRegistries;
import mezz.jei.api.constants.VanillaTypes;
import mezz.jei.api.gui.builder.IRecipeLayoutBuilder;
import mezz.jei.api.gui.drawable.IDrawable;
import mezz.jei.api.gui.drawable.IDrawableAnimated;
import mezz.jei.api.gui.ingredient.IRecipeSlotsView;
import mezz.jei.api.helpers.IGuiHelper;
import mezz.jei.api.recipe.IFocusGroup;
import mezz.jei.api.recipe.RecipeIngredientRole;
import mezz.jei.api.recipe.RecipeType;
import mezz.jei.api.recipe.category.IRecipeCategory;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.item.ItemStack;

public class AltarRecipeCategory implements IRecipeCategory<AltarRecipe> {
    public static final ResourceLocation UID = new ResourceLocation(AetherialCoreMod.MOD_ID, "altar_infusion");
    public static final RecipeType<AltarRecipe> RECIPE_TYPE = new RecipeType<>(UID, AltarRecipe.class);
    private static final ResourceLocation TEXTURE =
            new ResourceLocation(AetherialCoreMod.MOD_ID, "textures/gui/aetherial_altar.png");

    private final IDrawable background;
    private final IDrawable icon;
    private final IDrawableAnimated arrow;

    public AltarRecipeCategory(IGuiHelper guiHelper) {
        this.background = guiHelper.createDrawable(TEXTURE, 30, 10, 134, 68);
        this.icon = guiHelper.createDrawableItemStack(new ItemStack(ModRegistries.AETHERIAL_ALTAR.get()));
        this.arrow = guiHelper.createAnimatedRecipeArrow(40);
    }

    @Override
    public RecipeType<AltarRecipe> getRecipeType() {
        return RECIPE_TYPE;
    }

    @Override
    public Component getTitle() {
        return Component.translatable("jei.aetherial_core.altar_infusion");
    }

    @Override
    public IDrawable getBackground() {
        return background;
    }

    @Override
    public IDrawable getIcon() {
        return icon;
    }

    @Override
    public void setRecipe(IRecipeLayoutBuilder builder, AltarRecipe recipe, IFocusGroup focuses) {
        // Coordinates relative to background crop (30, 10)
        builder.addSlot(RecipeIngredientRole.INPUT, 26, 25).addIngredients(recipe.getCore());

        int[][] outerOffsets = {{26, 4}, {5, 25}, {47, 25}, {26, 46}};
        var outer = recipe.getOuterIngredients();
        for (int i = 0; i < outer.size() && i < 4; i++) {
            builder.addSlot(RecipeIngredientRole.INPUT, outerOffsets[i][0], outerOffsets[i][1])
                    .addIngredients(outer.get(i));
        }

        builder.addSlot(RecipeIngredientRole.OUTPUT, 108, 25)
                .addIngredient(VanillaTypes.ITEM_STACK, recipe.getResultPreview());
    }

    @Override
    public void draw(AltarRecipe recipe, IRecipeSlotsView slotsView, GuiGraphics guiGraphics, double mouseX, double mouseY) {
        arrow.draw(guiGraphics, 73, 25);
        var font = Minecraft.getInstance().font;
        Component fe = Component.translatable("jei.aetherial_core.energy", recipe.getEnergy());
        Component tier = Component.translatable("jei.aetherial_core.tier", recipe.getTier());
        guiGraphics.drawString(font, fe, 73, 5, 0xFF7BE8FF, false);
        guiGraphics.drawString(font, tier, 73, 52, 0xFFD9A7FF, false);
    }
}
