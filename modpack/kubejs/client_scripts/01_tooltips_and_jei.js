// Aetherial Forge — Localized Progression Tooltips & JEI Information Tabs
ItemEvents.tooltip(event => {
    event.add('aetherial:arcane_andesite_core', Text.translate('aetherial.tooltip.arcane_andesite_core').aqua());
    event.add('aetherial:runic_mana_matrix', Text.translate('aetherial.tooltip.runic_mana_matrix').lightPurple());
    event.add('aetherial:alchemical_alloy_frame', Text.translate('aetherial.tooltip.alchemical_alloy_frame').gold());
    event.add('aetherial:cataclysmic_heart_shard', Text.translate('aetherial.tooltip.cataclysmic_heart_shard').red());
    event.add('aetherial:aetherial_singularity', Text.translate('aetherial.tooltip.aetherial_singularity').darkPurple());

    [
        'aetherial:ignis_ember',
        'aetherial:leviathan_pearl',
        'aetherial:harbinger_core',
        'aetherial:monstrosity_heart',
        'aetherial:valkyrie_crest'
    ].forEach(id => {
        event.add(id, Text.translate('aetherial.tooltip.boss_essence').yellow());
    });
});

JEIAddedEvents.information(event => {
    event.addItem('aetherial:arcane_andesite_core', Text.translate('aetherial.jei.arcane_andesite_core'));
    event.addItem('aetherial:runic_mana_matrix', Text.translate('aetherial.jei.runic_mana_matrix'));
    event.addItem('aetherial:alchemical_alloy_frame', Text.translate('aetherial.jei.alchemical_alloy_frame'));
    event.addItem('aetherial:cataclysmic_heart_shard', Text.translate('aetherial.jei.cataclysmic_heart_shard'));
    event.addItem('aetherial:aetherial_singularity', Text.translate('aetherial.jei.aetherial_singularity'));
});
