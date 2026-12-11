// Aetherial Forge — 5-Age Hybrid Tech + Magic + RPG Recipe Progression & Co-op Balance
ServerEvents.recipes(event => {
    const has = id => Item.exists(id);

    // Age 1 -> Age 2 Catalyst: Arcane Andesite Core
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

    // Create + Ars Nouveau bridge: automated Source Gem synthesis in Age 2
    if (has('ars_nouveau:source_gem') && event.recipes.create) {
        event.recipes.create.mixing('2x ars_nouveau:source_gem', [
            'minecraft:amethyst_shard',
            'minecraft:lapis_lazuli',
            'aetherial:arcane_andesite_core'
        ]).id('aetherial:create_source_gem_synthesis');
    }

    // Age 2 -> Age 3 Catalyst: Runic Mana Matrix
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

    // Co-op Balance: Gate Mystical Agriculture Infusion Altar behind Age 3 Runic Mana Matrix
    if (has('mysticalagriculture:infusion_altar') && has('mysticalagriculture:prosperity_ingot')) {
        event.remove({ output: 'mysticalagriculture:infusion_altar' });
        event.shaped('mysticalagriculture:infusion_altar', [
            'GWG',
            ' M ',
            'PPP'
        ], {
            G: 'minecraft:gold_ingot',
            W: 'minecraft:red_wool',
            M: 'aetherial:runic_mana_matrix',
            P: 'mysticalagriculture:prosperity_ingot'
        }).id('aetherial:gated_mystical_infusion_altar');
    }

    // Gate Powah Energizing Orb behind Age 3 Runic Mana Matrix
    if (has('powah:energizing_orb') && has('powah:dielectric_casing')) {
        event.remove({ output: 'powah:energizing_orb' });
        event.shaped('powah:energizing_orb', [
            'GGG',
            'GMG',
            'DCD'
        ], {
            G: '#forge:glass',
            M: 'aetherial:runic_mana_matrix',
            D: 'powah:dielectric_casing',
            C: 'powah:dielectric_rod_horizontal'
        }).id('aetherial:gated_powah_energizing_orb');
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

    // Gate AE2 ME Controller behind Age 4 Alchemical Alloy Frame + Harbinger Core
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

    // Gate Ad Astra NASA Workbench behind Age 4 Alchemical Alloy Frame
    if (has('ad_astra:nasa_workbench') && has('ad_astra:steel_ingot')) {
        event.remove({ output: 'ad_astra:nasa_workbench' });
        event.shaped('ad_astra:nasa_workbench', [
            'SRS',
            'AFA',
            'STS'
        ], {
            S: 'ad_astra:steel_ingot',
            R: 'minecraft:redstone_torch',
            A: 'create:mechanical_arm',
            F: 'aetherial:alchemical_alloy_frame',
            T: 'minecraft:crafting_table'
        }).id('aetherial:gated_ad_astra_nasa_workbench');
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

    // Multiplayer-resilient Boss Essence synthesis backups (high-cost)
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

    event.shaped('aetherial:leviathan_pearl', [
        'PHP',
        'HNH',
        'PHP'
    ], {
        P: 'minecraft:prismarine_crystals',
        H: 'minecraft:heart_of_the_sea',
        N: 'minecraft:nether_star'
    }).id('aetherial:backup_leviathan_pearl');

    event.shaped('aetherial:monstrosity_heart', [
        'BNB',
        'NSN',
        'BNB'
    ], {
        B: 'minecraft:blaze_rod',
        N: 'minecraft:netherite_ingot',
        S: 'minecraft:nether_star'
    }).id('aetherial:backup_monstrosity_heart');
});
