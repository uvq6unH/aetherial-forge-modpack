package com.aetherial.core.resonance;

import net.minecraft.nbt.CompoundTag;

public class ResonanceData {
    private int tier = 0;

    public int getTier() {
        return tier;
    }

    public void setTier(int tier) {
        this.tier = Math.max(0, Math.min(5, tier));
    }

    public void copyFrom(ResonanceData other) {
        this.tier = other.tier;
    }

    public void saveNBT(CompoundTag tag) {
        tag.putInt("aetherial_resonance_tier", tier);
    }

    public void loadNBT(CompoundTag tag) {
        tier = Math.max(0, Math.min(5, tag.getInt("aetherial_resonance_tier")));
    }
}
