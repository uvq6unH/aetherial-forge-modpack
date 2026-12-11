// Aetherial Forge — 5-Age Hybrid Tech + Magic + RPG Recipe Progression
ServerEvents.recipes(event => {
    const has = id => Item.exists(id);

    // Age 1 -> Age 2 Catalyst: Arcane Andesite Core
    // Bridges early survival & Create kinetics into Ars Nouveau / Iron's Spells
    if (has('create:andesite_alloy') && has('create:precision_mechanism')) {
        event.shaped('aetherial:arcane_andesite_core', [
            'AQ ',
            'MPM',
            ' QA'
        ], {
            A: 'create:andesite_alloy',
            Q: 'minecraft:quartz',
            M: 'minecraft:iron_ingot',
            P: 'create:precision_mechanism'
        }).id('aetherial:age2_arcane_andesite_core');
    } else {
        event.shaped('aetherial:arcane_andesite_core', [
            'IQ ',
            'GDG',
            ' QI'
        ], {
            I: 'minecraft:iron_ingot',
            Q: 'minecraft:quartz',
            G: 'minecraft:gold_ingot',
            D: 'minecraft:diamond'
        }).id('aetherial:age2_arcane_andesite_core_fallback');
    }

    // Age 2 -> Age 3 Catalyst: Runic Mana Matrix
    // Requires Ars Nouveau + Botania + Age 2 Core
    if (has('ars_nouveau:source_gem') && has('botania:manasteel_ingot')) {
        event.shaped('aetherial:runic_mana_matrix', [
            'S M',
            'ACA',
            'M S'
        ], {
            S: 'ars_nouveau:source_gem',
            M: 'botania:manasteel_ingot',
            A: 'minecraft:amethyst_shard',
            C: 'aetherial:arcane_andesite_core'
        }).id('aetherial:age3_runic_mana_matrix');
    }

    // Gate Mekanism Metallurgic Infuser behind Age 3 Runic Mana Matrix
    if (has('mekanism:metallurgic_infuser')) {
        event.remove({ output: 'mekanism:metallurgic_infuser' });
        event.shaped('mekanism:metallurgic_infuser', [
            'IFI',
            'RMR',
            'IFI'
        ], {
            I: 'minecraft:iron_ingot',
            F: 'minecraft:furnace',
            R: 'minecraft:redstone',
            M: 'aetherial:runic_mana_matrix'
        }).id('aetherial:gated_metallurgic_infuser');
    }

    // Gate Thermal Machine Frame behind Age 3 Runic Mana Matrix
    if (has('thermal:machine_frame')) {
        event.remove({ output: 'thermal:machine_frame' });
        event.shaped('thermal:machine_frame', [
            'IGI',
            'GMG',
            'IGI'
        ], {
            I: 'minecraft:iron_ingot',
            G: '#forge:glass',
            M: 'aetherial:runic_mana_matrix'
        }).id('aetherial:gated_thermal_machine_frame');
    }

    // Age 3 -> Age 4 Catalyst: Alchemical Alloy Frame
    if (has('mekanism:alloy_infused') && has('create:brass_casing') && has('botania:terrasteel_ingot')) {
        event.shaped('aetherial:alchemical_alloy_frame', [
            'ABA',
            'TMT',
            'ABA'
        ], {
            A: 'mekanism:alloy_infused',
            B: 'create:brass_casing',
            T: 'botania:terrasteel_ingot',
            M: 'aetherial:runic_mana_matrix'
        }).id('aetherial:age4_alchemical_alloy_frame');
    }

    // Gate AE2 ME Controller behind Age 4 Alchemical Alloy Frame + Harbinger/Nether Star
    if (has('ae2:controller') && has('ae2:engineering_processor')) {
        event.remove({ output: 'ae2:controller' });
        event.shaped('ae2:controller', [
            'EHE',
            'CFC',
            'EHE'
        ], {
            E: 'ae2:engineering_processor',
            H: 'aetherial:harbinger_core',
            C: 'ae2:fluix_crystal',
            F: 'aetherial:alchemical_alloy_frame'
        }).id('aetherial:gated_ae2_controller');
    }

    // Age 4 -> Age 5 Catalyst: Cataclysmic Heart Shard (combines Boss Essences)
    event.shaped('aetherial:cataclysmic_heart_shard', [
        'IL ',
        'HMV',
        ' N '
    ], {
        I: 'aetherial:ignis_ember',
        L: 'aetherial:leviathan_pearl',
        H: 'aetherial:harbinger_core',
        M: 'aetherial:monstrosity_heart',
        V: 'aetherial:valkyrie_crest',
        N: 'minecraft:nether_star'
    }).id('aetherial:age5_cataclysmic_heart_shard');

    // Age 5 Endgame: Aetherial Singularity
    if (has('mekanism:pellet_antimatter') && has('ae2:singularity') && has('botania:gaia_ingot')) {
        event.shaped('aetherial:aetherial_singularity', [
            'PAS',
            'GCG',
            'SAP'
        ], {
            P: 'mekanism:pellet_antimatter',
            A: 'aetherial:alchemical_alloy_frame',
            S: 'ae2:singularity',
            G: 'botania:gaia_ingot',
            C: 'aetherial:cataclysmic_heart_shard'
        }).id('aetherial:age5_aetherial_singularity');
    }

    // Alternative Boss Essence synthesis via Netherite + Nether Star for multiplayer resilience
    event.shaped('aetherial:valkyrie_crest', [
        'GFE',
        'FNF',
        'EFG'
    ], {
        G: 'minecraft:gold_block',
        F: 'minecraft:feather',
        E: 'minecraft:emerald',
        N: 'minecraft:nether_star'
    }).id('aetherial:backup_valkyrie_crest');
});

