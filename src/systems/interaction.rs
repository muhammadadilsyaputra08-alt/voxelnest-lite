use bevy::prelude::*;
use crate::components::{Chunk, ChunkMeshNeedsUpdate, PlayerCamera};
use crate::resources::{
    BlockRegistry, GameMode, GameSettings, Inventory, InventorySlot, ItemRegistry, PlayerStats,
    TouchInputState,
};
use crate::world::VoxelWorld;

pub fn block_interaction(
    mouse: Res<ButtonInput<MouseButton>>,
    touch: Res<TouchInputState>,
    keyboard: Res<ButtonInput<KeyCode>>,
    cam_query: Query<&Transform, With<PlayerCamera>>,
    settings: Res<GameSettings>,
    mut inventory: ResMut<Inventory>,
    stats: Res<PlayerStats>,
    mut voxel_world: ResMut<VoxelWorld>,
    blocks: Res<BlockRegistry>,
    items: Res<ItemRegistry>,
    mut commands: Commands,
    chunk_query: Query<(Entity, &Chunk)>,
) {
    let dig = mouse.just_pressed(MouseButton::Left)
        || touch.primary_action
        || keyboard.just_pressed(KeyCode::KeyX);
    let place = mouse.just_pressed(MouseButton::Right)
        || touch.secondary_action
        || keyboard.just_pressed(KeyCode::KeyC);

    if !dig && !place {
        return;
    }

    let Ok(cam_tf) = cam_query.get_single() else { return };
    let origin = cam_tf.translation;
    let direction = *cam_tf.forward();

    let Some((hit_pos, normal)) = voxel_world.raycast(origin, direction, 6.0, &blocks) else {
        return;
    };

    if dig {
        let id = voxel_world.get_block(hit_pos);
        if id == 0 {
            return;
        }
        if let Some(name) = blocks.id_to_name.get(&id) {
            if let Some(def) = blocks.by_id.get(name) {
                if def.hardness < 0.0 {
                    return;
                }
                if let Some(drop_item) = &def.drops {
                    add_to_inventory(&mut inventory, drop_item, 1);
                }
            }
        }
        if voxel_world.set_block(hit_pos, 0).is_some() {
            for cc in voxel_world.dirty_chunks_for(hit_pos) {
                mark_chunk_dirty(&mut commands, &chunk_query, cc);
            }
            info!("Broke block at {:?}", hit_pos);
        }
    } else if place {
        let place_pos = hit_pos
            + IVec3::new(
                normal.x.round() as i32,
                normal.y.round() as i32,
                normal.z.round() as i32,
            );
        if (place_pos.as_vec3() + Vec3::splat(0.5) - origin).length() < 1.3 {
            return;
        }
        if let Some(slot) = inventory.slots.get(stats.selected_slot).and_then(|s| s.as_ref()) {
            if let Some(item_def) = items.by_id.get(&slot.item_name) {
                if let Some(block_name) = &item_def.place_as_block {
                    if let Some(&block_id) = blocks.name_to_id.get(block_name) {
                        if voxel_world.get_block(place_pos) == 0 {
                            if voxel_world.set_block(place_pos, block_id).is_some() {
                                for cc in voxel_world.dirty_chunks_for(place_pos) {
                                    mark_chunk_dirty(&mut commands, &chunk_query, cc);
                                }
                                if settings.mode == GameMode::Survival {
                                    if let Some(slot) = inventory.slots.get_mut(stats.selected_slot) {
                                        if let Some(s) = slot {
                                            s.count = s.count.saturating_sub(1);
                                            if s.count == 0 {
                                                *slot = None;
                                            }
                                        }
                                    }
                                }
                                info!("Placed {} at {:?}", block_name, place_pos);
                            }
                        }
                    }
                }
            }
        }
    }
}

fn mark_chunk_dirty(
    commands: &mut Commands,
    chunk_query: &Query<(Entity, &Chunk)>,
    coord: IVec3,
) {
    for (entity, chunk) in chunk_query.iter() {
        if chunk.coord == coord {
            commands.entity(entity).insert(ChunkMeshNeedsUpdate);
            break;
        }
    }
}

fn add_to_inventory(inv: &mut Inventory, item_name: &str, count: u32) {
    for slot in inv.slots.iter_mut() {
        if let Some(s) = slot {
            if s.item_name == item_name {
                s.count += count;
                return;
            }
        }
    }
    for slot in inv.slots.iter_mut() {
        if slot.is_none() {
            *slot = Some(InventorySlot {
                item_name: item_name.to_string(),
                count,
            });
            return;
        }
    }
}
