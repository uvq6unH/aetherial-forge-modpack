// Aetherial Forge — Custom Progression Catalysts & Boss Essences with Custom Pixel-Art Textures
StartupEvents.registry('item', event => {
    const catalysts = [
        { id: 'arcane_andesite_core', rarity: 'uncommon', maxStack: 64 },
        { id: 'runic_mana_matrix', rarity: 'rare', maxStack: 64 },
        { id: 'alchemical_alloy_frame', rarity: 'rare', maxStack: 16 },
        { id: 'cataclysmic_heart_shard', rarity: 'epic', maxStack: 16 },
        { id: 'aetherial_singularity', rarity: 'epic', maxStack: 16 }
    ];

    catalysts.forEach(item => {
        event.create(`aetherial:${item.id}`)
            .maxStackSize(item.maxStack)
            .rarity(item.rarity)
            .texture(`aetherial:item/${item.id}`);
    });

    const essences = [
        'ignis_ember',
        'leviathan_pearl',
        'harbinger_core',
        'monstrosity_heart',
        'valkyrie_crest'
    ];

    essences.forEach(id => {
        event.create(`aetherial:${id}`)
            .maxStackSize(64)
            .rarity('rare')
            .glow(true)
            .texture(`aetherial:item/${id}`);
    });
});
