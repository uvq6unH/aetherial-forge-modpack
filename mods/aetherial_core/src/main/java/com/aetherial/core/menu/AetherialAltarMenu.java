package com.aetherial.core.menu;

import com.aetherial.core.block.AetherialAltarBlockEntity;
import com.aetherial.core.registry.ModRegistries;
import net.minecraft.network.FriendlyByteBuf;
import net.minecraft.world.entity.player.Inventory;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.inventory.AbstractContainerMenu;
import net.minecraft.world.inventory.ContainerData;
import net.minecraft.world.inventory.ContainerLevelAccess;
import net.minecraft.world.inventory.SimpleContainerData;
import net.minecraft.world.inventory.Slot;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.level.block.entity.BlockEntity;
import net.minecraftforge.items.SlotItemHandler;

public class AetherialAltarMenu extends AbstractContainerMenu {
    private final AetherialAltarBlockEntity blockEntity;
    private final ContainerData data;

    public AetherialAltarMenu(int containerId, Inventory playerInv, FriendlyByteBuf extraData) {
        this(containerId, playerInv,
                playerInv.player.level().getBlockEntity(extraData.readBlockPos()),
                new SimpleContainerData(4));
    }

    public AetherialAltarMenu(int containerId, Inventory playerInv, BlockEntity be, ContainerData data) {
        super(ModRegistries.ALTAR_MENU.get(), containerId);
        this.blockEntity = (AetherialAltarBlockEntity) be;
        this.data = data;

        var handler = blockEntity.getItemHandler();
        // Center Core (0), Top (1), Left (2), Right (3), Bottom (4), Fuel (5), Output (6)
        addSlot(new SlotItemHandler(handler, AetherialAltarBlockEntity.SLOT_CORE, 56, 35));
        addSlot(new SlotItemHandler(handler, 1, 56, 14));
        addSlot(new SlotItemHandler(handler, 2, 35, 35));
        addSlot(new SlotItemHandler(handler, 3, 77, 35));
        addSlot(new SlotItemHandler(handler, 4, 56, 56));
        addSlot(new SlotItemHandler(handler, AetherialAltarBlockEntity.SLOT_FUEL, 9, 63));
        addSlot(new SlotItemHandler(handler, AetherialAltarBlockEntity.SLOT_OUTPUT, 138, 35) {
            @Override
            public boolean mayPlace(ItemStack stack) {
                return false;
            }
        });

        // Player Inventory (3x9) & Hotbar (1x9)
        for (int row = 0; row < 3; row++) {
            for (int col = 0; col < 9; col++) {
                addSlot(new Slot(playerInv, col + row * 9 + 9, 8 + col * 18, 84 + row * 18));
            }
        }
        for (int col = 0; col < 9; col++) {
            addSlot(new Slot(playerInv, col, 8 + col * 18, 142));
        }

        addDataSlots(data);
    }

    public boolean isCrafting() {
        return data.get(0) > 0;
    }

    public int getScaledProgress() {
        int progress = data.get(0);
        int max = Math.max(1, data.get(1));
        return progress != 0 ? (progress * 24) / max : 0;
    }

    public int getEnergy() {
        return data.get(2);
    }

    public int getMaxEnergy() {
        return Math.max(1, data.get(3));
    }

    public int getScaledEnergy() {
        return (int) (((long) getEnergy() * 44L) / getMaxEnergy());
    }

    @Override
    public ItemStack quickMoveStack(Player player, int index) {
        Slot sourceSlot = slots.get(index);
        if (!sourceSlot.hasItem()) {
            return ItemStack.EMPTY;
        }
        ItemStack sourceStack = sourceSlot.getItem();
        ItemStack copy = sourceStack.copy();

        int teSlots = AetherialAltarBlockEntity.SLOT_COUNT;
        if (index < teSlots) {
            if (!moveItemStackTo(sourceStack, teSlots, teSlots + 36, true)) {
                return ItemStack.EMPTY;
            }
        } else {
            if (AetherialAltarBlockEntity.getFuelEnergyValue(sourceStack) > 0) {
                if (!moveItemStackTo(sourceStack, AetherialAltarBlockEntity.SLOT_FUEL, AetherialAltarBlockEntity.SLOT_FUEL + 1, false)) {
                    if (!moveItemStackTo(sourceStack, 0, 5, false)) {
                        return ItemStack.EMPTY;
                    }
                }
            } else if (!moveItemStackTo(sourceStack, 0, 5, false)) {
                return ItemStack.EMPTY;
            }
        }

        if (sourceStack.isEmpty()) {
            sourceSlot.set(ItemStack.EMPTY);
        } else {
            sourceSlot.setChanged();
        }
        sourceSlot.onTake(player, sourceStack);
        return copy;
    }

    @Override
    public boolean stillValid(Player player) {
        if (blockEntity.getLevel() == null) return false;
        return stillValid(ContainerLevelAccess.create(blockEntity.getLevel(), blockEntity.getBlockPos()),
                player, ModRegistries.AETHERIAL_ALTAR.get());
    }
}
