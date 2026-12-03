//! Basic crafting system based on PRD §9 recipes.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::resources::{Inventory, InventorySlot, ItemRegistry, PlayerStats};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recipe {
    pub result: String,
    pub result_count: u32,
    pub ingredients: Vec<(String, u32)>, // (item_id, count)
}

#[derive(Resource, Default)]
pub struct RecipeBook {
    pub recipes: Vec<Recipe>,
}

impl RecipeBook {
    pub fn load_default() -> Self {
        let recipes = vec![
            Recipe {
                result: "oak_planks".into(), // treated as item that places block
                result_count: 4,
                ingredients: vec![("oak_log_item".into(), 1)],
            },
            Recipe {
                result: "stick".into(),
                result_count: 4,
                ingredients: vec![("oak_planks".into(), 2)],
            },
            Recipe {
                result: "wooden_pickaxe".into(),
                result_count: 1,
                ingredients: vec![("oak_planks".into(), 3), ("stick".into(), 2)],
            },
            Recipe {
                result: "wooden_axe".into(),
                result_count: 1,
                ingredients: vec![("oak_planks".into(), 3), ("stick".into(), 2)],
            },
            Recipe {
                result: "wooden_shovel".into(),
                result_count: 1,
                ingredients: vec![("oak_planks".into(), 1), ("stick".into(), 2)],
            },
            Recipe {
                result: "wooden_blade".into(),
                result_count: 1,
                ingredients: vec![("oak_planks".into(), 2), ("stick".into(), 1)],
            },
            Recipe {
                result: "torch_item".into(),
                result_count: 4,
                ingredients: vec![("stick".into(), 1), ("coal".into(), 1)],
            },
            Recipe {
                result: "stone_pickaxe".into(),
                result_count: 1,
                ingredients: vec![("stone".into(), 3), ("stick".into(), 2)],
            },
            Recipe {
                result: "stone_blade".into(),
                result_count: 1,
                ingredients: vec![("stone".into(), 2), ("stick".into(), 1)],
            },
        ];
        Self { recipes }
    }

    pub fn can_craft(&self, inv: &Inventory, recipe: &Recipe) -> bool {
        for (item, need) in &recipe.ingredients {
            let have = count_item(inv, item);
            if have < *need {
                return false;
            }
        }
        true
    }

    pub fn craft(&self, inv: &mut Inventory, recipe: &Recipe) -> bool {
        if !self.can_craft(inv, recipe) {
            return false;
        }
        for (item, need) in &recipe.ingredients {
            remove_item(inv, item, *need);
        }
        add_item(inv, &recipe.result, recipe.result_count);
        true
    }
}

fn count_item(inv: &Inventory, name: &str) -> u32 {
    inv.slots
        .iter()
        .filter_map(|s| s.as_ref())
        .filter(|s| s.item_name == name)
        .map(|s| s.count)
        .sum()
}

fn remove_item(inv: &mut Inventory, name: &str, mut amount: u32) {
    for slot in inv.slots.iter_mut() {
        if amount == 0 {
            break;
        }
        if let Some(s) = slot {
            if s.item_name == name {
                let take = s.count.min(amount);
                s.count -= take;
                amount -= take;
                if s.count == 0 {
                    *slot = None;
                }
            }
        }
    }
}

fn add_item(inv: &mut Inventory, name: &str, count: u32) {
    for slot in inv.slots.iter_mut() {
        if let Some(s) = slot {
            if s.item_name == name {
                s.count += count;
                return;
            }
        }
    }
    for slot in inv.slots.iter_mut() {
        if slot.is_none() {
            *slot = Some(InventorySlot {
                item_name: name.to_string(),
                count,
            });
            return;
        }
    }
}

/// Keyboard shortcut: press R to try crafting the first possible recipe (Alpha convenience).
pub fn crafting_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    recipes: Res<RecipeBook>,
    mut inventory: ResMut<Inventory>,
) {
    if keyboard.just_pressed(KeyCode::KeyR) {
        for recipe in &recipes.recipes {
            if recipes.craft(&mut inventory, recipe) {
                info!("Crafted {} x{}", recipe.result, recipe.result_count);
                break;
            }
        }
    }
}
