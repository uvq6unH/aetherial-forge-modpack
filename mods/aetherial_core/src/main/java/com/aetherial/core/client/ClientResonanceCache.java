package com.aetherial.core.client;

public final class ClientResonanceCache {
    private static volatile int tier = 0;

    private ClientResonanceCache() {}

    public static int getTier() {
        return tier;
    }

    public static void setTier(int newTier) {
        tier = Math.max(0, Math.min(5, newTier));
    }
}
