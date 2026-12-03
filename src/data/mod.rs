use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;

use crate::resources::*;

/// Load all registries from data/ JSON files (or embedded defaults for Alpha).
pub fn load_registries(
    mut blocks: ResMut<BlockRegistry>,
    mut items: ResMut<ItemRegistry>,
    mut mobs: ResMut<MobRegistry>,
) {
    // --- Blocks (Alpha core + essentials) ---
    let block_defs = vec![
        BlockDef {
            id: "grass_block".into(),
            name: "Verdant Soil".into(),
            hardness: 0.6,
            transparent: false,
            solid: true,
            drops: Some("dirt".into()),
            texture: TextureFaces {
                top: Some("grass_block_top".into()),
                side: Some("grass_block_side".into()),
                bottom: Some("dirt".into()),
                all: None,
            },
            light_emission: 0,
            alpha_core: true,
        },
        BlockDef {
            id: "dirt".into(),
            name: "Earth Block".into(),
            hardness: 0.5,
            transparent: false,
            solid: true,
            drops: Some("dirt".into()),
            texture: TextureFaces { all: Some("dirt".into()), ..default() },
            light_emission: 0,
            alpha_core: true,
        },
        BlockDef {
            id: "stone".into(),
            name: "Slate Stone".into(),
            hardness: 1.5,
            transparent: false,
            solid: true,
            drops: Some("stone".into()),
            texture: TextureFaces { all: Some("stone".into()), ..default() },
            light_emission: 0,
            alpha_core: true,
        },
        BlockDef {
            id: "sand".into(),
            name: "Fine Sand".into(),
            hardness: 0.5,
            transparent: false,
            solid: true,
            drops: Some("sand".into()),
            texture: TextureFaces { all: Some("sand".into()), ..default() },
            light_emission: 0,
            alpha_core: true,
        },
        BlockDef {
            id: "oak_log".into(),
            name: "Oakwood Log".into(),
            hardness: 2.0,
            transparent: false,
            solid: true,
            drops: Some("oak_log_item".into()),
            texture: TextureFaces {
                top: Some("oak_log_top".into()),
                side: Some("oak_log_side".into()),
                bottom: Some("oak_log_top".into()),
                all: None,
            },
            light_emission: 0,
            alpha_core: true,
        },
        BlockDef {
            id: "oak_leaves".into(),
            name: "Oak Leaves".into(),
            hardness: 0.2,
            transparent: true,
            solid: true,
            drops: None,
            texture: TextureFaces { all: Some("oak_leaves".into()), ..default() },
            light_emission: 0,
            alpha_core: true,
        },
        BlockDef {
            id: "coal_ore".into(),
            name: "Coal Ore".into(),
            hardness: 3.0,
            transparent: false,
            solid: true,
            drops: Some("coal".into()),
            texture: TextureFaces { all: Some("coal_ore".into()), ..default() },
            light_emission: 0,
            alpha_core: true,
        },
        BlockDef {
            id: "iron_ore".into(),
            name: "Iron Ore".into(),
            hardness: 3.0,
            transparent: false,
            solid: true,
            drops: Some("iron_ore_item".into()),
            texture: TextureFaces { all: Some("iron_ore".into()), ..default() },
            light_emission: 0,
            alpha_core: true,
        },
        BlockDef {
            id: "oak_planks".into(),
            name: "Oak Planks".into(),
            hardness: 2.0,
            transparent: false,
            solid: true,
            drops: Some("oak_planks".into()),
            texture: TextureFaces { all: Some("oak_planks".into()), ..default() },
            light_emission: 0,
            alpha_core: true,
        },
        BlockDef {
            id: "stone_bricks".into(),
            name: "Stone Bricks".into(),
            hardness: 2.0,
            transparent: false,
            solid: true,
            drops: Some("stone_bricks".into()),
            texture: TextureFaces { all: Some("stone_bricks".into()), ..default() },
            light_emission: 0,
            alpha_core: true,
        },
        BlockDef {
            id: "clear_glass".into(),
            name: "Clear Glass".into(),
            hardness: 0.3,
            transparent: true,
            solid: true,
            drops: None,
            texture: TextureFaces { all: Some("clear_glass".into()), ..default() },
            light_emission: 0,
            alpha_core: true,
        },
        BlockDef {
            id: "torch".into(),
            name: "Torch".into(),
            hardness: 0.0,
            transparent: true,
            solid: false,
            drops: Some("torch_item".into()),
            texture: TextureFaces { all: Some("torch".into()), ..default() },
            light_emission: 14,
            alpha_core: true,
        },
        // Extra common
        BlockDef {
            id: "bedrock".into(),
            name: "Core Rock".into(),
            hardness: -1.0, // unbreakable
            transparent: false,
            solid: true,
            drops: None,
            texture: TextureFaces { all: Some("bedrock".into()), ..default() },
            light_emission: 0,
            alpha_core: false,
        },
        BlockDef {
            id: "water".into(),
            name: "Water".into(),
            hardness: 0.0,
            transparent: true,
            solid: false,
            drops: None,
            texture: TextureFaces { all: Some("water".into()), ..default() },
            light_emission: 0,
            alpha_core: false,
        },
    ];

    for def in block_defs {
        let numeric = blocks.next_id;
        blocks.next_id += 1;
        blocks.name_to_id.insert(def.id.clone(), numeric);
        blocks.id_to_name.insert(numeric, def.id.clone());
        blocks.by_id.insert(def.id.clone(), def);
    }

    // --- Items (Alpha core) ---
    let item_defs = vec![
        ItemDef { id: "oak_log_item".into(), name: "Oak Log".into(), max_stack: 64, category: "material".into(), place_as_block: Some("oak_log".into()), fuel_value: 1.5, hunger_restore: 0.0, health_restore: 0.0, tool_type: None, tool_tier: 0, attack_damage: 1.0, alpha_core: true },
        ItemDef { id: "stick".into(), name: "Stick".into(), max_stack: 64, category: "material".into(), place_as_block: None, fuel_value: 0.5, hunger_restore: 0.0, health_restore: 0.0, tool_type: None, tool_tier: 0, attack_damage: 1.0, alpha_core: true },
        ItemDef { id: "coal".into(), name: "Coal".into(), max_stack: 64, category: "material".into(), place_as_block: None, fuel_value: 8.0, hunger_restore: 0.0, health_restore: 0.0, tool_type: None, tool_tier: 0, attack_damage: 0.0, alpha_core: true },
        ItemDef { id: "iron_ore_item".into(), name: "Iron Ore".into(), max_stack: 64, category: "material".into(), place_as_block: None, fuel_value: 0.0, hunger_restore: 0.0, health_restore: 0.0, tool_type: None, tool_tier: 0, attack_damage: 0.0, alpha_core: true },
        ItemDef { id: "iron_ingot".into(), name: "Iron Ingot".into(), max_stack: 64, category: "material".into(), place_as_block: None, fuel_value: 0.0, hunger_restore: 0.0, health_restore: 0.0, tool_type: None, tool_tier: 0, attack_damage: 0.0, alpha_core: true },
        ItemDef { id: "fiber".into(), name: "Fiber".into(), max_stack: 64, category: "material".into(), place_as_block: None, fuel_value: 0.0, hunger_restore: 0.0, health_restore: 0.0, tool_type: None, tool_tier: 0, attack_damage: 0.0, alpha_core: true },
        ItemDef { id: "feather".into(), name: "Feather".into(), max_stack: 64, category: "material".into(), place_as_block: None, fuel_value: 0.0, hunger_restore: 0.0, health_restore: 0.0, tool_type: None, tool_tier: 0, attack_damage: 0.0, alpha_core: true },
        ItemDef { id: "wooden_pickaxe".into(), name: "Wooden Pickaxe".into(), max_stack: 1, category: "tool".into(), place_as_block: None, fuel_value: 0.0, hunger_restore: 0.0, health_restore: 0.0, tool_type: Some("pickaxe".into()), tool_tier: 1, attack_damage: 2.0, alpha_core: true },
        ItemDef { id: "wooden_axe".into(), name: "Wooden Axe".into(), max_stack: 1, category: "tool".into(), place_as_block: None, fuel_value: 0.0, hunger_restore: 0.0, health_restore: 0.0, tool_type: Some("axe".into()), tool_tier: 1, attack_damage: 3.0, alpha_core: true },
        ItemDef { id: "wooden_shovel".into(), name: "Wooden Shovel".into(), max_stack: 1, category: "tool".into(), place_as_block: None, fuel_value: 0.0, hunger_restore: 0.0, health_restore: 0.0, tool_type: Some("shovel".into()), tool_tier: 1, attack_damage: 1.5, alpha_core: true },
        ItemDef { id: "stone_pickaxe".into(), name: "Stone Pickaxe".into(), max_stack: 1, category: "tool".into(), place_as_block: None, fuel_value: 0.0, hunger_restore: 0.0, health_restore: 0.0, tool_type: Some("pickaxe".into()), tool_tier: 2, attack_damage: 3.0, alpha_core: true },
        ItemDef { id: "wooden_blade".into(), name: "Wooden Blade".into(), max_stack: 1, category: "weapon".into(), place_as_block: None, fuel_value: 0.0, hunger_restore: 0.0, health_restore: 0.0, tool_type: Some("sword".into()), tool_tier: 1, attack_damage: 4.0, alpha_core: true },
        ItemDef { id: "stone_blade".into(), name: "Stone Blade".into(), max_stack: 1, category: "weapon".into(), place_as_block: None, fuel_value: 0.0, hunger_restore: 0.0, health_restore: 0.0, tool_type: Some("sword".into()), tool_tier: 2, attack_damage: 5.0, alpha_core: true },
        ItemDef { id: "hunting_bow".into(), name: "Hunting Bow".into(), max_stack: 1, category: "weapon".into(), place_as_block: None, fuel_value: 0.0, hunger_restore: 0.0, health_restore: 0.0, tool_type: Some("bow".into()), tool_tier: 1, attack_damage: 0.0, alpha_core: true },
        ItemDef { id: "stone_bolt".into(), name: "Stone Bolt".into(), max_stack: 64, category: "ammo".into(), place_as_block: None, fuel_value: 0.0, hunger_restore: 0.0, health_restore: 0.0, tool_type: None, tool_tier: 0, attack_damage: 3.0, alpha_core: true },
        ItemDef { id: "apple".into(), name: "Apple".into(), max_stack: 64, category: "food".into(), place_as_block: None, fuel_value: 0.0, hunger_restore: 4.0, health_restore: 0.0, tool_type: None, tool_tier: 0, attack_damage: 0.0, alpha_core: true },
        ItemDef { id: "bread".into(), name: "Bread".into(), max_stack: 64, category: "food".into(), place_as_block: None, fuel_value: 0.0, hunger_restore: 5.0, health_restore: 0.0, tool_type: None, tool_tier: 0, attack_damage: 0.0, alpha_core: true },
        ItemDef { id: "raw_meat".into(), name: "Raw Meat".into(), max_stack: 64, category: "food".into(), place_as_block: None, fuel_value: 0.0, hunger_restore: 3.0, health_restore: 0.0, tool_type: None, tool_tier: 0, attack_damage: 0.0, alpha_core: true },
        ItemDef { id: "cooked_meat".into(), name: "Cooked Meat".into(), max_stack: 64, category: "food".into(), place_as_block: None, fuel_value: 0.0, hunger_restore: 8.0, health_restore: 0.0, tool_type: None, tool_tier: 0, attack_damage: 0.0, alpha_core: true },
        ItemDef { id: "torch_item".into(), name: "Torch".into(), max_stack: 64, category: "utility".into(), place_as_block: Some("torch".into()), fuel_value: 0.0, hunger_restore: 0.0, health_restore: 0.0, tool_type: None, tool_tier: 0, attack_damage: 0.0, alpha_core: true },
        ItemDef { id: "oak_planks".into(), name: "Oak Planks".into(), max_stack: 64, category: "material".into(), place_as_block: Some("oak_planks".into()), fuel_value: 1.0, hunger_restore: 0.0, health_restore: 0.0, tool_type: None, tool_tier: 0, attack_damage: 0.0, alpha_core: true },
        ItemDef { id: "stone".into(), name: "Slate Stone".into(), max_stack: 64, category: "material".into(), place_as_block: Some("stone".into()), fuel_value: 0.0, hunger_restore: 0.0, health_restore: 0.0, tool_type: None, tool_tier: 0, attack_damage: 0.0, alpha_core: false },
    ];

    for def in item_defs {
        let numeric = items.next_id;
        items.next_id += 1;
        items.name_to_id.insert(def.id.clone(), numeric);
        items.id_to_name.insert(numeric, def.id.clone());
        items.by_id.insert(def.id.clone(), def);
    }

    // --- Mobs (Alpha core) ---
    let mob_defs = vec![
        MobDef {
            id: "meadow_deer".into(),
            name: "Meadow Deer".into(),
            category: "passive".into(),
            health: 10.0,
            speed: 3.5,
            detect_range: 12.0,
            attack_range: 0.0,
            damage: 0.0,
            model: "meadow_deer".into(),
            drops: vec![
                DropEntry { item: "hide".into(), min: 0, max: 2, chance: 0.8 },
                DropEntry { item: "raw_meat".into(), min: 1, max: 2, chance: 1.0 },
            ],
            alpha_core: true,
            habitat: vec!["plains".into(), "forest".into()],
        },
        MobDef {
            id: "cluckbird".into(),
            name: "Cluckbird".into(),
            category: "passive".into(),
            health: 4.0,
            speed: 2.0,
            detect_range: 8.0,
            attack_range: 0.0,
            damage: 0.0,
            model: "cluckbird".into(),
            drops: vec![
                DropEntry { item: "feather".into(), min: 0, max: 2, chance: 0.9 },
                DropEntry { item: "egg".into(), min: 0, max: 1, chance: 0.3 },
            ],
            alpha_core: true,
            habitat: vec!["plains".into(), "forest".into()],
        },
        MobDef {
            id: "timber_bear".into(),
            name: "Timber Bear".into(),
            category: "neutral".into(),
            health: 30.0,
            speed: 2.8,
            detect_range: 10.0,
            attack_range: 2.0,
            damage: 6.0,
            model: "timber_bear".into(),
            drops: vec![
                DropEntry { item: "leather".into(), min: 1, max: 3, chance: 1.0 },
                DropEntry { item: "raw_meat".into(), min: 2, max: 4, chance: 1.0 },
            ],
            alpha_core: true,
            habitat: vec!["forest".into(), "mountain".into()],
        },
        MobDef {
            id: "hollow_walker".into(),
            name: "Hollow Walker".into(),
            category: "hostile".into(),
            health: 20.0,
            speed: 1.8,
            detect_range: 16.0,
            attack_range: 1.5,
            damage: 4.0,
            model: "hollow_walker".into(),
            drops: vec![
                DropEntry { item: "bone".into(), min: 0, max: 2, chance: 0.7 },
                DropEntry { item: "hollow_fragment".into(), min: 0, max: 1, chance: 0.4 },
            ],
            alpha_core: true,
            habitat: vec!["plains".into(), "forest".into()],
        },
        MobDef {
            id: "thorn_crawler".into(),
            name: "Thorn Crawler".into(),
            category: "hostile".into(),
            health: 12.0,
            speed: 4.0,
            detect_range: 10.0,
            attack_range: 1.2,
            damage: 3.0,
            model: "thorn_crawler".into(),
            drops: vec![
                DropEntry { item: "thorn_fragment".into(), min: 0, max: 2, chance: 0.8 },
                DropEntry { item: "fiber".into(), min: 0, max: 1, chance: 0.5 },
            ],
            alpha_core: true,
            habitat: vec!["forest".into(), "cave".into()],
        },
    ];

    for def in mob_defs {
        let numeric = mobs.next_id;
        mobs.next_id += 1;
        mobs.name_to_id.insert(def.id.clone(), numeric);
        mobs.id_to_name.insert(numeric, def.id.clone());
        mobs.by_id.insert(def.id.clone(), def);
    }

    info!("Loaded {} blocks, {} items, {} mobs (Alpha core)", blocks.by_id.len(), items.by_id.len(), mobs.by_id.len());
}
