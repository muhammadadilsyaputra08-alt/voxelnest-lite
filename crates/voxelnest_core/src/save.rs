//! Simpan/muat: JSON (state) + blob chunk RLE. Offline penuh, satu berkas.
use crate::content::Content;
use crate::game::*;
use crate::inventory::*;
use crate::mob::*;
use crate::noise::Rng;
use crate::player::*;
use crate::world::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Serialize, Deserialize)]
struct SaveJson { version: u32, seed: u32, creative: bool, time: f32, day: u32, player: Player, mobs: Vec<Mob>, villagers: Vec<Villager>, bes: Vec<((i32, i32, i32), BE)>, fear: Vec<f32>, wary: Vec<f32>,
    populated: Vec<ChunkPos>, next_id: u32, rng: Rng, drops: Vec<DropItem> }
const MAGIC: &[u8; 4] = b"VNL1";
pub fn serialize(g: &Game) -> Vec<u8> {
    let js = SaveJson { version: 1, seed: g.world.seed, creative: g.mode == Mode::Creative, time: g.time, day: g.day, player: g.player.clone(), mobs: g.mobs.iter().filter(|m| m.st != crate::mob::St::Dead).cloned().collect(), villagers: g.villagers.clone(),
        bes: g.bes.iter().map(|(k, v)| (*k, v.clone())).collect(), fear: g.fear.clone(), wary: g.wary.clone(), populated: g.populated.iter().copied().collect(), next_id: g.next_id, rng: g.rng.clone(), drops: g.drops.clone() };
    let json = serde_json::to_vec(&js).unwrap(); let mut chunks: HashMap<ChunkPos, Vec<u8>> = g.saved_chunks.clone();
    for (p, c) in &g.world.chunks { if c.modified { chunks.insert(*p, c.encode()); } }
    let mut out = Vec::with_capacity(json.len() + 1024); out.extend_from_slice(MAGIC); out.extend_from_slice(&(json.len() as u32).to_le_bytes()); out.extend_from_slice(&json);
    out.extend_from_slice(&(chunks.len() as u32).to_le_bytes());
    for (p, d) in chunks { out.extend_from_slice(&p.0.to_le_bytes()); out.extend_from_slice(&p.1.to_le_bytes()); out.extend_from_slice(&(d.len() as u32).to_le_bytes()); out.extend_from_slice(&d); }
    out
}
pub fn deserialize(c: Arc<Content>, data: &[u8]) -> Result<Game, String> {
    if data.len() < 12 || &data[0..4] != MAGIC { return Err("berkas simpanan tidak valid".into()); }
    let jl = u32::from_le_bytes(data[4..8].try_into().unwrap()) as usize; if data.len() < 12 + jl { return Err("berkas terpotong".into()); }
    let js: SaveJson = serde_json::from_slice(&data[8..8 + jl]).map_err(|e| e.to_string())?;
    let mut g = Game::new(c.clone(), js.seed, if js.creative { Mode::Creative } else { Mode::Survival });
    g.time = js.time; g.day = js.day; g.player = js.player; g.mobs = js.mobs; g.villagers = js.villagers; g.bes = js.bes.into_iter().collect();
    if js.fear.len() == c.mobs.len() { g.fear = js.fear; g.wary = js.wary; } g.populated = js.populated.into_iter().collect(); g.next_id = js.next_id; g.rng = js.rng; g.drops = js.drops;
    let mut p = 8 + jl; let n = u32::from_le_bytes(data[p..p + 4].try_into().unwrap()) as usize; p += 4;
    for _ in 0..n { if p + 12 > data.len() { return Err("chunk terpotong".into()); } let cx = i32::from_le_bytes(data[p..p + 4].try_into().unwrap()); let cz = i32::from_le_bytes(data[p + 4..p + 8].try_into().unwrap()); let l = u32::from_le_bytes(data[p + 8..p + 12].try_into().unwrap()) as usize; p += 12;
        if p + l > data.len() { return Err("chunk terpotong".into()); } g.saved_chunks.insert((cx, cz), data[p..p + l].to_vec()); p += l; }
    let _ = Inventory::default(); Ok(g)
}
