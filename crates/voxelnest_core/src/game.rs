//! Logika game inti: pemain, interaksi blok, crafting, entitas drop, blok khusus, waktu. Tanpa dependensi engine.
use crate::content::*;
use crate::inventory::*;
use crate::mob::*;
use crate::noise::*;
use crate::player::*;
use crate::world::*;
use crate::worldgen::Gen;
use glam::{IVec3, Vec2, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum BE { Furnace(Furnace), Crate(Vec<Option<ItemStack>>), Compost { level: u32, ready: u32 }, Rain { charges: u32, timer: f32 }, Memory { saved: Option<[i32; 3]> }, Echo { last: Option<String> } }
#[derive(Clone, Debug, PartialEq)]
pub enum Ui { Inventory, Workbench, Furnace(IVec3), Crate(IVec3) }
#[derive(Clone, Debug)]
pub enum Ev { Sound(String, Vec3, f32), Particles(IVec3, BlockId), Dirty(ChunkPos), Msg(String), Open(Ui), PlayerHurt, PlayerDied, MobHurt(u32), MobDied(u32), Pulse(IVec3), Flash(IVec3), Shoot(Vec3), Swing, Slept, Respawned, Howl(Vec3) }
#[derive(Clone, Copy, Debug, Default)]
pub struct Input { pub mv: Vec2, pub look: Vec2, pub jump: bool, pub sneak: bool, pub sprint: bool, pub mine: bool, pub use_press: bool, pub use_held: bool, pub select: Option<usize>, pub fly_toggle: bool }
#[derive(Clone, Copy, Debug)] pub struct Noise { pub pos: Vec3, pub loud: f32, pub t: f32 }

pub struct Game {
    pub c: Arc<Content>, pub world: World, pub player: Player, pub mode: Mode, pub mobs: Vec<Mob>, pub villagers: Vec<Villager>, pub drops: Vec<DropItem>, pub arrows: Vec<Arrow>,
    pub time: f32, pub day: u32, pub bes: HashMap<(i32, i32, i32), BE>, pub events: Vec<Ev>, pub rng: Rng, pub fear: Vec<f32>, pub wary: Vec<f32>, pub pack_alert: f32, pub noises: Vec<Noise>,
    pub populated: HashSet<ChunkPos>, pub next_id: u32, pub spawn_t: f32, pub tick_t: f32, pub scan_t: f32, pub pulse_t: f32, pub elapsed: f32, pub lure_t: f32, pub lure_pos: Vec3, pub wind: f32,
    pub blocked: bool, pub save_t: f32, pub stats_break: u32, pub saved_chunks: HashMap<ChunkPos, Vec<u8>>,
}
const HOTBAR: usize = 9;
impl Game {
    pub fn new(c: Arc<Content>, seed: u32, mode: Mode) -> Game {
        let n = c.mobs.len(); let t0 = c.config.start_time; let mut rng = Rng::new(seed as u64);
        let mut g = Game { world: World::new(seed), player: Player::new(&c, Vec3::new(0.5, 80.0, 0.5)), mode, mobs: vec![], villagers: vec![], drops: vec![], arrows: vec![], time: t0, day: 0, bes: HashMap::new(), events: vec![],
            rng: Rng::new(rng.next_u32() as u64), fear: vec![0.0; n], wary: vec![0.0; n], pack_alert: 0.0, noises: vec![], populated: HashSet::new(), next_id: 1, spawn_t: 0.0, tick_t: 0.0, scan_t: 0.0, pulse_t: 0.0,
            elapsed: 0.0, lure_t: 0.0, lure_pos: Vec3::ZERO, wind: 0.0, blocked: false, save_t: 0.0, stats_break: 0, saved_chunks: HashMap::new(), c };
        g.give_start_kit(); g
    }
    fn give_start_kit(&mut self) {
        if self.mode == Mode::Creative { return; }
        // Survival dimulai dengan tangan kosong (PRD §2.1: kumpulkan kayu & batu).
    }
    pub fn seed(&self) -> u32 { self.world.seed }
    pub fn sun_height(&self) -> f32 { (self.time * std::f32::consts::TAU).sin() }
    pub fn daylight(&self) -> f32 { let s = ((self.sun_height() + 0.18) / 0.45).clamp(0.0, 1.0); s * s * (3.0 - 2.0 * s) }
    pub fn is_night(&self) -> bool { self.sun_height() < -0.05 }
    pub fn clock_string(&self) -> String { let h = ((self.time * 24.0 + 6.0) % 24.0) as u32; let m = ((self.time * 24.0 * 60.0) % 60.0) as u32; format!("{:02}:{:02}", h, m) }
    pub fn emit(&mut self, e: Ev) { self.events.push(e); }
    pub fn sound(&mut self, n: &str, p: Vec3) { self.events.push(Ev::Sound(n.to_string(), p, 1.0)); }
    pub fn noise(&mut self, pos: Vec3, loud: f32) { self.noises.push(Noise { pos, loud, t: 0.0 }); if self.noises.len() > 32 { self.noises.remove(0); } }
    pub fn drain_events(&mut self) -> Vec<Ev> { std::mem::take(&mut self.events) }

    // ---------------------------------------------------------------- dunia
    pub fn set_block(&mut self, p: IVec3, id: BlockId, meta: u8) {
        for d in self.world.set(p.x, p.y, p.z, id, meta) { self.events.push(Ev::Dirty(d)); }
    }
    pub fn add_chunk(&mut self, ch: Chunk) { let pos = ch.pos; self.world.chunks.insert(pos, ch); for dx in -1..=1 { for dz in -1..=1 { self.events.push(Ev::Dirty((pos.0 + dx, pos.1 + dz))); } } self.populate(pos); }
    /// Buang chunk jauh; chunk yang dimodifikasi dikompres ke `saved_chunks` agar tidak hilang.
    pub fn unload_far(&mut self, center: ChunkPos, keep: i32) -> usize {
        let far: Vec<ChunkPos> = self.world.chunks.keys().filter(|p| (p.0 - center.0).abs() > keep || (p.1 - center.1).abs() > keep).copied().collect(); let n = far.len();
        for p in far { if let Some(c) = self.world.chunks.remove(&p) { if c.modified { self.saved_chunks.insert(p, c.encode()); } } } n
    }
    pub fn take_saved_chunk(&mut self, pos: ChunkPos) -> Option<Chunk> { let d = self.saved_chunks.get(&pos)?; let mut c = Chunk::decode(pos, d)?; c.modified = true; Some(c) }
    /// Tinggi tanah sejati (mengabaikan daun, batang pohon, tanaman, air).
    pub fn ground_y(&self, x: i32, z: i32) -> Option<i32> {
        for y in (1..H - 4).rev() { let d = self.c.b(self.world.get(x, y, z)); let n = d.json.id.as_str();
            if d.json.solid && d.render != Render::Cross && !n.ends_with("leaves") && !n.ends_with("_log") && n != "air" { if d.render == Render::Fluid { return None; }
                let clear = (1..=3).all(|k| { let a = self.c.b(self.world.get(x, y + k, z)); !a.json.solid || a.render == Render::Cross }); return if clear { Some(y) } else { None }; } }
        None
    }
    pub fn find_spawn(&mut self) {
        let gen = Gen::new(self.world.seed, &self.c); let plains = self.c.biome("plains");
        for pass in 0..2 { for r in 0..40i32 { for i in -r..=r { for (x, z) in [(i * 4, -r * 4), (i * 4, r * 4), (-r * 4, i * 4), (r * 4, i * 4)] {
            if !self.world.loaded(x, z) { continue; } let t = gen.terrain(x, z); if t.height <= SEA + 1 || t.height > 62 || (pass == 0 && t.biome != plains) { continue; }
            if let Some(y) = self.ground_y(x, z) { self.player.pos = Vec3::new(x as f32 + 0.5, y as f32 + 1.01, z as f32 + 0.5); self.player.spawn = self.player.pos; self.player.fall_start = self.player.pos.y; return; } } } } }
        self.player.pos = Vec3::new(0.5, 70.0, 0.5); self.player.spawn = self.player.pos;
    }
    pub fn be(&mut self, p: IVec3) -> &mut BE {
        let c = self.c.clone(); let id = self.world.get(p.x, p.y, p.z); let k = (p.x, p.y, p.z);
        self.bes.entry(k).or_insert_with(|| match c.b(id).interact { Interact::Furnace => BE::Furnace(Furnace::default()), Interact::Crate => BE::Crate(vec![None; 27]), Interact::CompostBin => BE::Compost { level: 0, ready: 0 },
            Interact::RainCollector => BE::Rain { charges: 0, timer: 0.0 }, Interact::MemoryCrystal => BE::Memory { saved: None }, _ => BE::Echo { last: None } })
    }
    pub fn light_level(&self, p: Vec3) -> f32 {
        let (x, y, z) = (p.x.floor() as i32, (p.y + 0.5).floor() as i32, p.z.floor() as i32); let mut best = 0.0f32;
        for dy in -5..=5 { for dz in -5..=5 { for dx in -5..=5 { let id = self.world.get(x + dx, y + dy, z + dz); if id == AIR { continue; } let l = self.c.b(id).json.light as f32; if l > 0.0 { let d = (dx.abs() + dy.abs() + dz.abs()) as f32; best = best.max(l - d); } } } }
        if self.world.sky_exposed(x, y, z, &self.c) { best = best.max(15.0 * self.daylight()); }
        best
    }
    pub fn biome_name(&self, x: i32, z: i32) -> String { let g = Gen::new(self.world.seed, &self.c); self.c.biomes[g.terrain(x, z).biome].name.clone() }

    // ---------------------------------------------------------------- update
    pub fn update(&mut self, dt: f32, inp: &Input) {
        let dt = dt.min(0.1); self.elapsed += dt; let c = self.c.clone();
        self.time += dt / c.config.day_length_s; if self.time >= 1.0 { self.time -= 1.0; self.day += 1; }
        for n in self.noises.iter_mut() { n.t += dt; } self.noises.retain(|n| n.t < 6.0);
        self.pack_alert = (self.pack_alert - dt).max(0.0); self.lure_t = (self.lure_t - dt).max(0.0);
        self.wind = ((self.elapsed * 0.13).sin() * (self.elapsed * 0.071 + 1.3).sin()).max(0.0);
        for i in 0..self.fear.len() { self.fear[i] = (self.fear[i] - dt * 0.004).max(0.0); self.wary[i] = (self.wary[i] - dt * 0.002).max(0.0); }
        if self.player.dead { return; }
        if !self.world.loaded(self.player.pos.x.floor() as i32, self.player.pos.z.floor() as i32) { self.player.vel = Vec3::ZERO; return; }
        self.update_player(dt, inp);
        self.update_block_entities(dt);
        self.random_ticks(dt);
        self.special_blocks(dt);
        self.update_entities(dt);
        self.update_mobs(dt);
        self.update_villagers(dt);
        self.spawn_tick(dt);
    }

    fn update_player(&mut self, dt: f32, inp: &Input) {
        let c = self.c.clone(); let cfg = &c.config; let creative = self.mode == Mode::Creative;
        {
            let p = &mut self.player;
            p.hurt_t = (p.hurt_t - dt).max(0.0); p.invuln = (p.invuln - dt).max(0.0); p.attack_cd = (p.attack_cd - dt).max(0.0); p.bow_cd = (p.bow_cd - dt).max(0.0); p.swing = (p.swing - dt).max(0.0); p.anim_lock = (p.anim_lock - dt).max(0.0);
            p.yaw -= inp.look.x; p.pitch = (p.pitch - inp.look.y).clamp(-1.55, 1.55);
            if let Some(s) = inp.select { p.inv.selected = s.min(HOTBAR - 1); }
            if inp.fly_toggle && creative { p.flying = !p.flying; p.vel.y = 0.0; }
            if !creative { p.flying = false; }
            p.sneaking = inp.sneak && !p.flying;
            p.sprinting = inp.sprint && inp.mv.y > 0.1 && !p.sneaking && (creative || p.hunger > 6.0) && p.eating.is_none();
            p.blocking = inp.use_held && p.inv.held().map_or(false, |s| c.it(s.item).json.kind == "shield");
        }
        let p = &self.player; let feet = p.pos; let body = Vec3::new(feet.x, feet.y + 0.4, feet.z); let head = p.eye();
        let in_water = in_fluid(&self.world, &c, body); let head_w = in_fluid(&self.world, &c, head);
        let ladder = [0.1, 0.9].iter().any(|dy| c.b(self.world.get(feet.x.floor() as i32, (feet.y + dy).floor() as i32, feet.z.floor() as i32)).render == Render::Ladder);
        let p = &mut self.player; p.in_water = in_water; p.head_in_water = head_w; p.on_ladder = ladder;
        // gerak
        let (sy, cy) = p.yaw.sin_cos(); let fwd = Vec3::new(-sy, 0.0, -cy); let right = Vec3::new(cy, 0.0, -sy);
        let mv = inp.mv.clamp_length_max(1.0); let wish = fwd * mv.y + right * mv.x;
        let speed = if p.flying { cfg.fly_speed * if inp.sprint { 1.6 } else { 1.0 } } else if in_water { cfg.swim_speed } else if p.sneaking { cfg.sneak_speed } else if p.sprinting { cfg.sprint_speed } else { cfg.walk_speed };
        let speed = if p.eating.is_some() { speed * 0.5 } else { speed };
        let tgt = wish * speed; let k = if p.on_ground || p.flying || in_water { 14.0 } else { 3.5 } * dt; p.vel.x += (tgt.x - p.vel.x) * k.min(1.0); p.vel.z += (tgt.z - p.vel.z) * k.min(1.0);
        if p.flying { p.vel.y = if inp.jump { cfg.fly_speed * 0.7 } else if inp.sneak { -cfg.fly_speed * 0.7 } else { 0.0 }; }
        else if ladder { p.vel.y = if inp.jump || mv.y > 0.1 { 3.4 } else if inp.sneak { 0.0 } else { -1.8 }; p.vel.x *= 0.5; p.vel.z *= 0.5; }
        else if in_water { p.vel.y += (if inp.jump { 7.0 } else { -2.0 } - p.vel.y) * (4.0 * dt).min(1.0); }
        else { p.vel.y -= cfg.gravity * dt; p.vel.y = p.vel.y.max(-55.0); }
        let want_jump = (inp.jump || (cfg.auto_jump && self.blocked && mv.length() > 0.3)) && p.on_ground && !p.flying;
        if want_jump { p.vel.y = cfg.jump_speed; p.exhaustion += if p.sprinting { 0.2 } else { 0.05 }; p.on_ground = false; }
        let mut pos = p.pos; let mut vel = p.vel; let guard = p.sneaking && p.on_ground && !creative_fly(p);
        let r = move_box(&self.world, &c, &mut pos, &mut vel, PW, p.height(), dt, guard);
        let (hx, hz) = (r.hit_x, r.hit_z); p.pos = pos; p.vel = vel; self.blocked = (hx || hz) && mv.length() > 0.3;
        // jaga agar auto-jump hanya untuk tinggi 1 blok
        if self.blocked { let a = fwd * 0.6; let tx = (p.pos.x + a.x).floor() as i32; let tz = (p.pos.z + a.z).floor() as i32; let y = p.pos.y.floor() as i32; if self.world.get(tx, y + 1, tz) != AIR && c.b(self.world.get(tx, y + 1, tz)).json.solid { self.blocked = false; } }
        let was_ground = p.on_ground; p.on_ground = r.on_ground;
        // jatuh
        if p.flying || p.in_water || p.on_ladder { p.fall_start = p.pos.y; }
        else if !p.on_ground { p.fall_start = p.fall_start.max(p.pos.y); }
        else if !was_ground {
            let dist = p.fall_start - p.pos.y; let below = self.world.get((p.pos.x).floor() as i32, (p.pos.y - 0.2).floor() as i32, (p.pos.z).floor() as i32);
            p.fall_start = p.pos.y;
            let soft = c.b(below).json.id == "soft_moss";
            if dist > 3.0 && !soft && !creative { let d = (dist - 3.0).ceil(); self.hurt_player(d, None, "fall"); } else if dist > 1.5 { let m = c.b(below).json.sound.clone(); let pp = self.player.pos; self.sound(&format!("step_{m}"), pp); }
        }
        let p = &mut self.player;
        if p.pos.y < -20.0 { p.pos.y = 90.0; p.vel = Vec3::ZERO; }
        // langkah kaki + kebisingan
        if p.on_ground && !p.flying { let hv = Vec2::new(p.vel.x, p.vel.z).length(); p.step_dist += hv * dt;
            let stride = if p.sprinting { 2.4 } else { 1.9 }; if p.step_dist > stride && hv > 1.0 { p.step_dist = 0.0; let below = self.world.get(p.pos.x.floor() as i32, (p.pos.y - 0.2).floor() as i32, p.pos.z.floor() as i32);
                let m = c.b(below).json.sound.clone(); let pos = p.pos; let loud = if p.sneaking { 0.0 } else if p.sprinting { 10.0 } else { 4.0 }; if !p.sneaking { self.sound(&format!("step_{m}"), pos); } if loud > 0.0 { self.noise(pos, loud); } } }
        if in_water && !was_water(&self.player) { let pp = self.player.pos; self.sound("splash", pp); }
        // status survival
        if !creative {
            let p = &mut self.player;
            if p.head_in_water { p.air -= dt; if p.air < 0.0 { p.air = 0.0; p.starve_t += dt; if p.starve_t > 1.0 { p.starve_t = 0.0; self.hurt_player(2.0, None, "drown"); } } } else { p.air = (p.air + dt * 4.0).min(10.0); }
            let p = &mut self.player;
            p.exhaustion += if p.sprinting && p.on_ground { 0.1 * dt * 6.0 } else { 0.0 } + dt * 0.012;
            if p.exhaustion > 4.0 { p.exhaustion = 0.0; if p.saturation > 0.0 { p.saturation = (p.saturation - 1.0).max(0.0); } else { p.hunger = (p.hunger - 1.0).max(0.0); } }
            if p.hunger >= 18.0 && p.health < cfg.max_health { p.regen_t += dt; if p.regen_t > 3.5 { p.regen_t = 0.0; p.health = (p.health + 1.0).min(cfg.max_health); p.exhaustion += 0.6; } }
            else if p.hunger <= 0.0 { p.regen_t += dt; if p.regen_t > 4.0 { p.regen_t = 0.0; if p.health > 1.0 { self.hurt_player(1.0, None, "starve"); } } } else { p.regen_t = 0.0; }
            let p = &mut self.player; if p.warm && p.health < cfg.max_health { p.regen_t += dt * 0.5; }
        } else { self.player.health = cfg.max_health; self.player.hunger = cfg.max_hunger; self.player.air = 10.0; }
        self.update_use_and_mine(dt, inp);
        // pungut drop
        self.pickup_drops();
    }
    pub fn hurt_player(&mut self, amount: f32, from: Option<Vec3>, kind: &str) {
        if self.mode == Mode::Creative || self.player.invuln > 0.0 || self.player.dead { return; }
        let c = self.c.clone(); let mut a = amount;
        if kind != "fall" && kind != "drown" && kind != "starve" {
            let def = self.player.inv.defense(&c) as f32; a *= 1.0 - (def * 0.04).min(0.8);
            if self.player.blocking { if let (Some(f), Some(s)) = (from, self.player.inv.held()) { let dir = (f - self.player.pos).normalize_or_zero(); if self.player.look_dir().dot(dir) > 0.2 { a *= 1.0 - c.it(s.item).json.block; if let Some(h) = self.player.inv.slots[self.player.inv.selected].as_mut() { h.dur = h.dur.saturating_sub(2); if h.dur == 0 { self.player.inv.slots[self.player.inv.selected] = None; } } } } }
            for s in self.player.inv.armor.iter_mut() { if let Some(it) = s { it.dur = it.dur.saturating_sub(1); if it.dur == 0 { *s = None; } } }
        }
        let p = &mut self.player; p.health -= a; p.hurt_t = 0.45; p.invuln = if kind == "starve" { 0.0 } else { 0.5 };
        if let Some(f) = from { let d = (p.pos - f).normalize_or_zero(); p.vel += Vec3::new(d.x * 5.0, 4.0, d.z * 5.0); p.on_ground = false; }
        let pos = p.pos; self.emit(Ev::PlayerHurt); self.sound("hurt_player", pos); self.noise(pos, 10.0);
        if self.player.health <= 0.0 { self.kill_player(); }
    }
    fn kill_player(&mut self) {
        self.player.dead = true; self.player.health = 0.0; let pos = self.player.pos + Vec3::Y; let c = self.c.clone();
        let mut items: Vec<ItemStack> = self.player.inv.slots.iter_mut().filter_map(|s| s.take()).collect(); items.extend(self.player.inv.armor.iter_mut().filter_map(|s| s.take()));
        for s in items { let v = Vec3::new(self.rng.range(-3., 3.), self.rng.range(2., 5.), self.rng.range(-3., 3.)); self.drops.push(DropItem { pos, vel: v, item: s.item, count: s.count, dur: s.dur, age: 0.0, delay: 1.5 }); }
        let _ = c; self.sound("death_player", pos); self.emit(Ev::PlayerDied);
    }
    pub fn respawn(&mut self) {
        let c = self.c.clone(); let spawn = self.player.spawn; let inv = std::mem::take(&mut self.player.inv); let mut p = Player::new(&c, spawn); p.inv = inv; p.spawn = spawn; p.invuln = c.config.respawn_invulnerable_s; p.compass_target = self.player.compass_target; self.player = p;
        // pastikan titik respawn aman
        let (x, z) = (spawn.x.floor() as i32, spawn.z.floor() as i32); if self.world.loaded(x, z) { let y = self.world.top_solid(x, z, &c); if !self.world.collides(&c, &self.player.aabb()) {} else { self.player.pos.y = y as f32 + 1.01; } }
        self.emit(Ev::Respawned);
    }

    // ---------------------------------------------------------------- blok
    fn tool_info(&self) -> (ToolKind, u8, f32, f32) {
        match self.player.inv.held() { Some(s) => { let j = &self.c.it(s.item).json; if j.kind == "tool" { let k = match j.tool.as_deref() { Some("pickaxe") => ToolKind::Pickaxe, Some("axe") => ToolKind::Axe, Some("shovel") => ToolKind::Shovel, Some("hoe") => ToolKind::Hoe, _ => ToolKind::Blade }; (k, j.tier, j.speed, j.damage) } else { (ToolKind::Hand, 0, 1.0, 1.0) } } None => (ToolKind::Hand, 0, 1.0, 1.0) }
    }
    pub fn break_time(&self, id: BlockId) -> f32 {
        let d = self.c.b(id); if d.json.hardness < 0.0 { return f32::INFINITY; } if self.mode == Mode::Creative { return 0.0; }
        let (k, tier, speed, _) = self.tool_info(); let ok = d.tool == ToolKind::Hand || (k == d.tool && tier >= d.json.tier);
        if d.json.hardness == 0.0 { return 0.0; }
        let mult = if k == d.tool && d.tool != ToolKind::Hand { speed } else { 1.0 };
        d.json.hardness * if ok { 1.5 } else { 5.0 } / mult
    }
    fn hand_drops_ok(&self, id: BlockId) -> bool { let d = self.c.b(id); let (k, tier, _, _) = self.tool_info(); !(d.tool == ToolKind::Pickaxe && (k != ToolKind::Pickaxe || tier < d.json.tier)) && !(d.json.tier > 0 && (k != d.tool || tier < d.json.tier)) }
    pub fn break_block(&mut self, p: IVec3, by_player: bool) {
        let c = self.c.clone(); let id = self.world.get(p.x, p.y, p.z); if id == AIR { return; } let d = c.b(id); let m = self.world.meta(p.x, p.y, p.z); let center = p.as_vec3() + Vec3::splat(0.5);
        if d.json.hardness < 0.0 || d.render == Render::Fluid { return; }
        self.emit(Ev::Particles(p, id)); self.sound(&format!("dig_{}", d.json.sound), center); self.noise(center, 14.0); self.echo_record(center, format!("dig_{}", d.json.sound));
        let give = by_player && self.mode == Mode::Survival && self.hand_drops_ok(id) || !by_player;
        if give { let mut out = vec![]; for dr in &d.drops { if self.rng.chance(dr.chance) { let n = self.rng.int(dr.min as i32, dr.max as i32).max(0) as u16; if n > 0 { out.push((dr.item, n)); } } }
            // tanaman matang menjatuhkan hasil panen
            if let Some(crop) = &d.json.crop { let st = stage(m); out.clear(); let (it, seed): (&str, &str) = match crop.as_str() { "wheat" => ("wheat_seeds", "wheat_seeds"), "carrot" => ("carrot", "carrot_seeds"), _ => ("wild_berries", "berry_seeds") };
                if st >= 3 { out.push((c.item(it), self.rng.int(1, 3) as u16)); if self.rng.chance(0.3) { out.push((c.item(seed), 1)); } } else { out.push((c.item(seed), 1)); } }
            for (it, n) in out { self.spawn_drop(center, it, n); } }
        // isi blok entity
        if let Some(be) = self.bes.remove(&(p.x, p.y, p.z)) { match be { BE::Crate(v) => for s in v.into_iter().flatten() { self.spawn_drop_stack(center, s); }, BE::Furnace(f) => for s in [f.input, f.fuel, f.output].into_iter().flatten() { self.spawn_drop_stack(center, s); }, _ => {} } }
        self.set_block(p, AIR, 0);
        if d.render == Render::Door { let o = if m & M_UPPER != 0 { -1 } else { 1 }; let q = p + IVec3::Y * o; if self.world.get(q.x, q.y, q.z) == id { self.set_block(q, AIR, 0); } }
        self.check_support(p);
        if by_player && self.mode == Mode::Survival { self.wear_tool(1); self.player.exhaustion += 0.02; }
        self.stats_break += 1;
    }
    fn wear_tool(&mut self, n: u16) { let sel = self.player.inv.selected; let c = self.c.clone(); if let Some(s) = self.player.inv.slots[sel].as_mut() { let j = &c.it(s.item).json; if j.durability > 0 && j.kind != "lure" { s.dur = s.dur.saturating_sub(n); if s.dur == 0 { self.player.inv.slots[sel] = None; let pp = self.player.pos; self.sound("dig_metal", pp); } } } }
    /// Blok yang kehilangan penyangga (tanaman, obor, tangga, pintu atas) dilepas.
    pub fn check_support(&mut self, p: IVec3) {
        let c = self.c.clone();
        for q in [p + IVec3::Y, p + IVec3::X, p - IVec3::X, p + IVec3::Z, p - IVec3::Z] {
            let id = self.world.get(q.x, q.y, q.z); if id == AIR { continue; } let d = c.b(id); let m = self.world.meta(q.x, q.y, q.z);
            let below = c.b(self.world.get(q.x, q.y - 1, q.z)); let sol = |v: IVec3| { let b = c.b(self.world.get(v.x, v.y, v.z)); b.opaque || (b.json.solid && b.render != Render::Cross) };
            let ok = match d.render { Render::Cross => if d.json.render == "torch" || d.json.id == "torch" { sol(q - IVec3::Y) || [IVec3::X, -IVec3::X, IVec3::Z, -IVec3::Z].iter().any(|o| sol(q + *o)) } else if d.json.id == "hanging_lantern" || d.json.id == "wind_chime" { sol(q + IVec3::Y) || sol(q - IVec3::Y) } else if d.json.crop.is_some() { below.interact == Interact::GardenPlot || (d.json.crop.as_deref() == Some("berry") && matches!(below.json.id.as_str(), "grass_block" | "dirt")) } else { below.opaque || below.json.id.contains("dirt") || below.json.id == "grass_block" || below.json.id.ends_with("sand") || below.json.id == "stone" || below.interact == Interact::GardenPlot || below.json.id.ends_with("moss") },
                Render::Ladder => { let o = match m & 3 { 0 => -IVec3::Z, 1 => IVec3::X, 2 => IVec3::Z, _ => -IVec3::X }; sol(q + o) } Render::Door => { if m & M_UPPER != 0 { self.world.get(q.x, q.y - 1, q.z) == id } else { sol(q - IVec3::Y) } } _ => true };
            if !ok { self.break_block(q, false); }
        }
    }
    pub fn spawn_drop(&mut self, pos: Vec3, item: ItemId, n: u16) { let dur = self.c.it(item).json.durability; self.spawn_drop_stack(pos, ItemStack { item, count: n, dur }); }
    pub fn spawn_drop_stack(&mut self, pos: Vec3, s: ItemStack) { let v = Vec3::new(self.rng.range(-1.2, 1.2), self.rng.range(2.0, 3.5), self.rng.range(-1.2, 1.2)); self.drops.push(DropItem { pos, vel: v, item: s.item, count: s.count, dur: s.dur, age: 0.0, delay: 0.6 }); }
    fn pickup_drops(&mut self) {
        let c = self.c.clone(); let pp = self.player.pos + Vec3::Y * 0.8; let mut got = false; let mut i = 0;
        while i < self.drops.len() { let d = &self.drops[i]; let dist = d.pos.distance(pp);
            if d.delay <= 0.0 && dist < 1.3 { let (it, n, dur) = (d.item, d.count, d.dur); let left = self.player.inv.add(&c, it, n, dur); if left < n { got = true; } if left == 0 { self.drops.swap_remove(i); continue; } else { self.drops[i].count = left; } }
            i += 1; }
        if got { let p = self.player.pos; self.sound("pickup", p); }
    }
    fn update_entities(&mut self, dt: f32) {
        let c = self.c.clone(); let pp = self.player.pos + Vec3::Y * 0.8; let mut i = 0;
        while i < self.drops.len() {
            let d = &mut self.drops[i]; d.age += dt; d.delay -= dt; d.vel.y -= 22.0 * dt; let mut pos = d.pos; let mut vel = d.vel;
            let to = pp - d.pos; if d.delay <= 0.0 && to.length() < 2.6 && !self.player.dead { vel += to.normalize_or_zero() * 14.0 * dt; }
            let r = move_box(&self.world, &c, &mut pos, &mut vel, 0.25, 0.25, dt, false); if r.on_ground { vel.x *= 0.8; vel.z *= 0.8; }
            let d = &mut self.drops[i]; d.pos = pos; d.vel = vel; if d.age > 300.0 || d.pos.y < -10.0 { self.drops.swap_remove(i); continue; } i += 1;
        }
        // panah
        let mut i = 0;
        while i < self.arrows.len() {
            let a = &mut self.arrows[i]; a.age += dt; if a.stuck > 0.0 { a.stuck -= dt; if a.stuck <= 0.0 { self.arrows.swap_remove(i); } else { i += 1; } continue; }
            a.vel.y -= 14.0 * dt; let np = a.pos + a.vel * dt; let dir = np - a.pos; let len = dir.length();
            let hit = if len > 0.0 { self.world.raycast(&c, a.pos, dir, len) } else { None };
            let a = &mut self.arrows[i];
            if let Some(h) = hit { a.pos = a.pos + dir.normalize() * h.dist; a.stuck = 6.0; a.vel = Vec3::ZERO; let p = a.pos; self.sound("arrow_hit", p); i += 1; continue; }
            a.pos = np; let (from_player, dmg, pos, vel) = (a.from_player, a.damage, a.pos, a.vel); let mut remove = a.age > 12.0;
            if from_player { if let Some(k) = self.mobs.iter().position(|m| m.st != St::Dead && mob_hit(&c, m, pos)) { self.hurt_mob(k, dmg, Some(pos - vel)); remove = true; } }
            else if !self.player.dead && pos.distance(self.player.pos + Vec3::Y) < 0.8 { let src = pos - vel; self.hurt_player(dmg, Some(src), "arrow"); remove = true; }
            if remove { self.arrows.swap_remove(i); } else { i += 1; }
        }
    }

    // ---------------------------------------------------------------- mining / use
    fn target(&self, reach: f32) -> (Option<Hit>, Option<(bool, usize, f32)>) {
        let c = &self.c; let o = self.player.eye(); let d = self.player.look_dir(); let hit = self.world.raycast(c, o, d, reach);
        let mut best: Option<(bool, usize, f32)> = None;
        for (i, m) in self.mobs.iter().enumerate() { if m.st == St::Dead { continue; } let h = c.mobs[m.kind].json.hitbox; if let Some(t) = ray_box(o, d, m.pos - Vec3::new(h[0].max(h[2]) / 2., 0., h[0].max(h[2]) / 2.), m.pos + Vec3::new(h[0].max(h[2]) / 2., h[1], h[0].max(h[2]) / 2.)) { if t < reach && best.map_or(true, |b| t < b.2) { best = Some((true, i, t)); } } }
        for (i, v) in self.villagers.iter().enumerate() { if let Some(t) = ray_box(o, d, v.pos - Vec3::new(0.3, 0., 0.3), v.pos + Vec3::new(0.3, 1.9, 0.3)) { if t < reach && best.map_or(true, |b| t < b.2) { best = Some((false, i, t)); } } }
        if let (Some(b), Some(h)) = (best, hit) { if h.dist < b.2 { best = None; } }
        (hit, best)
    }
    fn update_use_and_mine(&mut self, dt: f32, inp: &Input) {
        let c = self.c.clone(); let reach = c.config.reach; let (hit, ent) = self.target(reach);
        // makan (tahan)
        if let Some(it) = self.player.eating { if inp.use_held && self.player.inv.held().map_or(false, |s| s.item == it) { self.player.eat_t += dt; if self.player.eat_t > 1.6 { self.finish_eat(it); } } else { self.player.eating = None; self.player.eat_t = 0.0; } }
        if inp.use_press { self.do_use(hit, ent); }
        if inp.mine && self.player.eating.is_none() {
            if let Some((is_mob, i, _)) = ent { if self.player.attack_cd <= 0.0 { let (_, _, _, dmg) = self.tool_info(); let crit = !self.player.on_ground && self.player.vel.y < 0.0; let dmg = dmg * if crit { 1.5 } else { 1.0 }; self.player.attack_cd = 0.5; self.player.swing = 0.35; self.emit(Ev::Swing);
                let from = self.player.pos;
                if is_mob { self.hurt_mob(i, dmg, Some(from)); } else if let Some(v) = self.villagers.get_mut(i) { v.clip = "shake".into(); v.talk_t = 1.2; }
                if self.mode == Mode::Survival { self.wear_tool(2); self.player.exhaustion += 0.1; } } self.player.mine_pos = None; self.player.mine_prog = 0.0; }
            else if let Some(h) = hit { let id = self.world.get(h.pos.x, h.pos.y, h.pos.z);
                if self.player.mine_pos != Some(h.pos) { self.player.mine_pos = Some(h.pos); self.player.mine_prog = 0.0; self.player.swing = 0.3; }
                let bt = self.break_time(id); self.player.mine_prog += dt; self.player.swing = 0.3;
                if (self.player.mine_prog * 3.0) as u32 % 2 == 0 && self.player.mine_prog > 0.0 && ((self.player.mine_prog / 0.28) as u32) != (((self.player.mine_prog - dt) / 0.28) as u32) { let m = c.b(id).json.sound.clone(); let pos = h.pos.as_vec3() + Vec3::splat(0.5); self.sound(&format!("dig_{m}"), pos); self.noise(pos, 8.0); }
                if self.player.mine_prog >= bt { self.break_block(h.pos, true); self.player.mine_pos = None; self.player.mine_prog = 0.0; if self.mode == Mode::Creative { self.player.attack_cd = 0.0; self.player.mine_prog = -0.15; } } }
            else { self.player.mine_pos = None; self.player.mine_prog = 0.0; }
        } else { self.player.mine_pos = None; self.player.mine_prog = 0.0; }
    }
    fn finish_eat(&mut self, it: ItemId) {
        let c = self.c.clone(); let j = &c.it(it).json; let pos = self.player.pos; self.player.eating = None; self.player.eat_t = 0.0;
        if self.mode == Mode::Survival { self.player.inv.take_selected(1); } self.player.hunger = (self.player.hunger + j.hunger).min(c.config.max_hunger); self.player.saturation = (self.player.saturation + j.saturation).min(self.player.hunger);
        self.player.health = (self.player.health + j.heal).min(c.config.max_health); self.sound(if j.drink { "drink" } else { "eat" }, pos);
    }
    pub fn hurt_mob(&mut self, i: usize, dmg: f32, from: Option<Vec3>) {
        let c = self.c.clone(); let m = &mut self.mobs[i]; if m.st == St::Dead { return; } m.hp -= dmg; m.hurt_t = 0.35; let kind = m.kind; let id = m.id; let pos = m.pos; let cat = c.mobs[kind].json.category.clone();
        if let Some(f) = from { let d = (m.pos - f).normalize_or_zero(); m.vel += Vec3::new(d.x * 5.0, 3.5, d.z * 5.0); m.on_ground = false; }
        m.aggro = 15.0; m.timer = 0.0;
        // adaptasi: ketakutan/kewaspadaan meningkat
        if cat == "passive" { self.fear[kind] = (self.fear[kind] + 0.25).min(1.5); } else { self.wary[kind] = (self.wary[kind] + 0.3).min(2.0); }
        let ai = self.mobs[i].ai; if ai == Ai::Pack { self.pack_alert = 25.0; }
        let grp = self.mobs[i].group; for o in self.mobs.iter_mut() { if o.id != id && o.group == grp && o.kind == kind && o.pos.distance(pos) < 20.0 { o.aggro = 12.0; } }
        self.sound(&format!("{}_hurt", c.mobs[kind].json.sound), pos); self.emit(Ev::MobHurt(id));
        if self.mobs[i].hp <= 0.0 { let m = &mut self.mobs[i]; m.st = St::Dead; m.clip = Clip::Death; m.death_t = 0.0; m.vel.x = 0.0; m.vel.z = 0.0; let (dd, pos) = (c.mobs[kind].drops.clone(), m.pos + Vec3::Y * 0.4);
            for d in dd { if self.rng.chance(d.chance) { let n = self.rng.int(d.min as i32, d.max as i32); if n > 0 { self.spawn_drop(pos, d.item, n as u16); } } } self.emit(Ev::MobDied(id)); }
    }
    fn do_use(&mut self, hit: Option<Hit>, ent: Option<(bool, usize, f32)>) {
        let c = self.c.clone(); let held = self.player.inv.held(); let creative = self.mode == Mode::Creative; let sneak = self.player.sneaking;
        let kind = held.map(|s| c.it(s.item).json.kind.clone()).unwrap_or_default(); let item = held.map(|s| s.item);
        // entitas
        if let Some((is_mob, i, _)) = ent { if self.use_on_entity(is_mob, i, item) { return; } }
        // blok interaktif
        if let Some(h) = hit { let id = self.world.get(h.pos.x, h.pos.y, h.pos.z); let d = c.b(id);
            if d.interact != Interact::None && !(sneak && held.is_some()) && self.interact_block(h.pos, id) { return; } }
        match kind.as_str() {
            "food" => { let j = &c.it(item.unwrap()).json; if self.player.hunger < c.config.max_hunger - 0.5 || j.heal > 0.0 && self.player.health < c.config.max_health { self.player.eating = Some(item.unwrap()); self.player.eat_t = 0.0; } return; }
            "bow" => { if self.player.bow_cd > 0.0 { return; } let bolt = c.item("stone_bolt"); if creative || self.player.inv.count(bolt) > 0 { if !creative { self.player.inv.remove(bolt, 1); } self.wear_tool(1); self.player.bow_cd = 0.7; let d = self.player.look_dir(); let o = self.player.eye() + d * 0.5; let dmg = c.it(item.unwrap()).json.damage;
                self.arrows.push(Arrow { pos: o, vel: d * 32.0, damage: dmg, from_player: true, age: 0.0, stuck: 0.0 }); self.sound("bow_shot", o); self.noise(o, 18.0); self.emit(Ev::Shoot(o)); } else { self.emit(Ev::Msg("Butuh Stone Bolt".into())); } return; }
            "lure" => { self.lure_t = 20.0; self.lure_pos = self.player.pos; if !creative { self.player.inv.take_selected(1); } self.emit(Ev::Msg("Creature Lure dipakai".into())); return; }
            "repair" => { let amount = c.it(item.unwrap()).json.amount; let mut best: Option<usize> = None; let mut worst = 1.0f32;
                for (i, s) in self.player.inv.slots.iter().enumerate() { if let Some(s) = s { let max = c.it(s.item).json.durability; if max > 0 && c.it(s.item).json.stack == 1 { let r = s.dur as f32 / max as f32; if r < worst { worst = r; best = Some(i); } } } }
                if let Some(i) = best { let s = self.player.inv.slots[i].as_mut().unwrap(); let max = c.it(s.item).json.durability; s.dur = (s.dur + amount).min(max); self.player.inv.take_selected(1); self.emit(Ev::Msg("Peralatan diperbaiki".into())); } else { self.emit(Ev::Msg("Tidak ada peralatan rusak".into())); } return; }
            "armor" => { let sel = self.player.inv.selected; if self.player.inv.equip(&c, sel) { self.emit(Ev::Msg("Armor dipakai".into())); } return; }
            "utility" => { let n = c.it(item.unwrap()).json.id.clone(); self.use_utility(&n); return; }
            "bucket" => { if let Some(h) = hit { let id = self.world.get(h.pos.x, h.pos.y, h.pos.z); if c.b(id).interact == Interact::GardenPlot { self.hydrate(h.pos); return; } } let pp = self.player.pos; self.sound("drink", pp); self.player.hunger = (self.player.hunger + 1.0).min(c.config.max_hunger); return; }
            _ => {} }
        let Some(h) = hit else { return }; let Some(item) = item else { return }; let j = &c.it(item).json; let id = self.world.get(h.pos.x, h.pos.y, h.pos.z);
        if kind == "tool" && j.tool.as_deref() == Some("hoe") { if h.normal.y == 1 || true { let n = c.b(id).json.id.as_str(); if matches!(n, "dirt" | "grass_block" | "coarse_dirt") && self.world.get(h.pos.x, h.pos.y + 1, h.pos.z) == AIR { let gp = c.block("garden_plot"); self.set_block(h.pos, gp, 0); let pos = h.pos.as_vec3() + Vec3::splat(0.5); self.sound("dig_dirt", pos); self.hydrate_check(h.pos); self.wear_tool(1); } } return; }
        if kind == "seed" && j.plant.is_some() { self.plant(h, item); return; }
        if kind == "fertilizer" { self.fertilize(h.pos, j.boost); return; }
        if let Some(b) = c.it(item).places { let np = h.pos + h.normal; self.place(np, b, h); }
    }
    fn use_on_entity(&mut self, is_mob: bool, i: usize, item: Option<ItemId>) -> bool {
        let c = self.c.clone(); let creative = self.mode == Mode::Creative;
        if !is_mob { if let Some(v) = self.villagers.get_mut(i) { v.talk_t = 2.0; v.clip = if v.talk_t > 0.0 && (v.id % 2 == 0) { "talk".into() } else { "nod".into() }; v.target = None; v.yaw = (self.player.pos.x - v.pos.x).atan2(self.player.pos.z - v.pos.z); let n = c.villagers[v.variant].name.clone(); self.emit(Ev::Msg(n)); } return true; }
        let kind = self.mobs[i].kind; let def = &c.mobs[kind]; let Some(item) = item else { return false };
        let j = &c.it(item).json;
        if def.json.produces.as_ref().map_or(false, |p| p.shear) && j.tool.as_deref() == Some("blade") { if self.mobs[i].sheared <= 0.0 { self.mobs[i].sheared = def.json.produces.as_ref().unwrap().every; let p = self.mobs[i].pos + Vec3::Y * 0.6; let n = self.rng.int(1, 2) as u16; self.spawn_drop(p, def.produce_item.unwrap(), n); self.wear_tool(1); self.sound("pickup", p); return true; } return false; }
        let feed = def.lure == Some(item) || (def.json.produces.is_some() && j.id == "wheat_seeds");
        if feed && def.json.category != "hostile" { let m = &mut self.mobs[i]; if !m.tame && def.json.produces.is_some() { m.tame = true; m.home = m.pos; } m.aggro = 0.0; self.fear[kind] = (self.fear[kind] - 0.1).max(0.0); if !creative { self.player.inv.take_selected(1); } let p = m.pos; self.sound("eat", p); return true; }
        false
    }
    fn use_utility(&mut self, name: &str) {
        let p = self.player.pos;
        match name {
            "compass" => { let t = self.player.compass_target.unwrap_or(self.player.spawn); let d = t - p; let ang = d.x.atan2(-d.z).to_degrees().rem_euclid(360.0); let dirs = ["U", "TL", "T", "TG", "S", "BD", "B", "BL"]; let name = dirs[((ang + 22.5) / 45.0) as usize % 8];
                self.emit(Ev::Msg(format!("Kompas: target ke arah {} ({} m)", name, Vec2::new(d.x, d.z).length() as i32))); }
            "map_fragment" => { let b = self.biome_name(p.x.floor() as i32, p.z.floor() as i32); self.emit(Ev::Msg(format!("Peta: {} · X {} Y {} Z {}", b, p.x as i32, p.y as i32, p.z as i32))); }
            "pocket_clock" => { let s = self.clock_string(); self.emit(Ev::Msg(format!("Jam {} (hari {})", s, self.day + 1))); }
            "seed_pouch" => self.emit(Ev::Msg("Seed Pouch: tanam bibit langsung ke Garden Plot".into())),
            _ => {} }
    }
    fn can_place_at(&self, p: IVec3, id: BlockId) -> bool {
        let c = &self.c; if p.y < 1 || p.y >= H - 1 { return false; } let cur = c.b(self.world.get(p.x, p.y, p.z));
        if cur.json.id != "air" && cur.render != Render::Fluid && cur.render != Render::Cross { return false; }
        let d = c.b(id); if d.json.solid && d.render != Render::Cross { let b = [p.x as f32, p.y as f32, p.z as f32, p.x as f32 + 1., p.y as f32 + 1., p.z as f32 + 1.]; let a = self.player.aabb(); if a[0] < b[3] && a[3] > b[0] && a[1] < b[4] && a[4] > b[1] && a[2] < b[5] && a[5] > b[2] { return false; } }
        true
    }
    fn place(&mut self, np: IVec3, b: BlockId, h: Hit) {
        let c = self.c.clone(); let d = c.b(b); if !self.can_place_at(np, b) { return; } let creative = self.mode == Mode::Creative; let mut meta = 0u8;
        let yaw = self.player.yaw; let face_player = { let f = yaw.rem_euclid(std::f32::consts::TAU); (((f + 0.785) / 1.5708) as u8 + 2) & 3 }; // sisi yang menghadap pemain (0:-z,1:+x,2:+z,3:-x)
        let sol = |w: &World, q: IVec3| { let bb = c.b(w.get(q.x, q.y, q.z)); bb.opaque || (bb.json.solid && bb.render == Render::Box) };
        match d.render {
            Render::Cross => { let below = c.b(self.world.get(np.x, np.y - 1, np.z)); let torch = d.json.id == "torch"; let hang = d.json.id == "hanging_lantern" || d.json.id == "wind_chime";
                let ok = if torch { sol(&self.world, np - IVec3::Y) || [IVec3::X, -IVec3::X, IVec3::Z, -IVec3::Z].iter().any(|o| sol(&self.world, np + *o)) } else if hang { sol(&self.world, np + IVec3::Y) || sol(&self.world, np - IVec3::Y) } else if d.json.sapling.is_some() { matches!(below.json.id.as_str(), "dirt" | "grass_block" | "coarse_dirt") } else if d.json.crop.is_some() { below.interact == Interact::GardenPlot || (d.json.crop.as_deref() == Some("berry") && matches!(below.json.id.as_str(), "grass_block" | "dirt")) } else { below.opaque || below.interact == Interact::GardenPlot };
                if !ok { return; } }
            Render::Ladder => { let sides = [(0u8, -IVec3::Z), (1, IVec3::X), (2, IVec3::Z), (3, -IVec3::X)]; let want = h.normal; let f = sides.iter().find(|(_, o)| *o == -want).map(|s| s.0); match f { Some(f) if sol(&self.world, np - want) && want.y == 0 => meta = f, _ => { let mut found = false; for (f, o) in sides { if sol(&self.world, np + o) { meta = f; found = true; break; } } if !found { return; } } } }
            Render::Door => { if !self.can_place_at(np + IVec3::Y, b) || !sol(&self.world, np - IVec3::Y) { return; } meta = face_player; self.set_block(np + IVec3::Y, b, meta | M_UPPER); }
            _ => { if matches!(d.interact, Interact::Furnace | Interact::Bed | Interact::Hatch) { meta = face_player; } }
        }
        self.set_block(np, b, meta);
        if !creative { self.player.inv.take_selected(1); }
        let pos = np.as_vec3() + Vec3::splat(0.5); self.sound(&format!("place_{}", d.json.sound), pos); self.noise(pos, 10.0); self.player.swing = 0.25; self.emit(Ev::Swing); self.echo_record(pos, format!("place_{}", d.json.sound));
        if d.json.id == "stone_furnace" { self.be(np); }
        if d.interact == Interact::GardenPlot { self.hydrate_check(np); }
    }
    fn plant(&mut self, h: Hit, item: ItemId) {
        let c = self.c.clone(); let j = &c.it(item).json; let id = self.world.get(h.pos.x, h.pos.y, h.pos.z); let above = h.pos + IVec3::Y; let pl = c.block(j.plant.as_deref().unwrap());
        if c.b(pl).json.sapling.is_some() { let np = h.pos + h.normal; if matches!(c.b(id).json.id.as_str(), "dirt" | "grass_block" | "coarse_dirt") && h.normal.y == 1 && self.world.get(np.x, np.y, np.z) == AIR { self.set_block(np, pl, 0); if self.mode == Mode::Survival { self.player.inv.take_selected(1); } let p = np.as_vec3(); self.sound("place_grass", p); } return; }
        if c.b(id).interact == Interact::GardenPlot && self.world.get(above.x, above.y, above.z) == AIR { self.set_block(above, pl, 0); if self.mode == Mode::Survival { self.player.inv.take_selected(1); } let p = above.as_vec3(); self.sound("place_grass", p); }
    }
    fn hydrate(&mut self, p: IVec3) { let c = self.c.clone(); let gp = c.block("garden_plot"); for dx in -1..=1 { for dz in -1..=1 { let q = p + IVec3::new(dx, 0, dz); if self.world.get(q.x, q.y, q.z) == gp { let m = self.world.meta(q.x, q.y, q.z) | M_WET; self.set_block(q, gp, m); } } } let pos = p.as_vec3(); self.sound("splash", pos); }
    fn hydrate_check(&mut self, p: IVec3) { let c = self.c.clone(); let w = c.block("water"); for dx in -4..=4 { for dz in -4..=4 { for dy in -1..=1 { if self.world.get(p.x + dx, p.y + dy, p.z + dz) == w { let gp = c.block("garden_plot"); let m = self.world.meta(p.x, p.y, p.z) | M_WET; self.set_block(p, gp, m); return; } } } } }
    fn fertilize(&mut self, p: IVec3, boost: u8) {
        let c = self.c.clone(); let id = self.world.get(p.x, p.y, p.z); let d = c.b(id);
        if d.json.crop.is_some() { let m = self.world.meta(p.x, p.y, p.z); let st = (stage(m) + boost).min(3); self.set_block(p, id, (m & 0x0F) | (st << 4)); if self.mode == Mode::Survival { self.player.inv.take_selected(1); } }
        else if d.json.sapling.is_some() { if self.grow_tree(p) && self.mode == Mode::Survival { self.player.inv.take_selected(1); } }
    }
    pub fn grow_tree(&mut self, p: IVec3) -> bool {
        let c = self.c.clone(); let id = self.world.get(p.x, p.y, p.z); let pine = c.b(id).json.sapling.as_deref() == Some("pine");
        let (log, leaf) = if pine { (c.block("pine_log"), c.block("pine_leaves")) } else { (c.block("oak_log"), c.block("oak_leaves")) }; let h = if pine { 7 } else { 5 };
        for y in 1..=h + 1 { if self.world.get(p.x, p.y + y, p.z) != AIR { return false; } }
        self.set_block(p, AIR, 0); for y in 0..h { self.set_block(p + IVec3::Y * y, log, 0); }
        for dy in (h - 3)..=(h + 1) { let r = if pine { ((h + 1 - dy) / 2).max(if dy >= h { 0 } else { 1 }) } else if dy >= h { 1 } else { 2 }; for dz in -r..=r { for dx in -r..=r { if dx.abs() == r && dz.abs() == r && r > 1 { continue; } let q = p + IVec3::new(dx, dy, dz); if self.world.get(q.x, q.y, q.z) == AIR || c.b(self.world.get(q.x, q.y, q.z)).render == Render::Cross { if !(dx == 0 && dz == 0 && dy < h) { self.set_block(q, leaf, 0); } } } } }
        true
    }
    fn interact_block(&mut self, p: IVec3, id: BlockId) -> bool {
        let c = self.c.clone(); let d = c.b(id); let center = p.as_vec3() + Vec3::splat(0.5); let m = self.world.meta(p.x, p.y, p.z);
        match d.interact {
            Interact::Workbench => { self.emit(Ev::Open(Ui::Workbench)); true }
            Interact::Furnace => { self.be(p); self.emit(Ev::Open(Ui::Furnace(p))); true }
            Interact::Crate => { self.be(p); self.emit(Ev::Open(Ui::Crate(p))); true }
            Interact::Door | Interact::Hatch => { let nm = m ^ M_OPEN; let open = nm & M_OPEN != 0; self.set_block(p, id, nm);
                if d.interact == Interact::Door { let o = if m & M_UPPER != 0 { -1 } else { 1 }; let q = p + IVec3::Y * o; if self.world.get(q.x, q.y, q.z) == id { let qm = self.world.meta(q.x, q.y, q.z); self.set_block(q, id, (qm & !M_OPEN) | (nm & M_OPEN)); } }
                self.sound(if open { "door_open" } else { "door_close" }, center); self.noise(center, 8.0); true }
            Interact::Bed => { if self.sun_height() < 0.05 { let hostile = self.mobs.iter().any(|m| c.mobs[m.kind].json.category == "hostile" && m.st != St::Dead && m.pos.distance(self.player.pos) < 16.0);
                    if hostile { self.emit(Ev::Msg("Tidak bisa tidur: ada makhluk berbahaya di dekat".into())); } else { self.time = 0.01; self.day += 1; self.player.spawn = center + Vec3::Y * 0.5; self.player.health = c.config.max_health; self.emit(Ev::Slept); self.emit(Ev::Msg("Selamat pagi — titik spawn disimpan".into())); } }
                else { self.player.spawn = center + Vec3::Y * 0.5; self.emit(Ev::Msg("Titik spawn disimpan (tidur hanya saat malam)".into())); } true }
            Interact::RainCollector => { let charges = if let BE::Rain { charges, .. } = self.be(p) { *charges } else { 0 };
                if charges > 0 { if let BE::Rain { charges, .. } = self.be(p) { *charges -= 1; } let w = c.item("fresh_water"); if self.player.inv.add(&c, w, 1, 0) > 0 { self.spawn_drop(center, w, 1); } self.sound("splash", center); } else { self.emit(Ev::Msg("Rain Collector kosong — terisi perlahan di tempat terbuka".into())); } true }
            Interact::CompostBin => { let held = self.player.inv.held(); let ready = if let BE::Compost { ready, .. } = self.be(p) { *ready } else { 0 };
                if let Some(s) = held { if c.compost.contains(&s.item) { self.player.inv.take_selected(1); let per = c.compost_per; if let BE::Compost { level, ready } = self.be(p) { *level += 1; if *level >= per { *level -= per; *ready += 1; } } self.sound("place_grass", center); return true; } }
                if ready > 0 { if let BE::Compost { ready, .. } = self.be(p) { *ready -= 1; } let f = c.item("organic_fertilizer"); if self.player.inv.add(&c, f, 1, 0) > 0 { self.spawn_drop(center, f, 1); } self.sound("pickup", center); return true; }
                let lv = if let BE::Compost { level, .. } = self.be(p) { *level } else { 0 }; self.emit(Ev::Msg(format!("Compost Bin: {}/{}", lv, c.compost_per))); true }
            Interact::EchoStone => { let last = if let BE::Echo { last } = self.be(p) { last.clone() } else { None }; let snd = last.unwrap_or_else(|| "echo_ping".into()); self.events.push(Ev::Sound(snd.clone(), center, 1.0)); self.events.push(Ev::Sound("echo_ping".into(), center, 0.6)); self.events.push(Ev::Flash(p)); true }
            Interact::WindChime => { self.sound("chime", center); true }
            Interact::MemoryCrystal => { let saved = if let BE::Memory { saved } = self.be(p) { *saved } else { None };
                match saved { None => { let q = self.player.pos; if let BE::Memory { saved } = self.be(p) { *saved = Some([q.x as i32, q.y as i32, q.z as i32]); } self.emit(Ev::Msg(format!("Memory Crystal menyimpan posisi: {} {} {}", q.x as i32, q.y as i32, q.z as i32))); }
                    Some(s) => { self.player.compass_target = Some(Vec3::new(s[0] as f32, s[1] as f32, s[2] as f32)); self.emit(Ev::Msg(format!("Memory: {} {} {} — kompas diarahkan ke sana", s[0], s[1], s[2]))); } } self.sound("memory_note", center); self.events.push(Ev::Flash(p)); true }
            Interact::GardenPlot | Interact::None => false,
        }
    }
    fn echo_record(&mut self, pos: Vec3, snd: String) {
        let keys: Vec<(i32, i32, i32)> = self.bes.iter().filter(|(k, v)| matches!(v, BE::Echo { .. }) && Vec3::new(k.0 as f32, k.1 as f32, k.2 as f32).distance(pos) < 8.0).map(|(k, _)| *k).collect();
        for k in keys { if let Some(BE::Echo { last }) = self.bes.get_mut(&k) { *last = Some(snd.clone()); } }
    }
    pub fn craft(&mut self, idx: usize) -> bool { let c = self.c.clone(); let r = &c.recipes[idx]; if self.mode == Mode::Creative { return false; } let ok = self.player.inv.craft(&c, r); if ok { let p = self.player.pos; self.sound("craft", p); } ok }
    pub fn near_workbench(&self) -> bool { true }

    // ---------------------------------------------------------------- tick blok
    fn update_block_entities(&mut self, dt: f32) {
        let c = self.c.clone(); let keys: Vec<(i32, i32, i32)> = self.bes.keys().copied().collect(); let mut changes = vec![];
        for k in keys {
            let loaded = self.world.loaded(k.0, k.2); if !loaded { continue; }
            match self.bes.get_mut(&k) { Some(BE::Furnace(f)) => { if f.tick(&c, dt) { changes.push((k, f.lit())); } }
                Some(BE::Rain { charges, timer }) => { if self.world.sky_exposed(k.0, k.1, k.2, &c) { *timer += dt; if *timer > 90.0 { *timer = 0.0; *charges = (*charges + 1).min(3); } } }
                _ => {} }
        }
        for (k, lit) in changes { let p = IVec3::new(k.0, k.1, k.2); let id = self.world.get(p.x, p.y, p.z); let m = self.world.meta(p.x, p.y, p.z); self.set_block(p, id, if lit { m | M_OPEN } else { m & !M_OPEN }); }
    }
    fn random_ticks(&mut self, dt: f32) {
        self.tick_t += dt; if self.tick_t < 1.0 { return; } self.tick_t = 0.0; let c = self.c.clone();
        let (pcx, pcz) = (split(self.player.pos.x.floor() as i32).0, split(self.player.pos.z.floor() as i32).0); let (grass, dirt) = (c.block("grass_block"), c.block("dirt")); let root = c.block("living_root");
        for dx in -3..=3 { for dz in -3..=3 { let cp = (pcx + dx, pcz + dz); if !self.world.chunks.contains_key(&cp) { continue; }
            for _ in 0..c.config.random_ticks_per_chunk * 12 {
                let (lx, lz, y) = (self.rng.int(0, 15), self.rng.int(0, 15), self.rng.int(1, H - 2)); let (x, z) = (cp.0 * CS + lx, cp.1 * CS + lz); let id = self.world.get(x, y, z); if id == AIR { continue; }
                let d = c.b(id); let p = IVec3::new(x, y, z);
                if let Some(crop) = &d.json.crop { let m = self.world.meta(x, y, z); let st = stage(m); if st < 3 { let below = self.world.meta(x, y - 1, z); let wet = below & M_WET != 0; let rate = if wet { 0.5 } else { 0.18 }; if self.rng.chance(rate) { self.set_block(p, id, (m & 0x0F) | ((st + 1) << 4)); } } let _ = crop; }
                else if d.json.sapling.is_some() { if self.rng.chance(0.12) && self.world.sky_exposed(x, y, z, &c) { self.grow_tree(p); } }
                else if d.interact == Interact::GardenPlot { let m = self.world.meta(x, y, z); if m & M_WET != 0 && self.rng.chance(0.05) { let near = (-4..=4).any(|dx| (-4..=4).any(|dz| self.world.get(x + dx, y, z + dz) == c.block("water"))); if !near { self.set_block(p, id, m & !M_WET); } } }
                else if id == dirt && self.world.get(x, y + 1, z) == AIR && self.rng.chance(0.3) { let n = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(a, b)| self.world.get(x + a, y, z + b) == grass); if n && self.world.sky_exposed(x, y, z, &c) { self.set_block(p, grass, 0); } }
                else if id == root && self.rng.chance(0.25) { let (a, b) = [(1, 0), (-1, 0), (0, 1), (0, -1)][self.rng.int(0, 3) as usize]; let t = self.world.get(x + a, y, z + b); let count = (-3..=3).flat_map(|i| (-3..=3).map(move |k| (i, k))).filter(|(i, k)| self.world.get(x + i, y, z + k) == root).count(); if (t == dirt || t == grass) && count < 6 && self.world.get(x + a, y + 1, z + b) == AIR { self.set_block(IVec3::new(x + a, y, z + b), root, 0); } }
            } } }
    }
    fn special_blocks(&mut self, dt: f32) {
        self.scan_t += dt; self.pulse_t += dt; if self.scan_t < 1.0 { return; } self.scan_t = 0.0; let c = self.c.clone(); let pp = self.player.pos; let (px, py, pz) = (pp.x.floor() as i32, pp.y.floor() as i32, pp.z.floor() as i32);
        let (pulse, thermal, chime, snow, ice, lamp, echo) = (c.block("pulse_crystal"), c.block("thermal_rock"), c.block("wind_chime"), c.block("snow"), c.block("ice"), c.block("luminite_lamp"), c.block("echo_stone"));
        let do_pulse = self.pulse_t >= 5.0; if do_pulse { self.pulse_t = 0.0; } let mut warm = false; let mut gust = self.wind > 0.35;
        for y in (py - 12)..=(py + 12) { for z in (pz - 12)..=(pz + 12) { for x in (px - 12)..=(px + 12) {
            let id = self.world.get(x, y, z); if id == AIR || (id != pulse && id != thermal && id != chime) { continue; } let p = IVec3::new(x, y, z); let center = p.as_vec3() + Vec3::splat(0.5);
            if id == thermal { if (x - px).abs() <= 4 && (y - py).abs() <= 3 && (z - pz).abs() <= 4 { warm = true; }
                for d in [IVec3::X, -IVec3::X, IVec3::Y, -IVec3::Y, IVec3::Z, -IVec3::Z] { let q = p + d; let t = self.world.get(q.x, q.y, q.z); if t == snow { self.set_block(q, AIR, 0); } else if t == ice { self.set_block(q, c.block("water"), 0); } } }
            if id == pulse && do_pulse { self.events.push(Ev::Pulse(p)); self.events.push(Ev::Sound("pulse_hum".into(), center, 0.7));
                for dx in -2..=2 { for dy in -2..=2 { for dz in -2..=2 { let q = p + IVec3::new(dx, dy, dz); let t = self.world.get(q.x, q.y, q.z); if t == lamp { self.events.push(Ev::Flash(q)); } else if t == echo { self.events.push(Ev::Sound("echo_ping".into(), q.as_vec3(), 0.8)); self.events.push(Ev::Flash(q)); } else if t == chime { self.events.push(Ev::Sound("chime".into(), q.as_vec3(), 0.8)); } } } } }
            if id == chime && gust && self.rng.chance(0.3) { self.events.push(Ev::Sound("chime".into(), center, 0.7)); gust = gust && self.rng.chance(0.7); }
        } } }
        self.player.warm = warm;
    }
}
fn creative_fly(p: &Player) -> bool { p.flying }
fn was_water(p: &Player) -> bool { p.in_water && p.vel.y < -2.0 && false }
pub fn mob_hit(c: &Content, m: &Mob, p: Vec3) -> bool { let h = c.mobs[m.kind].json.hitbox; let r = h[0].max(h[2]) / 2.0 + 0.1; (p.x - m.pos.x).abs() < r && (p.z - m.pos.z).abs() < r && p.y > m.pos.y - 0.1 && p.y < m.pos.y + h[1] + 0.1 }
pub fn ray_box(o: Vec3, d: Vec3, mn: Vec3, mx: Vec3) -> Option<f32> {
    let (mut t0, mut t1) = (0.0f32, 1e9f32);
    for a in 0..3 { if d[a].abs() < 1e-9 { if o[a] < mn[a] || o[a] > mx[a] { return None; } } else { let (mut a1, mut a2) = ((mn[a] - o[a]) / d[a], (mx[a] - o[a]) / d[a]); if a1 > a2 { std::mem::swap(&mut a1, &mut a2); } t0 = t0.max(a1); t1 = t1.min(a2); if t0 > t1 { return None; } } }
    Some(t0)
}
