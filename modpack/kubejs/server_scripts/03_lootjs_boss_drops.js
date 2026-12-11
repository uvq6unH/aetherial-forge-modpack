// Aetherial Forge — LootJS Boss Essence Drops for Hybrid RPG->Tech/Magic Progression
LootJS.modifiers(event => {
    const bossDrops = [
        { entity: 'cataclysm:ignis', item: 'aetherial:ignis_ember' },
        { entity: 'cataclysm:the_leviathan', item: 'aetherial:leviathan_pearl' },
        { entity: 'cataclysm:the_harbinger', item: 'aetherial:harbinger_core' },
        { entity: 'cataclysm:netherite_monstrosity', item: 'aetherial:monstrosity_heart' },
        { entity: 'aether:valkyrie_queen', item: 'aetherial:valkyrie_crest' },
        { entity: 'blue_skies:summoner', item: 'aetherial:valkyrie_crest' },
        { entity: 'blue_skies:alchemist', item: 'aetherial:leviathan_pearl' },
        { entity: 'undergarden:forgotten_guardian', item: 'aetherial:monstrosity_heart' },
        { entity: 'minecraft:ender_dragon', item: 'aetherial:harbinger_core' },
        { entity: 'minecraft:wither', item: 'aetherial:ignis_ember' }
    ];

    bossDrops.forEach(entry => {
        event.addEntityLootModifier(entry.entity)
            .addLoot(LootEntry.of(entry.item).when(c => c.randomChance(1.0)));
    });
});
