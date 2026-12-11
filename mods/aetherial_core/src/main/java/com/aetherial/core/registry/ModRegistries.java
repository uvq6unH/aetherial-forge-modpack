package com.aetherial.core.registry;

import com.aetherial.core.AetherialCoreMod;
import com.aetherial.core.block.AetherialAltarBlock;
import com.aetherial.core.block.AetherialAltarBlockEntity;
import com.aetherial.core.item.ResonanceTomeItem;
import com.aetherial.core.menu.AetherialAltarMenu;
import com.aetherial.core.recipe.AltarRecipe;
import net.minecraft.core.registries.Registries;
import net.minecraft.network.chat.Component;
import net.minecraft.world.inventory.MenuType;
import net.minecraft.world.item.BlockItem;
import net.minecraft.world.item.CreativeModeTab;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.crafting.RecipeSerializer;
import net.minecraft.world.item.crafting.RecipeType;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.SoundType;
import net.minecraft.world.level.block.entity.BlockEntityType;
import net.minecraft.world.level.block.state.BlockBehaviour;
import net.minecraft.world.level.material.MapColor;
import net.minecraftforge.common.extensions.IForgeMenuType;
import net.minecraftforge.eventbus.api.IEventBus;
import net.minecraftforge.registries.DeferredRegister;
import net.minecraftforge.registries.ForgeRegistries;
import net.minecraftforge.registries.RegistryObject;

public final class ModRegistries {
    public static final DeferredRegister<Block> BLOCKS =
            DeferredRegister.create(ForgeRegistries.BLOCKS, AetherialCoreMod.MOD_ID);
    public static final DeferredRegister<Item> ITEMS =
            DeferredRegister.create(ForgeRegistries.ITEMS, AetherialCoreMod.MOD_ID);
    public static final DeferredRegister<CreativeModeTab> TABS =
            DeferredRegister.create(Registries.CREATIVE_MODE_TAB, AetherialCoreMod.MOD_ID);
    public static final DeferredRegister<BlockEntityType<?>> BLOCK_ENTITIES =
            DeferredRegister.create(ForgeRegistries.BLOCK_ENTITY_TYPES, AetherialCoreMod.MOD_ID);
    public static final DeferredRegister<MenuType<?>> MENUS =
            DeferredRegister.create(ForgeRegistries.MENU_TYPES, AetherialCoreMod.MOD_ID);
    public static final DeferredRegister<RecipeType<?>> RECIPE_TYPES =
            DeferredRegister.create(ForgeRegistries.RECIPE_TYPES, AetherialCoreMod.MOD_ID);
    public static final DeferredRegister<RecipeSerializer<?>> RECIPE_SERIALIZERS =
            DeferredRegister.create(ForgeRegistries.RECIPE_SERIALIZERS, AetherialCoreMod.MOD_ID);

    public static final RegistryObject<Block> AETHERIAL_ALTAR = BLOCKS.register("aetherial_altar",
            () -> new AetherialAltarBlock(BlockBehaviour.Properties.of()
                    .mapColor(MapColor.COLOR_PURPLE)
                    .strength(4.5f, 1200.0f)
                    .requiresCorrectToolForDrops()
                    .sound(SoundType.AMETHYST)
                    .lightLevel(state -> state.getValue(AetherialAltarBlock.LIT) ? 12 : 6)));

    public static final RegistryObject<Item> AETHERIAL_ALTAR_ITEM = ITEMS.register("aetherial_altar",
            () -> new BlockItem(AETHERIAL_ALTAR.get(), new ItemStack(AETHERIAL_ALTAR.get()).isEmpty()
                    ? new Item.Properties() : new Item.Properties()));

    public static final RegistryObject<Item> RESONANCE_TOME = ITEMS.register("resonance_tome",
            () -> new ResonanceTomeItem(new Item.Properties().stacksTo(1)));

    public static final RegistryObject<BlockEntityType<AetherialAltarBlockEntity>> ALTAR_BLOCK_ENTITY =
            BLOCK_ENTITIES.register("aetherial_altar",
                    () -> BlockEntityType.Builder.of(AetherialAltarBlockEntity::new, AETHERIAL_ALTAR.get()).build(null));

    public static final RegistryObject<MenuType<AetherialAltarMenu>> ALTAR_MENU =
            MENUS.register("aetherial_altar", () -> IForgeMenuType.create(AetherialAltarMenu::new));

    public static final RegistryObject<RecipeType<AltarRecipe>> ALTAR_RECIPE_TYPE =
            RECIPE_TYPES.register("altar_infusion", () -> new RecipeType<>() {
                @Override
                public String toString() {
                    return AetherialCoreMod.MOD_ID + ":altar_infusion";
                }
            });

    public static final RegistryObject<RecipeSerializer<AltarRecipe>> ALTAR_RECIPE_SERIALIZER =
            RECIPE_SERIALIZERS.register("altar_infusion", AltarRecipe.Serializer::new);

    public static final RegistryObject<CreativeModeTab> AETHERIAL_TAB = TABS.register("aetherial_tab",
            () -> CreativeModeTab.builder()
                    .title(Component.translatable("itemGroup.aetherial_core"))
                    .icon(() -> new ItemStack(AETHERIAL_ALTAR.get()))
                    .displayItems((params, output) -> {
                        output.accept(AETHERIAL_ALTAR_ITEM.get());
                        output.accept(RESONANCE_TOME.get());
                    })
                    .build());

    private ModRegistries() {}

    public static void register(IEventBus modBus) {
        BLOCKS.register(modBus);
        ITEMS.register(modBus);
        TABS.register(modBus);
        BLOCK_ENTITIES.register(modBus);
        MENUS.register(modBus);
        RECIPE_TYPES.register(modBus);
        RECIPE_SERIALIZERS.register(modBus);
    }
}
