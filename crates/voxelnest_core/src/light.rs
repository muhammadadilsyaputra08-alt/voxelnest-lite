//! Pencahayaan: cahaya langit + cahaya blok (BFS) pada wilayah 3x3 chunk di sekitar chunk target.
use crate::content::*;
use crate::world::*;
use std::collections::VecDeque;

pub const W: i32 = CS * 3;
pub struct LightVol { pub ox: i32, pub oz: i32, pub sky: Vec<u8>, pub blk: Vec<u8> }
#[inline] fn ix(x: i32, y: i32, z: i32) -> usize { ((y * W + z) * W + x) as usize }
impl LightVol {
    /// koordinat dunia -> (langit, blok); di luar wilayah: langit penuh.
    pub fn get(&self, x: i32, y: i32, z: i32) -> (u8, u8) {
        if y >= H { return (15, 0); } if y < 0 { return (0, 0); }
        let (lx, lz) = (x - self.ox, z - self.oz); if lx < 0 || lz < 0 || lx >= W || lz >= W { return (15, 0); }
        let i = ix(lx, y, lz); (self.sky[i], self.blk[i])
    }
}
pub fn attenuation(c: &Content, id: BlockId) -> u8 {
    if id == AIR { return 0; } let d = c.b(id);
    if d.opaque { 15 } else if d.json.id == "water" { 2 } else if d.json.id.ends_with("leaves") { 1 } else { 0 }
}
pub fn compute(world: &World, c: &Content, cx: i32, cz: i32) -> LightVol {
    let (ox, oz) = ((cx - 1) * CS, (cz - 1) * CS); let n = (W * W * H) as usize;
    let mut att = vec![0u8; n]; let mut sky = vec![0u8; n]; let mut blk = vec![0u8; n];
    let mut att_of = vec![0u8; c.blocks.len()]; for (i, a) in att_of.iter_mut().enumerate() { *a = attenuation(c, i as BlockId); }
    for chz in 0..3 { for chx in 0..3 {
        if let Some(ch) = world.chunks.get(&(cx - 1 + chx, cz - 1 + chz)) {
            for y in 0..H { for lz in 0..CS { for lx in 0..CS { att[ix(chx * CS + lx, y, chz * CS + lz)] = att_of[ch.blocks[idx(lx, y, lz)] as usize]; } } }
        }
    } }
    let mut q: VecDeque<(i32, i32, i32)> = VecDeque::new();
    for z in 0..W { for x in 0..W {
        let mut s: i32 = 15;
        for y in (0..H).rev() { let a = att[ix(x, y, z)] as i32; if a >= 15 { s = 0; } else if a > 0 { s = (s - a).max(0); } sky[ix(x, y, z)] = s as u8; }
    } }
    // seed BFS: sel langit yang bertetangga dengan sel lebih gelap
    for y in 0..H { for z in 0..W { for x in 0..W {
        let s = sky[ix(x, y, z)]; if s <= 1 { continue; }
        for (dx, dy, dz) in DIRS { let (nx, ny, nz) = (x + dx, y + dy, z + dz); if nx < 0 || nz < 0 || nx >= W || nz >= W || ny < 0 || ny >= H { continue; }
            if att[ix(nx, ny, nz)] < 15 && sky[ix(nx, ny, nz)] + 1 < s { q.push_back((x, y, z)); break; } }
    } } }
    spread(&mut sky, &att, &mut q);
    // cahaya blok
    for chz in 0..3 { for chx in 0..3 { if let Some(ch) = world.chunks.get(&(cx - 1 + chx, cz - 1 + chz)) {
        for y in 0..H { for lz in 0..CS { for lx in 0..CS { let id = ch.blocks[idx(lx, y, lz)]; if id == AIR { continue; } let d = c.b(id);
            let mut l = d.json.light; if l == 0 { continue; }
            let i = ix(chx * CS + lx, y, chz * CS + lz);
            if d.json.id == "glow_moss" && sky[i] >= 14 { l = 0; }   // lumut hanya menyala pada kondisi teduh/gelap (PRD §5.6)
            if l > 0 { blk[i] = l; q.push_back((chx * CS + lx, y, chz * CS + lz)); }
        } } }
    } } }
    spread(&mut blk, &att, &mut q);
    LightVol { ox, oz, sky, blk }
}
const DIRS: [(i32, i32, i32); 6] = [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)];
fn spread(l: &mut [u8], att: &[u8], q: &mut VecDeque<(i32, i32, i32)>) {
    while let Some((x, y, z)) = q.pop_front() {
        let v = l[ix(x, y, z)] as i32; if v <= 1 { continue; }
        for (dx, dy, dz) in DIRS { let (nx, ny, nz) = (x + dx, y + dy, z + dz); if nx < 0 || nz < 0 || nx >= W || nz >= W || ny < 0 || ny >= H { continue; }
            let i = ix(nx, ny, nz); let a = att[i] as i32; if a >= 15 { continue; }
            let nv = v - 1 - a; if nv > l[i] as i32 { l[i] = nv as u8; q.push_back((nx, ny, nz)); } }
    }
}
