package com.aetherial.core.block;

import com.aetherial.core.menu.AetherialAltarMenu;
import com.aetherial.core.recipe.AltarRecipe;
import com.aetherial.core.registry.ModRegistries;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.network.chat.Component;
import net.minecraft.sounds.SoundEvents;
import net.minecraft.sounds.SoundSource;
import net.minecraft.world.Containers;
import net.minecraft.world.MenuProvider;
import net.minecraft.world.SimpleContainer;
import net.minecraft.world.entity.player.Inventory;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.inventory.AbstractContainerMenu;
import net.minecraft.world.inventory.ContainerData;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.Items;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.entity.BlockEntity;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraftforge.common.capabilities.Capability;
import net.minecraftforge.common.capabilities.ForgeCapabilities;
import net.minecraftforge.common.util.LazyOptional;
import net.minecraftforge.energy.EnergyStorage;
import net.minecraftforge.energy.IEnergyStorage;
import net.minecraftforge.items.IItemHandler;
import net.minecraftforge.items.ItemStackHandler;
import org.jetbrains.annotations.NotNull;
import org.jetbrains.annotations.Nullable;

import java.util.Optional;

public class AetherialAltarBlockEntity extends BlockEntity implements MenuProvider {
    public static final int SLOT_CORE = 0;
    public static final int SLOT_FUEL = 5;
    public static final int SLOT_OUTPUT = 6;
    public static final int SLOT_COUNT = 7;
    public static final int ENERGY_CAPACITY = 100_000;

    private final ItemStackHandler itemHandler = new ItemStackHandler(SLOT_COUNT) {
        @Override
        protected void onContentsChanged(int slot) {
            setChanged();
        }

        @Override
        public boolean isItemValid(int slot, @NotNull ItemStack stack) {
            if (slot == SLOT_OUTPUT) {
                return false;
            }
            if (slot == SLOT_FUEL) {
                return getFuelEnergyValue(stack) > 0;
            }
            return true;
        }
    };

    private final EnergyStorage energyStorage = new EnergyStorage(ENERGY_CAPACITY, 2500, 2500) {
        @Override
        public int receiveEnergy(int maxReceive, boolean simulate) {
            int received = super.receiveEnergy(maxReceive, simulate);
            if (received > 0 && !simulate) {
                setChanged();
            }
            return received;
        }
    };

    private LazyOptional<IItemHandler> itemCap = LazyOptional.empty();
    private LazyOptional<IEnergyStorage> energyCap = LazyOptional.empty();

    private int progress = 0;
    private int maxProgress = 80;

    protected final ContainerData data = new ContainerData() {
        @Override
        public int get(int index) {
            return switch (index) {
                case 0 -> progress;
                case 1 -> maxProgress;
                case 2 -> energyStorage.getEnergyStored();
                case 3 -> energyStorage.getMaxEnergyStored();
                default -> 0;
            };
        }

        @Override
        public void set(int index, int value) {
            switch (index) {
                case 0 -> progress = value;
                case 1 -> maxProgress = value;
                default -> {}
            }
        }

        @Override
        public int getCount() {
            return 4;
        }
    };

    public AetherialAltarBlockEntity(BlockPos pos, BlockState state) {
        super(ModRegistries.ALTAR_BLOCK_ENTITY.get(), pos, state);
    }

    public static int getFuelEnergyValue(ItemStack stack) {
        if (stack.isEmpty()) return 0;
        if (stack.is(Items.REDSTONE)) return 500;
        if (stack.is(Items.COAL) || stack.is(Items.CHARCOAL)) return 600;
        if (stack.is(Items.AMETHYST_SHARD)) return 800;
        if (stack.is(Items.BLAZE_POWDER)) return 1000;
        if (stack.is(Items.ENDER_PEARL)) return 2500;
        if (stack.is(Items.NETHER_STAR)) return 25_000;
        return 0;
    }

    public static void serverTick(Level level, BlockPos pos, BlockState state, AetherialAltarBlockEntity be) {
        // Burn catalyst fuel if buffer has space
        ItemStack fuel = be.itemHandler.getStackInSlot(SLOT_FUEL);
        int fuelValue = getFuelEnergyValue(fuel);
        if (fuelValue > 0 && be.energyStorage.getEnergyStored() + fuelValue <= be.energyStorage.getMaxEnergyStored()) {
            be.energyStorage.receiveEnergy(fuelValue, false);
            fuel.shrink(1);
            be.setChanged();
        }

        Optional<AltarRecipe> recipeOpt = be.getMatchingRecipe(level);
        boolean wasLit = state.getValue(AetherialAltarBlock.LIT);
        boolean isWorking = false;

        if (recipeOpt.isPresent()) {
            AltarRecipe recipe = recipeOpt.get();
            if (be.canOutputFit(recipe.getResultPreview())) {
                be.maxProgress = Math.max(1, recipe.getCraftTime());
                int fePerTick = Math.max(1, recipe.getEnergy() / be.maxProgress);
                if (be.energyStorage.getEnergyStored() >= fePerTick) {
                    be.energyStorage.extractEnergy(fePerTick, false);
                    be.progress++;
                    isWorking = true;
                    if (be.progress >= be.maxProgress) {
                        be.craftItem(recipe);
                        be.progress = 0;
                        level.playSound(null, pos, SoundEvents.AMETHYST_BLOCK_CHIME, SoundSource.BLOCKS, 0.9f, 1.1f);
                    }
                    be.setChanged();
                }
            } else {
                be.progress = 0;
            }
        } else {
            if (be.progress != 0) {
                be.progress = 0;
                be.setChanged();
            }
        }

        if (wasLit != isWorking) {
            level.setBlock(pos, state.setValue(AetherialAltarBlock.LIT, isWorking), 3);
        }
    }

    private Optional<AltarRecipe> getMatchingRecipe(Level level) {
        SimpleContainer inv = new SimpleContainer(SLOT_COUNT);
        for (int i = 0; i < SLOT_COUNT; i++) {
            inv.setItem(i, itemHandler.getStackInSlot(i));
        }
        return level.getRecipeManager().getRecipeFor(ModRegistries.ALTAR_RECIPE_TYPE.get(), inv, level);
    }

    private boolean canOutputFit(ItemStack result) {
        ItemStack current = itemHandler.getStackInSlot(SLOT_OUTPUT);
        if (current.isEmpty()) return true;
        if (!ItemStack.isSameItemSameTags(current, result)) return false;
        return current.getCount() + result.getCount() <= current.getMaxStackSize();
    }

    private void craftItem(AltarRecipe recipe) {
        for (int i = 0; i <= 4; i++) {
            if (!itemHandler.getStackInSlot(i).isEmpty()) {
                itemHandler.extractItem(i, 1, false);
            }
        }
        ItemStack result = recipe.getResultPreview().copy();
        ItemStack out = itemHandler.getStackInSlot(SLOT_OUTPUT);
        if (out.isEmpty()) {
            itemHandler.setStackInSlot(SLOT_OUTPUT, result);
        } else {
            out.grow(result.getCount());
        }
    }

    public void drops() {
        SimpleContainer inv = new SimpleContainer(SLOT_COUNT);
        for (int i = 0; i < SLOT_COUNT; i++) {
            inv.setItem(i, itemHandler.getStackInSlot(i));
        }
        if (level != null) {
            Containers.dropContents(level, worldPosition, inv);
        }
    }

    public ItemStackHandler getItemHandler() {
        return itemHandler;
    }

    public ContainerData getData() {
        return data;
    }

    @Override
    public Component getDisplayName() {
        return Component.translatable("container.aetherial_core.aetherial_altar");
    }

    @Override
    public @Nullable AbstractContainerMenu createMenu(int containerId, Inventory playerInv, Player player) {
        return new AetherialAltarMenu(containerId, playerInv, this, this.data);
    }

    @Override
    public void onLoad() {
        super.onLoad();
        itemCap = LazyOptional.of(() -> itemHandler);
        energyCap = LazyOptional.of(() -> energyStorage);
    }

    @Override
    public void invalidateCaps() {
        super.invalidateCaps();
        itemCap.invalidate();
        energyCap.invalidate();
    }

    @Override
    public @NotNull <T> LazyOptional<T> getCapability(@NotNull Capability<T> cap, @Nullable Direction side) {
        if (cap == ForgeCapabilities.ITEM_HANDLER) {
            return itemCap.cast();
        }
        if (cap == ForgeCapabilities.ENERGY) {
            return energyCap.cast();
        }
        return super.getCapability(cap, side);
    }

    @Override
    protected void saveAdditional(CompoundTag tag) {
        tag.put("inventory", itemHandler.serializeNBT());
        tag.putInt("progress", progress);
        tag.putInt("maxProgress", maxProgress);
        tag.put("energy", energyStorage.serializeNBT());
        super.saveAdditional(tag);
    }

    @Override
    public void load(CompoundTag tag) {
        super.load(tag);
        if (tag.contains("inventory")) {
            itemHandler.deserializeNBT(tag.getCompound("inventory"));
        }
        progress = tag.getInt("progress");
        maxProgress = tag.contains("maxProgress") ? tag.getInt("maxProgress") : 80;
        if (tag.contains("energy")) {
            energyStorage.deserializeNBT(tag.get("energy"));
        }
    }
}
