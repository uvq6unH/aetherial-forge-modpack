package com.aetherial.core;

import com.aetherial.core.network.ModNetwork;
import com.aetherial.core.registry.ModRegistries;
import com.mojang.logging.LogUtils;
import net.minecraftforge.eventbus.api.IEventBus;
import net.minecraftforge.fml.common.Mod;
import net.minecraftforge.fml.event.lifecycle.FMLCommonSetupEvent;
import net.minecraftforge.fml.javafmlmod.FMLJavaModLoadingContext;
import org.slf4j.Logger;

@Mod(AetherialCoreMod.MOD_ID)
public class AetherialCoreMod {
    public static final String MOD_ID = "aetherial_core";
    public static final Logger LOGGER = LogUtils.getLogger();

    public AetherialCoreMod() {
        IEventBus modBus = FMLJavaModLoadingContext.get().getModEventBus();
        ModRegistries.register(modBus);
        modBus.addListener(this::commonSetup);
        LOGGER.info("Aetherial Core initialized.");
    }

    private void commonSetup(final FMLCommonSetupEvent event) {
        event.enqueueWork(ModNetwork::register);
    }
}
