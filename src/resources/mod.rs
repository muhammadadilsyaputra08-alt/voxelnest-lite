use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::components::{BlockId, ItemId, MobId, MobCategory};

// ---------- Registries (data-driven from JSON) ----------

#[derive(Resource, Default, Debug)]
pub struct BlockRegistry {
    pub by_id: HashMap<String, BlockDef>,
    pub id_to_name: HashMap<u16, String>,
    pub name_to_id: HashMap<String, u16>,
    pub next_id: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockDef {
    pub id: String,
    pub name: String,
    pub hardness: f32,
    pub transparent: bool,
    pub solid: bool,
    pub drops: Option<String>, // item id
    pub texture: TextureFaces,
    pub light_emission: u8,
    pub alpha_core: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TextureFaces {
    pub all: Option<String>,
    pub top: Option<String>,
    pub side: Option<String>,
    pub bottom: Option<String>,
}

#[derive(Resource, Default, Debug)]
pub struct ItemRegistry {
    pub by_id: HashMap<String, ItemDef>,
    pub id_to_name: HashMap<u16, String>,
    pub name_to_id: HashMap<String, u16>,
    pub next_id: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemDef {
    pub id: String,
    pub name: String,
    pub max_stack: u32,
    pub category: String, // tool, food, material, etc.
    pub place_as_block: Option<String>,
    pub fuel_value: f32,
    pub hunger_restore: f32,
    pub health_restore: f32,
    pub tool_type: Option<String>,
    pub tool_tier: u8,
    pub attack_damage: f32,
    pub alpha_core: bool,
}

#[derive(Resource, Default, Debug)]
pub struct MobRegistry {
    pub by_id: HashMap<String, MobDef>,
    pub id_to_name: HashMap<u16, String>,
    pub name_to_id: HashMap<String, u16>,
    pub next_id: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MobDef {
    pub id: String,
    pub name: String,
    pub category: String,
    pub health: f32,
    pub speed: f32,
    pub detect_range: f32,
    pub attack_range: f32,
    pub damage: f32,
    pub model: String,
    pub drops: Vec<DropEntry>,
    pub alpha_core: bool,
    pub habitat: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DropEntry {
    pub item: String,
    pub min: u32,
    pub max: u32,
    pub chance: f32,
}

// ---------- Player runtime ----------
#[derive(Resource, Debug)]
pub struct PlayerStats {
    pub health: f32,
    pub max_health: f32,
    pub hunger: f32,
    pub max_hunger: f32,
    pub selected_slot: usize,
}

impl Default for PlayerStats {
    fn default() -> Self {
        Self {
            health: 20.0,
            max_health: 20.0,
            hunger: 20.0,
            max_hunger: 20.0,
            selected_slot: 0,
        }
    }
}

#[derive(Resource, Debug, Clone)]
pub struct Inventory {
    pub slots: Vec<Option<InventorySlot>>,
    pub hotbar_size: usize,
}

#[derive(Debug, Clone)]
pub struct InventorySlot {
    pub item_name: String,
    pub count: u32,
}

impl Default for Inventory {
    fn default() -> Self {
        let mut slots = vec![None; 36]; // 9 hotbar + 27 main
        // Give starter items for Alpha
        slots[0] = Some(InventorySlot { item_name: "wooden_pickaxe".into(), count: 1 });
        slots[1] = Some(InventorySlot { item_name: "wooden_axe".into(), count: 1 });
        slots[2] = Some(InventorySlot { item_name: "wooden_shovel".into(), count: 1 });
        slots[3] = Some(InventorySlot { item_name: "torch_item".into(), count: 16 });
        slots[4] = Some(InventorySlot { item_name: "apple".into(), count: 8 });
        Self {
            slots,
            hotbar_size: 9,
        }
    }
}

// ---------- World / Game ----------
#[derive(Resource, Debug)]
pub struct WorldSeed(pub u64);

impl Default for WorldSeed {
    fn default() -> Self {
        Self(42)
    }
}

#[derive(Resource, Debug)]
pub struct TimeOfDay {
    pub time: f32, // 0.0 - 1.0 (0 = dawn, 0.25 = noon, 0.5 = dusk, 0.75 = midnight)
    pub day_length_secs: f32,
}

impl Default for TimeOfDay {
    fn default() -> Self {
        Self {
            time: 0.25, // start at noon-ish
            day_length_secs: 1200.0, // 20 real minutes per day
        }
    }
}

#[derive(Resource, Debug)]
pub struct GameSettings {
    pub mode: GameMode,
    pub render_distance: i32,
    pub touch_look_sensitivity: f32,
    pub touch_move_deadzone: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameMode {
    Survival,
    Creative,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            mode: GameMode::Survival,
            render_distance: 4,
            touch_look_sensitivity: 0.004,
            touch_move_deadzone: 20.0,
        }
    }
}

// ---------- Touch input (Android optimized) ----------
#[derive(Resource, Debug, Default)]
pub struct TouchInputState {
    pub left_stick: Vec2,   // virtual joystick for movement
    pub look_delta: Vec2,   // right side drag for look
    pub primary_action: bool, // dig / place / attack
    pub secondary_action: bool,
    pub jump: bool,
    pub inventory_toggle: bool,
}
