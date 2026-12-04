//! Pembangkit dunia prosedural berbasis seed: biome, medan, gua, bijih, pohon, flora, danau, gubuk villager.
use crate::content::*;
use crate::noise::*;
use crate::world::*;

#[derive(Clone, Copy, Debug)]
pub struct Terrain { pub height: i32, pub biome: usize, pub temp: f32, pub moist: f32 }

pub struct Gen<'a> {
    pub seed: u32, pub c: &'a Content, ids: Ids, biome_idx: [usize; 4],
}
struct Ids { stone: BlockId, deep: BlockId, dirt: BlockId, sand: BlockId, gravel: BlockId, clay: BlockId, bedrock: BlockId, water: BlockId, snow: BlockId, coarse: BlockId,
    oak_log: BlockId, oak_leaves: BlockId, pine_log: BlockId, pine_leaves: BlockId, amber_log: BlockId, amber_leaves: BlockId, hollow: BlockId, glow: BlockId, soft: BlockId, living: BlockId,
    coal: BlockId, copper: BlockId, iron: BlockId, gold: BlockId, lum: BlockId, ruby: BlockId, quartz: BlockId, volc: BlockId, thermal: BlockId, echo: BlockId, memory: BlockId, pulse: BlockId,
    planks: BlockId, glass: BlockId, door: BlockId, bed: BlockId, torch: BlockId, crate_: BlockId, bricks: BlockId, red_sand: BlockId, sandstone: BlockId }

impl<'a> Gen<'a> {
    pub fn new(seed: u32, c: &'a Content) -> Self {
        let b = |n: &str| c.block(n);
        let ids = Ids { stone: b("stone"), deep: b("deep_stone"), dirt: b("dirt"), sand: b("sand"), gravel: b("gravel"), clay: b("clay"), bedrock: b("bedrock"), water: b("water"), snow: b("snow"), coarse: b("coarse_dirt"),
            oak_log: b("oak_log"), oak_leaves: b("oak_leaves"), pine_log: b("pine_log"), pine_leaves: b("pine_leaves"), amber_log: b("amber_log"), amber_leaves: b("amber_leaves"), hollow: b("hollow_log"), glow: b("glow_moss"), soft: b("soft_moss"), living: b("living_root"),
            coal: b("coal_ore"), copper: b("copper_vein"), iron: b("iron_ore"), gold: b("gold_ore"), lum: b("luminite_ore"), ruby: b("ruby_deposit"), quartz: b("quartz_deposit"), volc: b("volcanic_core"), thermal: b("thermal_rock"), echo: b("echo_stone"), memory: b("memory_crystal"), pulse: b("pulse_crystal"),
            planks: b("oak_planks"), glass: b("clear_glass"), door: b("oak_door"), bed: b("bed"), torch: b("torch"), crate_: b("storage_crate"), bricks: b("stone_bricks"), red_sand: b("red_sand"), sandstone: b("sandstone") };
        Gen { seed, c, ids, biome_idx: [c.biome("plains"), c.biome("forest"), c.biome("desert"), c.biome("mountain")] }
    }
    pub fn terrain(&self, x: i32, z: i32) -> Terrain {
        let (fx, fz) = (x as f32, z as f32); let s = self.seed;
        let temp = fbm2(s ^ 0xA1, fx / 230., fz / 230., 2); let moist = fbm2(s ^ 0xB2, fx / 190., fz / 190., 2); let m = fbm2(s ^ 0xC3, fx / 280., fz / 280., 3);
        let hills = fbm2(s ^ 0xD4, fx / 70., fz / 70., 3); let detail = fbm2(s ^ 0xE5, fx / 18., fz / 18., 2);
        let mw = ((m - 0.56) / 0.16).clamp(0., 1.); let mw = mw * mw * (3. - 2. * mw);
        let ridge = 1.0 - (fbm2(s ^ 0xF6, fx / 90., fz / 90., 3) * 2. - 1.).abs();
        let h = 32.5 + (hills - 0.5) * 14.0 + (detail - 0.5) * 3.0 + mw * (14.0 + ridge * 34.0);
        let biome = if mw > 0.35 { self.biome_idx[3] } else if temp > 0.6 && moist < 0.5 { self.biome_idx[2] } else if moist > 0.52 { self.biome_idx[1] } else { self.biome_idx[0] };
        Terrain { height: (h as i32).clamp(4, H - 12), biome, temp, moist }
    }
    fn tree_at(&self, x: i32, z: i32) -> Option<(u8, i32)> {
        let t = self.terrain(x, z); let b = &self.c.biomes[t.biome]; let kind = b.tree.as_deref()?;
        if t.height <= SEA + 1 { return None; }
        let h = hash2(self.seed ^ 0x77, x, z); if rnd01(h) > b.tree_density { return None; }
        let tall = 4 + (h >> 24) as i32 % 3;
        let k = match kind { "pine" => 2, _ => if t.biome == self.biome_idx[1] && (h >> 5) % 100 < 8 { 1 } else { 0 } };
        Some((k, if k == 2 { 6 + (h >> 24) as i32 % 4 } else { tall }))
    }
    fn blob(&self, off: u32, x: i32, y: i32, z: i32, scale: f32, thr: f32) -> bool { value3(self.seed.wrapping_add(off), x as f32 * scale, y as f32 * scale, z as f32 * scale) > thr }

    pub fn chunk(&self, cx: i32, cz: i32) -> Chunk {
        let mut ch = Chunk::new((cx, cz)); let id = &self.ids; let c = self.c; let (ox, oz) = (cx * CS, cz * CS);
        let mut hts = [[0i32; 16]; 16]; let mut bio = [[0usize; 16]; 16];
        for lz in 0..CS { for lx in 0..CS {
            let (x, z) = (ox + lx, oz + lz); let t = self.terrain(x, z); let bm = &c.biomes[t.biome]; hts[lz as usize][lx as usize] = t.height; bio[lz as usize][lx as usize] = t.biome;
            let surf = c.block(&bm.surface); let sub = c.block(&bm.sub); let h = t.height;
            let beach = h <= SEA + 1 && t.biome != self.biome_idx[3];
            for y in 0..=h {
                let mut b = if y == 0 { id.bedrock } else if y < 18 { id.deep } else { id.stone };
                if y == 1 && hash3(self.seed, x, y, z) % 3 == 0 { b = id.bedrock; }
                if y > h - 4 && y <= h { b = if y == h { if beach { id.sand } else { surf } } else if y > h - 4 && b != id.bedrock { if beach { id.sand } else { sub } } else { b }; }
                if t.biome == self.biome_idx[3] && y > h - 3 && y <= h { b = if h > 62 && y == h { id.snow } else { id.stone }; }
                if t.biome == self.biome_idx[2] && y < h - 3 && y > h - 9 && b == id.stone { b = id.sandstone; }
                // gua
                if y > 3 && y < h - 2 {
                    let a = value3(self.seed ^ 0x51, x as f32 * 0.055, y as f32 * 0.09, z as f32 * 0.055); let bb = value3(self.seed ^ 0x52, x as f32 * 0.055, y as f32 * 0.09 + 31., z as f32 * 0.055);
                    let big = y < 40 && value3(self.seed ^ 0x53, x as f32 * 0.03, y as f32 * 0.05, z as f32 * 0.03) > 0.80;
                    if ((a - 0.5).abs() < 0.038 && (bb - 0.5).abs() < 0.045) || big { b = AIR; }
                }
                if b != AIR && b != id.bedrock && b != surf && b != sub && (b == id.stone || b == id.deep) {
                    // bijih (blob 3D)
                    let o = if y < 62 && self.blob(1, x, y, z, 0.34, 0.80) { id.coal } else if y < 46 && self.blob(2, x, y, z, 0.36, 0.835) { id.iron } else if y > 8 && y < 48 && self.blob(3, x, y, z, 0.36, 0.835) { id.copper }
                        else if y < 22 && self.blob(4, x, y, z, 0.4, 0.87) { id.gold } else if y < 26 && self.blob(5, x, y, z, 0.42, 0.88) { id.lum } else if y < 16 && self.blob(6, x, y, z, 0.45, 0.905) { id.ruby }
                        else if y > 8 && y < 44 && self.blob(7, x, y, z, 0.4, 0.865) && (t.biome == self.biome_idx[2] || t.biome == self.biome_idx[3] || y < 24) { id.quartz }
                        else if y < 13 && self.blob(8, x, y, z, 0.3, 0.8) { id.volc } else if y < 14 && self.blob(9, x, y, z, 0.35, 0.86) { id.thermal }
                        else if y < 34 && self.blob(10, x, y, z, 0.5, 0.945) { [id.echo, id.memory, id.pulse][(hash3(self.seed, x, y, z) % 3) as usize] }
                        else if y < h - 3 && self.blob(11, x, y, z, 0.2, 0.84) { id.gravel } else { b };
                    b = o;
                }
                ch.set(lx, y, lz, b);
            }
            // gurun: bercak pasir merah dan lempung (PRD §4.3)
            if t.biome == self.biome_idx[2] && h > SEA { let rn = value2(self.seed ^ 0x71, x as f32 * 0.045, z as f32 * 0.045);
                if rn > 0.62 { for y in (h - 3).max(1)..=h { if ch.get(lx, y, lz) == id.sand { ch.set(lx, y, lz, id.red_sand); } } } else if rn < 0.18 && h > 3 { ch.set(lx, h - 1, lz, id.clay); } }
            // air
            if h < SEA { for y in (h + 1)..=SEA { ch.set(lx, y, lz, id.water); }
                if h > 1 { let bot = ch.get(lx, h, lz); if bot != AIR && (bot == sub || bot == surf || bot == id.sand) { let n = value2(self.seed ^ 0x61, x as f32 * 0.12, z as f32 * 0.12); ch.set(lx, h, lz, if n > 0.62 { id.clay } else if n < 0.26 { id.gravel } else { id.sand }); } } }
            // vegetasi rendah, lumut gua
            let top = ch.get(lx, h, lz);
            if h >= SEA && ch.get(lx, h + 1, lz) == AIR {
                let r = rnd01(hash2(self.seed ^ 0x91, x, z));
                if r < bm.flora_density && !bm.flora.is_empty() {
                    let fl = &bm.flora[(hash2(self.seed ^ 0x92, x, z) >> 4) as usize % bm.flora.len()];
                    let ok = match fl.as_str() { "dry_bush" => top == id.sand || top == id.red_sand || top == id.stone, "roots" | "red_mushroom" | "blue_mushroom" | "berry_crop" => top == surf && surf == c.block("grass_block"), _ => top == c.block("grass_block") };
                    if ok { ch.set(lx, h + 1, lz, c.block(fl)); if fl == "berry_crop" { ch.meta[idx(lx, h + 1, lz)] = 3 << 4; } }
                } else if top == c.block("grass_block") && t.biome == self.biome_idx[1] && rnd01(hash2(self.seed ^ 0x93, x, z)) < 0.012 { ch.set(lx, h, lz, id.soft); }
                else if top == c.block("grass_block") && t.biome == self.biome_idx[1] && rnd01(hash2(self.seed ^ 0x94, x, z)) < 0.002 { ch.set(lx, h, lz, id.living); }
                else if top == c.block("grass_block") && t.biome == self.biome_idx[1] && rnd01(hash2(self.seed ^ 0x95, x, z)) < 0.0015 { ch.set(lx, h + 1, lz, id.hollow); }
            }
        } }
        // lumut bercahaya & jamur biru di gua (lantai/langit-langit)
        for lz in 0..CS { for lx in 0..CS { let h = hts[lz as usize][lx as usize];
            for y in 4..(h - 3).max(5) { if ch.get(lx, y, lz) == AIR {
                let r = hash3(self.seed ^ 0x99, ox + lx, y, oz + lz) % 1000;
                if ch.get(lx, y - 1, lz) == id.stone && r < 9 { ch.set(lx, y - 1, lz, id.glow); }
                else if ch.get(lx, y + 1, lz) == id.stone && r > 990 { ch.set(lx, y + 1, lz, id.glow); }
                else if ch.get(lx, y - 1, lz) != AIR && ch.get(lx, y - 1, lz) != id.water && r > 960 && r < 966 { ch.set(lx, y, lz, c.block("blue_mushroom")); }
            } } } }
        // pohon: kolom sekitar chunk (radius 3) agar kanopi lintas-chunk konsisten
        for z in (oz - 3)..(oz + CS + 3) { for x in (ox - 3)..(ox + CS + 3) {
            if let Some((kind, th)) = self.tree_at(x, z) { let base = self.terrain(x, z).height;
                let (log, leaf) = match kind { 1 => (id.amber_log, id.amber_leaves), 2 => (id.pine_log, id.pine_leaves), _ => (id.oak_log, id.oak_leaves) };
                let mut put = |ch: &mut Chunk, wx: i32, wy: i32, wz: i32, b: BlockId, force: bool| { let (lx, lz) = (wx - ox, wz - oz); if (0..CS).contains(&lx) && (0..CS).contains(&lz) && (0..H).contains(&wy) { let cur = ch.get(lx, wy, lz); if cur == AIR || (force && (cur == id.oak_leaves || cur == id.pine_leaves || cur == id.amber_leaves || c.b(cur).render == Render::Cross)) { ch.set(lx, wy, lz, b); } } };
                if kind == 2 { for dy in 0..th { put(&mut ch, x, base + 1 + dy, z, log, true); }
                    for dy in 2..=th + 1 { let r = (((th + 2 - dy) as f32) / (th as f32 / 2.6)).floor().clamp(0., 3.) as i32 - if dy % 2 == 0 { 0 } else { 1 }; let r = r.max(if dy >= th { 0 } else { 1 });
                        for dz in -r..=r { for dx in -r..=r { if (dx != 0 || dz != 0 || dy > th - 1) && dx.abs() + dz.abs() <= r + 1 { put(&mut ch, x + dx, base + dy, z + dz, leaf, false); } } } }
                } else {
                    for dy in 0..th { put(&mut ch, x, base + 1 + dy, z, log, true); }
                    for dy in (th - 2)..=(th + 1) { let r: i32 = if dy >= th { 1 } else { 2 };
                        for dz in -r..=r { for dx in -r..=r { let corner = dx.abs() == r && dz.abs() == r; if (dx != 0 || dz != 0 || dy > th - 1) && !(corner && (dy >= th || hash3(self.seed, x + dx, dy, z + dz) % 2 == 0)) { put(&mut ch, x + dx, base + dy + 1, z + dz, leaf, false); } } } }
                }
            } } }
        // gubuk villager di plains (satu per chunk terpilih)
        if self.hut_chunk(cx, cz) { self.build_hut(&mut ch, &hts, &bio); }
        ch
    }
    pub fn hut_chunk(&self, cx: i32, cz: i32) -> bool {
        if cx.abs() < 1 && cz.abs() < 1 { return false; }
        if hash2(self.seed ^ 0x4B, cx, cz) % 11 != 0 { return false; }
        let (x, z) = (cx * CS + 8, cz * CS + 8); let t = self.terrain(x, z); t.biome == self.biome_idx[0] && t.height > SEA + 1
    }
    pub fn hut_center(&self, cx: i32, cz: i32) -> (i32, i32, i32) { let (x, z) = (cx * CS + 8, cz * CS + 8); (x, self.terrain(x, z).height + 1, z) }
    fn build_hut(&self, ch: &mut Chunk, _hts: &[[i32; 16]; 16], _bio: &[[usize; 16]; 16]) {
        let id = &self.ids; let (cx, cz) = ch.pos; let (_, gy, _) = self.hut_center(cx, cz); let (x0, z0) = (5, 5);
        for z in 0..7 { for x in 0..7 { let (lx, lz) = (x0 + x - 1, z0 + z - 1); if lx > 15 || lz > 15 { continue; }
            for y in (gy - 3)..gy { if ch.get(lx, y, lz) == AIR || ch.get(lx, y, lz) == id.water { ch.set(lx, y, lz, id.dirt); } }
            for y in gy..(gy + 6) { ch.set(lx, y, lz, AIR); } ch.set(lx, gy - 1, lz, id.bricks); } }
        for z in 0..5 { for x in 0..5 { let (lx, lz) = (x0 + x, z0 + z); let edge = x == 0 || z == 0 || x == 4 || z == 4;
            ch.set(lx, gy - 1, lz, id.planks);
            for y in 0..3 { if edge { let win = y == 1 && ((x == 2 && (z == 0 || z == 4)) || (z == 2 && x == 4)); ch.set(lx, gy + y, lz, if win { id.glass } else if (x == 0 || x == 4) && (z == 0 || z == 4) { id.oak_log } else { id.planks }); } }
            ch.set(lx, gy + 3, lz, id.planks); } }
        for dz in 0..5 { for dx in 0..5 { ch.set(x0 + dx, gy + 3, z0 + dz, id.planks); } }
        // pintu di sisi selatan (z=0), menghadap -z (facing 0)
        ch.set(x0 + 2, gy, z0, id.door); ch.meta[idx(x0 + 2, gy, z0)] = 0; ch.set(x0 + 2, gy + 1, z0, id.door); ch.meta[idx(x0 + 2, gy + 1, z0)] = M_UPPER;
        ch.set(x0 + 1, gy, z0 + 3, id.bed); ch.set(x0 + 3, gy, z0 + 3, id.crate_); ch.set(x0 + 3, gy + 1, z0 + 1, id.torch); ch.set(x0 + 1, gy + 1, z0 + 1, id.torch);
    }
}
