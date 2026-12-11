// Aetherial Forge — Custom Progression Catalysts & Boss Essences
StartupEvents.registry('item', event => {
    const catalysts = [
        { id: 'aetherial:arcane_andesite_core', rarity: 'uncommon', maxStack: 64 },
        { id: 'aetherial:runic_mana_matrix', rarity: 'rare', maxStack: 64 },
        { id: 'aetherial:alchemical_alloy_frame', rarity: 'rare', maxStack: 16 },
        { id: 'aetherial:cataclysmic_heart_shard', rarity: 'epic', maxStack: 16 },
        { id: 'aetherial:aetherial_singularity', rarity: 'epic', maxStack: 16 }
    ];

    catalysts.forEach(item => {
        event.create(item.id)
            .maxStackSize(item.maxStack)
            .rarity(item.rarity)
            .texture('minecraft:item/nether_star');
    });

    const essences = [
        'aetherial:ignis_ember',
        'aetherial:leviathan_pearl',
        'aetherial:harbinger_core',
        'aetherial:monstrosity_heart',
        'aetherial:valkyrie_crest'
    ];

    essences.forEach(id => {
        event.create(id)
            .maxStackSize(64)
            .rarity('rare')
            .glow(true)
            .texture('minecraft:item/blaze_powder');
    });
});

