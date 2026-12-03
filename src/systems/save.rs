//! Minimal world + inventory save / load (JSON for Alpha).
//! Full binary chunk format can replace this later.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

use crate::resources::{Inventory, InventorySlot, PlayerStats, WorldSeed};
use crate::world::{VoxelWorld, CHUNK_SIZE, WORLD_HEIGHT};

const SAVE_DIR: &str = "saves";
const SAVE_FILE: &str = "world_alpha.json";

#[derive(Serialize, Deserialize)]
struct SaveData {
    seed: u64,
    player_health: f32,
    player_hunger: f32,
    selected_slot: usize,
    inventory: Vec<Option<SaveSlot>>,
    /// Sparse list of non-air blocks as (wx, wy, wz, block_id)
    blocks: Vec<(i32, i32, i32, u16)>,
}

#[derive(Serialize, Deserialize, Clone)]
struct SaveSlot {
    item_name: String,
    count: u32,
}

fn save_path() -> PathBuf {
    let mut p = PathBuf::from(SAVE_DIR);
    let _ = fs::create_dir_all(&p);
    p.push(SAVE_FILE);
    p
}

pub fn save_world(
    keyboard: Res<ButtonInput<KeyCode>>,
    voxel: Res<VoxelWorld>,
    inv: Res<Inventory>,
    stats: Res<PlayerStats>,
    seed: Res<WorldSeed>,
) {
    if !keyboard.just_pressed(KeyCode::F5) {
        return;
    }

    let mut blocks = Vec::new();
    for (coord, chunk) in &voxel.chunks {
        for y in 0..WORLD_HEIGHT {
            for z in 0..CHUNK_SIZE {
                for x in 0..CHUNK_SIZE {
                    let id = chunk.get(x, y, z);
                    if id != 0 {
                        let wx = coord.x * CHUNK_SIZE + x;
                        let wz = coord.z * CHUNK_SIZE + z;
                        blocks.push((wx, y, wz, id));
                    }
                }
            }
        }
    }

    let inventory: Vec<Option<SaveSlot>> = inv
        .slots
        .iter()
        .map(|s| {
            s.as_ref().map(|sl| SaveSlot {
                item_name: sl.item_name.clone(),
                count: sl.count,
            })
        })
        .collect();

    let data = SaveData {
        seed: seed.0,
        player_health: stats.health,
        player_hunger: stats.hunger,
        selected_slot: stats.selected_slot,
        inventory,
        blocks,
    };

    match serde_json::to_string_pretty(&data) {
        Ok(json) => {
            if let Err(e) = fs::write(save_path(), json) {
                error!("Save failed: {}", e);
            } else {
                info!("World saved ({} blocks) → {}", data.blocks.len(), SAVE_FILE);
            }
        }
        Err(e) => error!("Serialize failed: {}", e),
    }
}

pub fn load_world_hotkey(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut voxel: ResMut<VoxelWorld>,
    mut inv: ResMut<Inventory>,
    mut stats: ResMut<PlayerStats>,
    mut seed: ResMut<WorldSeed>,
) {
    if !keyboard.just_pressed(KeyCode::F9) {
        return;
    }

    let path = save_path();
    let Ok(text) = fs::read_to_string(&path) else {
        warn!("No save file found at {:?}", path);
        return;
    };

    let Ok(data) = serde_json::from_str::<SaveData>(&text) else {
        error!("Failed to parse save file");
        return;
    };

    seed.0 = data.seed;
    stats.health = data.player_health;
    stats.hunger = data.player_hunger;
    stats.selected_slot = data.selected_slot;

    inv.slots = data
        .inventory
        .into_iter()
        .map(|s| {
            s.map(|sl| InventorySlot {
                item_name: sl.item_name,
                count: sl.count,
            })
        })
        .collect();
    // Ensure length
    while inv.slots.len() < 36 {
        inv.slots.push(None);
    }

    // Clear existing and re-apply blocks (simple Alpha approach)
    for chunk in voxel.chunks.values_mut() {
        chunk.blocks.fill(0);
    }
    for (wx, wy, wz, id) in data.blocks {
        let _ = voxel.set_block(IVec3::new(wx, wy, wz), id);
    }

    info!("World loaded from {}", SAVE_FILE);
    // Note: meshes need remesh after load – mark all chunks dirty in full version
}
