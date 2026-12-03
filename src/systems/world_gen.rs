use bevy::prelude::*;
use crate::components::{Chunk, ChunkMeshNeedsUpdate};
use crate::resources::{BlockRegistry, WorldSeed};
use crate::world::{generate_chunk_data, mesh_chunk_world, VoxelWorld, CHUNK_SIZE};

#[derive(Resource)]
pub struct TerrainMaterial(pub Handle<StandardMaterial>);

pub fn generate_initial_world(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    asset_server: Res<AssetServer>,
    mut voxel_world: ResMut<VoxelWorld>,
    seed: Res<WorldSeed>,
    blocks: Res<BlockRegistry>,
) {
    let atlas_handle: Handle<Image> = asset_server.load("textures/blocks_atlas.png");
    let terrain_mat = materials.add(StandardMaterial {
        base_color_texture: Some(atlas_handle),
        perceptual_roughness: 0.95,
        metallic: 0.0,
        alpha_mode: AlphaMode::Mask(0.5),
        ..default()
    });
    commands.insert_resource(TerrainMaterial(terrain_mat.clone()));

    let range = 3;
    // First populate all chunk data so cross-chunk meshing sees neighbors
    for cx in -range..=range {
        for cz in -range..=range {
            let coord = IVec3::new(cx, 0, cz);
            let data = generate_chunk_data(coord, seed.0, &blocks);
            voxel_world.chunks.insert(coord, data);
        }
    }

    // Then mesh with full world visibility
    for cx in -range..=range {
        for cz in -range..=range {
            let coord = IVec3::new(cx, 0, cz);
            if let Some(data) = voxel_world.chunks.get(&coord) {
                let mesh = mesh_chunk_world(data, &voxel_world, &blocks);
                let mesh_handle = meshes.add(mesh);
                let world_offset = Vec3::new(
                    (coord.x * CHUNK_SIZE) as f32,
                    0.0,
                    (coord.z * CHUNK_SIZE) as f32,
                );
                commands.spawn((
                    PbrBundle {
                        mesh: mesh_handle,
                        material: terrain_mat.clone(),
                        transform: Transform::from_translation(world_offset),
                        ..default()
                    },
                    Chunk { coord },
                    Name::new(format!("Chunk_{}_{}", cx, cz)),
                ));
            }
        }
    }

    info!("Generated {} chunks (cross-chunk culling)", (range * 2 + 1) * (range * 2 + 1));
}

pub fn setup_lighting(mut commands: Commands) {
    commands.spawn(DirectionalLightBundle {
        directional_light: DirectionalLight {
            illuminance: 14000.0,
            shadows_enabled: true,
            ..default()
        },
        transform: Transform::from_xyz(40.0, 80.0, 20.0).looking_at(Vec3::ZERO, Vec3::Y),
        ..default()
    });
}

pub fn remesh_dirty_chunks(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    voxel_world: Res<VoxelWorld>,
    blocks: Res<BlockRegistry>,
    terrain_mat: Option<Res<TerrainMaterial>>,
    dirty: Query<(Entity, &Chunk), With<ChunkMeshNeedsUpdate>>,
) {
    let mat = terrain_mat.map(|t| t.0.clone());
    for (entity, chunk_comp) in dirty.iter() {
        if let Some(data) = voxel_world.chunks.get(&chunk_comp.coord) {
            let new_mesh = mesh_chunk_world(data, &voxel_world, &blocks);
            let mut entity_cmds = commands.entity(entity);
            entity_cmds.insert(meshes.add(new_mesh));
            if let Some(ref m) = mat {
                entity_cmds.insert(m.clone());
            }
            entity_cmds.remove::<ChunkMeshNeedsUpdate>();
        }
    }
}
