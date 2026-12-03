//! Voxel world: storage, generation, atlas meshing, cross-chunk aware culling, raycast.

use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use noise::{NoiseFn, Perlin};
use std::collections::HashMap;

use crate::resources::BlockRegistry;

pub const CHUNK_SIZE: i32 = 16;
pub const WORLD_HEIGHT: i32 = 64;
pub const SEA_LEVEL: i32 = 32;

#[derive(Clone, Debug)]
pub struct ChunkData {
    pub blocks: Vec<u16>,
    pub coord: IVec3,
}

impl ChunkData {
    pub fn new(coord: IVec3) -> Self {
        Self {
            blocks: vec![0; (CHUNK_SIZE * WORLD_HEIGHT * CHUNK_SIZE) as usize],
            coord,
        }
    }

    #[inline]
    pub fn index(x: i32, y: i32, z: i32) -> usize {
        (x + z * CHUNK_SIZE + y * CHUNK_SIZE * CHUNK_SIZE) as usize
    }

    pub fn get(&self, x: i32, y: i32, z: i32) -> u16 {
        if x < 0 || y < 0 || z < 0 || x >= CHUNK_SIZE || y >= WORLD_HEIGHT || z >= CHUNK_SIZE {
            return 0;
        }
        self.blocks[Self::index(x, y, z)]
    }

    pub fn set(&mut self, x: i32, y: i32, z: i32, id: u16) {
        if x < 0 || y < 0 || z < 0 || x >= CHUNK_SIZE || y >= WORLD_HEIGHT || z >= CHUNK_SIZE {
            return;
        }
        self.blocks[Self::index(x, y, z)] = id;
    }
}

#[derive(Resource, Default)]
pub struct VoxelWorld {
    pub chunks: HashMap<IVec3, ChunkData>,
}

impl VoxelWorld {
    pub fn chunk_coord(world_pos: IVec3) -> IVec3 {
        IVec3::new(
            world_pos.x.div_euclid(CHUNK_SIZE),
            0,
            world_pos.z.div_euclid(CHUNK_SIZE),
        )
    }

    pub fn local_pos(world_pos: IVec3) -> IVec3 {
        IVec3::new(
            world_pos.x.rem_euclid(CHUNK_SIZE),
            world_pos.y.clamp(0, WORLD_HEIGHT - 1),
            world_pos.z.rem_euclid(CHUNK_SIZE),
        )
    }

    pub fn get_block(&self, world_pos: IVec3) -> u16 {
        let cc = Self::chunk_coord(world_pos);
        let lp = Self::local_pos(world_pos);
        self.chunks.get(&cc).map(|c| c.get(lp.x, lp.y, lp.z)).unwrap_or(0)
    }

    pub fn is_solid_world(&self, world_pos: IVec3, registry: &BlockRegistry) -> bool {
        let id = self.get_block(world_pos);
        if id == 0 {
            return false;
        }
        registry
            .id_to_name
            .get(&id)
            .and_then(|n| registry.by_id.get(n))
            .map(|d| d.solid)
            .unwrap_or(true)
    }

    pub fn set_block(&mut self, world_pos: IVec3, id: u16) -> Option<IVec3> {
        let cc = Self::chunk_coord(world_pos);
        let lp = Self::local_pos(world_pos);
        if let Some(chunk) = self.chunks.get_mut(&cc) {
            chunk.set(lp.x, lp.y, lp.z, id);
            Some(cc)
        } else {
            None
        }
    }

    /// Chunks that need remesh when a block at `world_pos` changes (self + edge neighbors).
    pub fn dirty_chunks_for(&self, world_pos: IVec3) -> Vec<IVec3> {
        let cc = Self::chunk_coord(world_pos);
        let lp = Self::local_pos(world_pos);
        let mut out = vec![cc];
        if lp.x == 0 {
            out.push(cc + IVec3::new(-1, 0, 0));
        }
        if lp.x == CHUNK_SIZE - 1 {
            out.push(cc + IVec3::new(1, 0, 0));
        }
        if lp.z == 0 {
            out.push(cc + IVec3::new(0, 0, -1));
        }
        if lp.z == CHUNK_SIZE - 1 {
            out.push(cc + IVec3::new(0, 0, 1));
        }
        out
    }

    pub fn raycast(
        &self,
        origin: Vec3,
        direction: Vec3,
        max_dist: f32,
        registry: &BlockRegistry,
    ) -> Option<(IVec3, Vec3)> {
        let dir = direction.normalize_or_zero();
        if dir == Vec3::ZERO {
            return None;
        }
        let mut t = 0.0;
        let step = 0.08;
        let mut last_pos = origin;
        while t < max_dist {
            let pos = origin + dir * t;
            let ip = IVec3::new(pos.x.floor() as i32, pos.y.floor() as i32, pos.z.floor() as i32);
            let id = self.get_block(ip);
            if id != 0 {
                if let Some(name) = registry.id_to_name.get(&id) {
                    if let Some(def) = registry.by_id.get(name) {
                        if def.solid || def.id == "oak_leaves" || def.id == "clear_glass" {
                            let normal = Vec3::new(
                                if last_pos.x.floor() != pos.x.floor() {
                                    if dir.x > 0.0 { -1.0 } else { 1.0 }
                                } else { 0.0 },
                                if last_pos.y.floor() != pos.y.floor() {
                                    if dir.y > 0.0 { -1.0 } else { 1.0 }
                                } else { 0.0 },
                                if last_pos.z.floor() != pos.z.floor() {
                                    if dir.z > 0.0 { -1.0 } else { 1.0 }
                                } else { 0.0 },
                            )
                            .normalize_or_zero();
                            return Some((ip, if normal == Vec3::ZERO { Vec3::Y } else { normal }));
                        }
                    }
                }
            }
            last_pos = pos;
            t += step;
        }
        None
    }
}

fn atlas_uv(tile: &str) -> [f32; 4] {
    match tile {
        "grass_block_top" => [0.0, 0.0, 0.0625, 0.142857],
        "grass_block_side" => [0.0625, 0.0, 0.125, 0.142857],
        "grass_block_bottom" | "dirt" => [0.1875, 0.0, 0.25, 0.142857],
        "stone" => [0.3125, 0.0, 0.375, 0.142857],
        "sand" => [0.4375, 0.0, 0.5, 0.142857],
        "bedrock" => [0.6875, 0.0, 0.75, 0.142857],
        "oak_log_top" | "oak_log_bottom" => [0.875, 0.0, 0.9375, 0.142857],
        "oak_log_side" => [0.9375, 0.0, 1.0, 0.142857],
        "oak_leaves" => [0.625, 0.142857, 0.6875, 0.285714],
        "coal_ore" => [0.25, 0.285714, 0.3125, 0.428571],
        "iron_ore" => [0.375, 0.285714, 0.4375, 0.428571],
        "oak_planks" => [0.75, 0.285714, 0.8125, 0.428571],
        "stone_bricks" => [0.9375, 0.285714, 1.0, 0.428571],
        "clear_glass" => [0.375, 0.428571, 0.4375, 0.571429],
        "torch" | "torch_sprite" => [0.6875, 0.571429, 0.75, 0.714286],
        _ => [0.3125, 0.0, 0.375, 0.142857],
    }
}

fn face_tile(block_name: &str, face: usize, registry: &BlockRegistry) -> String {
    if let Some(def) = registry.by_id.get(block_name) {
        let t = &def.texture;
        match face {
            2 => t.top.clone().or(t.all.clone()).unwrap_or_else(|| block_name.to_string()),
            3 => t.bottom.clone().or(t.all.clone()).unwrap_or_else(|| block_name.to_string()),
            _ => t.side.clone().or(t.all.clone()).unwrap_or_else(|| block_name.to_string()),
        }
    } else {
        block_name.to_string()
    }
}

const FACES: [(IVec3, [Vec3; 4], Vec3); 6] = [
    (IVec3::new(1, 0, 0), [Vec3::new(1.,0.,0.), Vec3::new(1.,1.,0.), Vec3::new(1.,1.,1.), Vec3::new(1.,0.,1.)], Vec3::X),
    (IVec3::new(-1, 0, 0), [Vec3::new(0.,0.,1.), Vec3::new(0.,1.,1.), Vec3::new(0.,1.,0.), Vec3::new(0.,0.,0.)], Vec3::NEG_X),
    (IVec3::new(0, 1, 0), [Vec3::new(0.,1.,0.), Vec3::new(0.,1.,1.), Vec3::new(1.,1.,1.), Vec3::new(1.,1.,0.)], Vec3::Y),
    (IVec3::new(0, -1, 0), [Vec3::new(0.,0.,1.), Vec3::new(0.,0.,0.), Vec3::new(1.,0.,0.), Vec3::new(1.,0.,1.)], Vec3::NEG_Y),
    (IVec3::new(0, 0, 1), [Vec3::new(0.,0.,1.), Vec3::new(1.,0.,1.), Vec3::new(1.,1.,1.), Vec3::new(0.,1.,1.)], Vec3::Z),
    (IVec3::new(0, 0, -1), [Vec3::new(1.,0.,0.), Vec3::new(0.,0.,0.), Vec3::new(0.,1.,0.), Vec3::new(1.,1.,0.)], Vec3::NEG_Z),
];

/// Mesh one chunk with **cross-chunk** solid checks via VoxelWorld.
pub fn mesh_chunk_world(
    chunk: &ChunkData,
    world: &VoxelWorld,
    registry: &BlockRegistry,
) -> Mesh {
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    let base_wx = chunk.coord.x * CHUNK_SIZE;
    let base_wz = chunk.coord.z * CHUNK_SIZE;

    for y in 0..WORLD_HEIGHT {
        for z in 0..CHUNK_SIZE {
            for x in 0..CHUNK_SIZE {
                let id = chunk.get(x, y, z);
                if id == 0 {
                    continue;
                }
                let block_name = registry
                    .id_to_name
                    .get(&id)
                    .cloned()
                    .unwrap_or_else(|| "stone".into());
                let base = Vec3::new(x as f32, y as f32, z as f32);

                for (face_idx, (offset, face_verts, normal)) in FACES.iter().enumerate() {
                    let nwx = base_wx + x + offset.x;
                    let nwy = y + offset.y;
                    let nwz = base_wz + z + offset.z;
                    let neighbor_solid = if nwy < 0 {
                        true
                    } else if nwy >= WORLD_HEIGHT {
                        false
                    } else {
                        world.is_solid_world(IVec3::new(nwx, nwy, nwz), registry)
                    };
                    if neighbor_solid {
                        continue;
                    }

                    let tile = face_tile(&block_name, face_idx, registry);
                    let [u0, v0, u1, v1] = atlas_uv(&tile);
                    let uv_corners = [[u0, v1], [u0, v0], [u1, v0], [u1, v1]];

                    let start = positions.len() as u32;
                    for (i, v) in face_verts.iter().enumerate() {
                        let p = base + *v;
                        positions.push([p.x, p.y, p.z]);
                        normals.push([normal.x, normal.y, normal.z]);
                        uvs.push(uv_corners[i]);
                    }
                    indices.extend_from_slice(&[start, start + 1, start + 2, start, start + 2, start + 3]);
                }
            }
        }
    }

    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Backward-compatible local-only mesh (used if world not available).
pub fn mesh_chunk(chunk: &ChunkData, registry: &BlockRegistry) -> Mesh {
    // Minimal world containing only this chunk
    let mut w = VoxelWorld::default();
    w.chunks.insert(chunk.coord, chunk.clone());
    mesh_chunk_world(chunk, &w, registry)
}

pub fn generate_chunk_data(coord: IVec3, seed: u64, registry: &BlockRegistry) -> ChunkData {
    let mut chunk = ChunkData::new(coord);
    let perlin = Perlin::new(seed as u32);

    let grass = registry.name_to_id.get("grass_block").copied().unwrap_or(1);
    let dirt = registry.name_to_id.get("dirt").copied().unwrap_or(2);
    let stone = registry.name_to_id.get("stone").copied().unwrap_or(3);
    let bedrock = registry.name_to_id.get("bedrock").copied().unwrap_or(4);
    let sand = registry.name_to_id.get("sand").copied().unwrap_or(5);
    let coal = registry.name_to_id.get("coal_ore").copied().unwrap_or(0);
    let iron = registry.name_to_id.get("iron_ore").copied().unwrap_or(0);
    let log = registry.name_to_id.get("oak_log").copied().unwrap_or(0);
    let leaves = registry.name_to_id.get("oak_leaves").copied().unwrap_or(0);

    for lx in 0..CHUNK_SIZE {
        for lz in 0..CHUNK_SIZE {
            let wx = (coord.x * CHUNK_SIZE + lx) as f64;
            let wz = (coord.z * CHUNK_SIZE + lz) as f64;
            let n = perlin.get([wx * 0.03, wz * 0.03]);
            let height = ((n + 1.0) * 10.0 + 28.0) as i32;
            let height = height.clamp(8, WORLD_HEIGHT - 4);

            for y in 0..WORLD_HEIGHT {
                if y == 0 {
                    chunk.set(lx, y, lz, bedrock);
                } else if y < height - 4 {
                    let mut id = stone;
                    if coal != 0 && y < height - 8 {
                        let ore_n = perlin.get([wx * 0.15, y as f64 * 0.1, wz * 0.15]);
                        if ore_n > 0.68 {
                            id = coal;
                        } else if iron != 0 && ore_n > 0.58 && y < height - 12 {
                            id = iron;
                        }
                    }
                    chunk.set(lx, y, lz, id);
                } else if y < height {
                    chunk.set(lx, y, lz, dirt);
                } else if y == height {
                    if height < SEA_LEVEL + 2 {
                        chunk.set(lx, y, lz, sand);
                    } else {
                        chunk.set(lx, y, lz, grass);
                    }
                }
            }

            if log != 0 && leaves != 0 && height > SEA_LEVEL + 3
                && perlin.get([wx * 0.22, wz * 0.22]) > 0.78
            {
                let trunk_h = 3 + ((perlin.get([wx * 1.7, wz * 1.7]) * 2.0).abs() as i32);
                for ty in 1..=trunk_h {
                    if height + ty < WORLD_HEIGHT {
                        chunk.set(lx, height + ty, lz, log);
                    }
                }
                for dx in -2..=2 {
                    for dy in -1..=2 {
                        for dz in -2..=2 {
                            if dx * dx + dy * dy + dz * dz > 5 {
                                continue;
                            }
                            let lx2 = lx + dx;
                            let ly2 = height + trunk_h + dy;
                            let lz2 = lz + dz;
                            if lx2 >= 0 && lx2 < CHUNK_SIZE && lz2 >= 0 && lz2 < CHUNK_SIZE
                                && ly2 > 0 && ly2 < WORLD_HEIGHT
                                && chunk.get(lx2, ly2, lz2) == 0
                            {
                                chunk.set(lx2, ly2, lz2, leaves);
                            }
                        }
                    }
                }
            }
        }
    }
    chunk
}
