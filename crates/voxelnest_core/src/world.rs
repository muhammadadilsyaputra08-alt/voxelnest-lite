//! Penyimpanan dunia voxel: chunk 16x16xH, meta per blok, raycast DDA, query tabrakan.
use crate::content::*;
use glam::{IVec3, Vec3};
use std::collections::HashMap;

pub const CS: i32 = 16;
pub const H: i32 = 96;
pub const SEA: i32 = 28;
pub type ChunkPos = (i32, i32);

#[derive(Clone)]
pub struct Chunk { pub pos: ChunkPos, pub blocks: Vec<BlockId>, pub meta: Vec<u8>, pub modified: bool, pub revision: u32 }
#[inline] pub fn idx(x: i32, y: i32, z: i32) -> usize { ((y * CS + z) * CS + x) as usize }
impl Chunk {
    pub fn new(pos: ChunkPos) -> Self { Chunk { pos, blocks: vec![0; (CS * CS * H) as usize], meta: vec![0; (CS * CS * H) as usize], modified: false, revision: 0 } }
    #[inline] pub fn get(&self, x: i32, y: i32, z: i32) -> BlockId { self.blocks[idx(x, y, z)] }
    #[inline] pub fn set(&mut self, x: i32, y: i32, z: i32, b: BlockId) { self.blocks[idx(x, y, z)] = b; }
    /// RLE sederhana untuk penyimpanan.
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        for arr in [&self.blocks, &self.meta] {
            let mut i = 0; while i < arr.len() { let v = arr[i]; let mut n = 1; while i + n < arr.len() && arr[i + n] == v && n < 65535 { n += 1; } out.extend_from_slice(&(n as u16).to_le_bytes()); out.push(v); i += n; }
        }
        out
    }
    pub fn decode(pos: ChunkPos, data: &[u8]) -> Option<Chunk> {
        let mut c = Chunk::new(pos); let total = c.blocks.len(); let (mut p, mut which, mut filled) = (0usize, 0, 0usize);
        while which < 2 {
            if p + 3 > data.len() { return None; }
            let n = u16::from_le_bytes([data[p], data[p + 1]]) as usize; let v = data[p + 2]; p += 3;
            let arr = if which == 0 { &mut c.blocks } else { &mut c.meta };
            if filled + n > total { return None; }
            for k in 0..n { arr[filled + k] = v; } filled += n; if filled == total { which += 1; filled = 0; }
        }
        Some(c)
    }
}
#[inline] pub fn split(v: i32) -> (i32, i32) { (v.div_euclid(CS), v.rem_euclid(CS)) }

pub struct World { pub seed: u32, pub chunks: HashMap<ChunkPos, Chunk> }
#[derive(Clone, Copy, Debug)]
pub struct Hit { pub pos: IVec3, pub normal: IVec3, pub dist: f32 }

impl World {
    pub fn new(seed: u32) -> Self { World { seed, chunks: HashMap::new() } }
    pub fn get(&self, x: i32, y: i32, z: i32) -> BlockId {
        if y < 0 { return 1.max(0); } if y >= H { return AIR; }
        let (cx, lx) = split(x); let (cz, lz) = split(z);
        self.chunks.get(&(cx, cz)).map_or(AIR, |c| c.get(lx, y, lz))
    }
    pub fn loaded(&self, x: i32, z: i32) -> bool { self.chunks.contains_key(&(split(x).0, split(z).0)) }
    pub fn meta(&self, x: i32, y: i32, z: i32) -> u8 {
        if !(0..H).contains(&y) { return 0; } let (cx, lx) = split(x); let (cz, lz) = split(z);
        self.chunks.get(&(cx, cz)).map_or(0, |c| c.meta[idx(lx, y, lz)])
    }
    /// Set blok + meta; menandai chunk (dan tetangga tepi) kotor. Mengembalikan chunk yang perlu di-remesh.
    pub fn set(&mut self, x: i32, y: i32, z: i32, b: BlockId, meta: u8) -> Vec<ChunkPos> {
        if !(0..H).contains(&y) { return vec![]; }
        let (cx, lx) = split(x); let (cz, lz) = split(z); let mut dirty = vec![];
        if let Some(c) = self.chunks.get_mut(&(cx, cz)) { let i = idx(lx, y, lz); c.blocks[i] = b; c.meta[i] = meta; c.modified = true; c.revision += 1; dirty.push((cx, cz)); } else { return dirty; }
        for (dx, dz, cond) in [(-1, 0, lx == 0), (1, 0, lx == CS - 1), (0, -1, lz == 0), (0, 1, lz == CS - 1)] { if cond { dirty.push((cx + dx, cz + dz)); } }
        // pencahayaan memengaruhi tetangga diagonal juga
        for (dx, dz, c1, c2) in [(-1, -1, lx == 0, lz == 0), (1, -1, lx == CS - 1, lz == 0), (-1, 1, lx == 0, lz == CS - 1), (1, 1, lx == CS - 1, lz == CS - 1)] { if c1 && c2 { dirty.push((cx + dx, cz + dz)); } }
        dirty
    }
    pub fn set_meta(&mut self, x: i32, y: i32, z: i32, m: u8) -> Vec<ChunkPos> { let b = self.get(x, y, z); self.set(x, y, z, b, m) }
    pub fn top_solid(&self, x: i32, z: i32, c: &Content) -> i32 { for y in (0..H).rev() { let b = c.b(self.get(x, y, z)); if b.json.solid && b.render != Render::Cross { return y; } } 0 }
    /// Cahaya langit tiap kolom (heightmap opak) — pendekatan cepat untuk spawn/ketampakan langit.
    pub fn sky_exposed(&self, x: i32, y: i32, z: i32, c: &Content) -> bool { for yy in (y + 1)..H { if c.b(self.get(x, yy, z)).opaque { return false; } } true }
    /// Boks tabrakan (koordinat dunia) untuk satu sel.
    pub fn cell_boxes(&self, c: &Content, x: i32, y: i32, z: i32, out: &mut Vec<[f32; 6]>) {
        let id = self.get(x, y, z); if id == AIR { return; } let d = c.b(id);
        let (fx, fy, fz) = (x as f32, y as f32, z as f32);
        match d.render {
            Render::Cube => if d.json.solid { out.push([fx, fy, fz, fx + 1., fy + 1., fz + 1.]); },
            Render::Box => if d.json.solid { let a = block_box(d, self.meta(x, y, z)); out.push([fx + a[0], fy + a[1], fz + a[2], fx + a[3], fy + a[4], fz + a[5]]); },
            Render::Door => { let m = self.meta(x, y, z); if let Some(a) = door_box(m) { out.push([fx + a[0], fy, fz + a[2], fx + a[3], fy + 1., fz + a[5]]); } }
            _ => {}
        }
    }
    pub fn collides(&self, c: &Content, b: &[f32; 6]) -> bool {
        let mut v = Vec::new();
        for y in b[1].floor() as i32..=(b[4] - 1e-4).floor() as i32 { for z in b[2].floor() as i32..=(b[5] - 1e-4).floor() as i32 { for x in b[0].floor() as i32..=(b[3] - 1e-4).floor() as i32 {
            v.clear(); self.cell_boxes(c, x, y, z, &mut v);
            for o in &v { if o[0] < b[3] && o[3] > b[0] && o[1] < b[4] && o[4] > b[1] && o[2] < b[5] && o[5] > b[2] { return true; } }
        } } }
        false
    }
    pub fn any_in(&self, c: &Content, b: &[f32; 6], f: impl Fn(&BlockDef) -> bool) -> bool {
        for y in b[1].floor() as i32..=(b[4] - 1e-4).floor() as i32 { for z in b[2].floor() as i32..=(b[5] - 1e-4).floor() as i32 { for x in b[0].floor() as i32..=(b[3] - 1e-4).floor() as i32 {
            if f(c.b(self.get(x, y, z))) { return true; } } } }
        false
    }
    /// Raycast DDA; berhenti pada blok target (bukan udara/air).
    pub fn raycast(&self, c: &Content, origin: Vec3, dir: Vec3, max: f32) -> Option<Hit> { self.raycast_with(c, origin, dir, max, false) }
    pub fn raycast_with(&self, c: &Content, origin: Vec3, dir: Vec3, max: f32, fluid: bool) -> Option<Hit> {
        let dir = dir.normalize_or_zero(); if dir == Vec3::ZERO { return None; }
        let mut p = origin.floor().as_ivec3(); let step = IVec3::new(dir.x.signum() as i32, dir.y.signum() as i32, dir.z.signum() as i32);
        let inv = Vec3::new(1. / dir.x.abs().max(1e-9), 1. / dir.y.abs().max(1e-9), 1. / dir.z.abs().max(1e-9));
        let fr = |o: f32, s: i32, p: i32| if s > 0 { (p as f32 + 1. - o) } else { o - p as f32 };
        let mut tm = Vec3::new(fr(origin.x, step.x, p.x) * inv.x, fr(origin.y, step.y, p.y) * inv.y, fr(origin.z, step.z, p.z) * inv.z);
        let mut normal = IVec3::ZERO; let mut t = 0.0;
        // sel awal
        loop {
            let id = self.get(p.x, p.y, p.z);
            if id != AIR { let d = c.b(id); if (fluid || d.render != Render::Fluid) && self.ray_hits_cell(c, p, origin, dir) { return Some(Hit { pos: p, normal, dist: t }); } }
            if tm.x < tm.y && tm.x < tm.z { p.x += step.x; t = tm.x; tm.x += inv.x; normal = IVec3::new(-step.x, 0, 0); }
            else if tm.y < tm.z { p.y += step.y; t = tm.y; tm.y += inv.y; normal = IVec3::new(0, -step.y, 0); }
            else { p.z += step.z; t = tm.z; tm.z += inv.z; normal = IVec3::new(0, 0, -step.z); }
            if t > max { return None; }
        }
    }
    fn ray_hits_cell(&self, c: &Content, p: IVec3, o: Vec3, d: Vec3) -> bool {
        let id = self.get(p.x, p.y, p.z); let def = c.b(id);
        let bb = match def.render { Render::Box => block_box(def, self.meta(p.x, p.y, p.z)), Render::Door => { match door_box(self.meta(p.x, p.y, p.z)) { Some(a) => [a[0], 0., a[2], a[3], 1., a[5]], None => return true } } _ => return true };
        let (mn, mx) = (Vec3::new(bb[0], bb[1], bb[2]) + p.as_vec3(), Vec3::new(bb[3], bb[4], bb[5]) + p.as_vec3());
        let (mut t0, mut t1) = (0.0f32, 1e9f32);
        for a in 0..3 { let (oa, da, lo, hi) = (o[a], d[a], mn[a], mx[a]); if da.abs() < 1e-9 { if oa < lo || oa > hi { return false; } } else { let (mut a1, mut a2) = ((lo - oa) / da, (hi - oa) / da); if a1 > a2 { std::mem::swap(&mut a1, &mut a2); } t0 = t0.max(a1); t1 = t1.min(a2); if t0 > t1 { return false; } } }
        true
    }
}

// meta bit: 0-1 facing, 2 open/lit, 3 upper (pintu) / hidrasi, 4-5 stage tanaman
pub const M_OPEN: u8 = 4; pub const M_UPPER: u8 = 8; pub const M_WET: u8 = 8;
pub fn facing(m: u8) -> u8 { m & 3 }
pub fn stage(m: u8) -> u8 { (m >> 4) & 3 }
/// Kotak pintu dalam koordinat sel [x0,_,z0,x1,_,z1]; None bila terbuka meninggalkan celah (kotak tipis dipindah ke sisi).
pub fn door_box(m: u8) -> Option<[f32; 6]> {
    let f = facing(m); let open = m & M_OPEN != 0; let t = 3. / 16.;
    // tertutup: panel tipis di sisi `f`; terbuka: panel berputar ke sisi samping (f+1)
    let side = if open { (f + 1) & 3 } else { f };
    Some(match side { 0 => [0., 0., 0., 1., 1., t], 1 => [1. - t, 0., 0., 1., 1., 1.], 2 => [0., 0., 1. - t, 1., 1., 1.], _ => [0., 0., 0., t, 1., 1.] })
}

/// Kotak blok bertipe Box; hatch terbuka berdiri tegak di sisi `facing`.
pub fn block_box(d: &BlockDef, m: u8) -> [f32; 6] {
    if d.interact == Interact::Hatch && m & M_OPEN != 0 { let a = door_box(m & !M_OPEN).unwrap(); return [a[0], 0., a[2], a[3], 1., a[5]]; }
    d.aabb
}
