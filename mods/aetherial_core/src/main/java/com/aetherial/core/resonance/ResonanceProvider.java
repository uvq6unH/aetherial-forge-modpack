package com.aetherial.core.resonance;

import net.minecraft.core.Direction;
import net.minecraft.nbt.CompoundTag;
import net.minecraftforge.common.capabilities.Capability;
import net.minecraftforge.common.capabilities.CapabilityManager;
import net.minecraftforge.common.capabilities.CapabilityToken;
import net.minecraftforge.common.capabilities.ICapabilityProvider;
import net.minecraftforge.common.util.INBTSerializable;
import net.minecraftforge.common.util.LazyOptional;
import org.jetbrains.annotations.NotNull;
import org.jetbrains.annotations.Nullable;

public class ResonanceProvider implements ICapabilityProvider, INBTSerializable<CompoundTag> {
    public static Capability<ResonanceData> RESONANCE_CAPABILITY =
            CapabilityManager.get(new CapabilityToken<>() {});

    private ResonanceData data;
    private final LazyOptional<ResonanceData> optional = LazyOptional.of(this::getOrCreate);

    private ResonanceData getOrCreate() {
        if (data == null) {
            data = new ResonanceData();
        }
        return data;
    }

    @Override
    public @NotNull <T> LazyOptional<T> getCapability(@NotNull Capability<T> cap, @Nullable Direction side) {
        if (cap == RESONANCE_CAPABILITY) {
            return optional.cast();
        }
        return LazyOptional.empty();
    }

    @Override
    public CompoundTag serializeNBT() {
        CompoundTag tag = new CompoundTag();
        getOrCreate().saveNBT(tag);
        return tag;
    }

    @Override
    public void deserializeNBT(CompoundTag nbt) {
        getOrCreate().loadNBT(nbt);
    }
}
