//! Pemain: fisika AABB, status survival, serta util gerak bersama untuk mob.
use crate::content::*;
use crate::inventory::*;
use crate::world::*;
use glam::{IVec3, Vec3};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode { Survival, Creative }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Player {
    pub pos: Vec3, pub vel: Vec3, pub yaw: f32, pub pitch: f32, pub on_ground: bool, pub in_water: bool, pub head_in_water: bool, pub on_ladder: bool, pub sneaking: bool, pub sprinting: bool, pub flying: bool,
    pub health: f32, pub hunger: f32, pub saturation: f32, pub exhaustion: f32, pub air: f32, pub fall_start: f32, pub hurt_t: f32, pub invuln: f32, pub dead: bool,
    pub inv: Inventory, pub spawn: Vec3, pub eat_t: f32, pub eating: Option<ItemId>, pub attack_cd: f32, pub bow_cd: f32, pub regen_t: f32, pub starve_t: f32, pub warm: bool,
    pub compass_target: Option<Vec3>, pub blocking: bool, pub sleeping: f32, pub step_dist: f32, pub swing: f32,
    #[serde(skip)] pub mine_pos: Option<IVec3>, #[serde(skip)] pub mine_prog: f32, #[serde(skip)] pub anim_lock: f32,
}
pub const PW: f32 = 0.5;
impl Player {
    pub fn new(c: &Content, spawn: Vec3) -> Self {
        Player { pos: spawn, vel: Vec3::ZERO, yaw: 0.0, pitch: 0.0, on_ground: false, in_water: false, head_in_water: false, on_ladder: false, sneaking: false, sprinting: false, flying: false,
            health: c.config.max_health, hunger: c.config.max_hunger, saturation: 5.0, exhaustion: 0.0, air: 10.0, fall_start: spawn.y, hurt_t: 0.0, invuln: 3.0, dead: false, inv: Inventory::default(), spawn,
            eat_t: 0.0, eating: None, attack_cd: 0.0, bow_cd: 0.0, regen_t: 0.0, starve_t: 0.0, warm: false, compass_target: None, blocking: false, sleeping: 0.0, step_dist: 0.0, swing: 0.0, mine_pos: None, mine_prog: 0.0, anim_lock: 0.0 }
    }
    pub fn height(&self) -> f32 { if self.sneaking { 1.65 } else { 2.0 } }
    pub fn eye_height(&self) -> f32 { if self.sneaking { 1.45 } else { 1.78 } }
    pub fn eye(&self) -> Vec3 { self.pos + Vec3::Y * self.eye_height() }
    pub fn look_dir(&self) -> Vec3 { let (sy, cy) = self.yaw.sin_cos(); let (sp, cp) = self.pitch.sin_cos(); Vec3::new(-sy * cp, sp, -cy * cp) }
    pub fn aabb(&self) -> [f32; 6] { aabb_at(self.pos, PW, self.height()) }
}
pub fn aabb_at(p: Vec3, w: f32, h: f32) -> [f32; 6] { [p.x - w / 2., p.y, p.z - w / 2., p.x + w / 2., p.y + h, p.z + w / 2.] }

#[derive(Default, Clone, Copy, Debug)]
pub struct MoveResult { pub on_ground: bool, pub hit_x: bool, pub hit_z: bool, pub hit_ceiling: bool }
/// Gerak AABB per sumbu dengan sub-langkah agar tidak menembus blok. `edge_guard` mencegah jatuh dari tepi (sneak).
pub fn move_box(w: &World, c: &Content, pos: &mut Vec3, vel: &mut Vec3, bw: f32, bh: f32, dt: f32, edge_guard: bool) -> MoveResult {
    let mut r = MoveResult::default(); let steps = ((vel.length() * dt) / 0.25).ceil().max(1.0) as i32; let sdt = dt / steps as f32;
    for _ in 0..steps {
        for axis in [1usize, 0, 2] {
            let d = vel[axis] * sdt; if d == 0.0 { continue; }
            let was_ground = r.on_ground || { let mut p = *pos; p.y -= 0.05; w.collides(c, &aabb_at(p, bw, bh)) };
            let mut np = *pos; np[axis] += d;
            if w.collides(c, &aabb_at(np, bw, bh)) {
                match axis { 1 => { if d < 0.0 { r.on_ground = true; } else { r.hit_ceiling = true; } } 0 => r.hit_x = true, _ => r.hit_z = true }
                vel[axis] = 0.0;
                // dorong rapat ke blok
                let mut lo = 0.0f32; let mut hi = d.abs(); for _ in 0..8 { let mid = (lo + hi) / 2.; let mut t = *pos; t[axis] += mid * d.signum(); if w.collides(c, &aabb_at(t, bw, bh)) { hi = mid; } else { lo = mid; } }
                pos[axis] += lo * d.signum();
            } else {
                if edge_guard && axis != 1 && was_ground { let mut t = np; t.y -= 0.6; if !w.collides(c, &aabb_at(t, bw, bh)) { vel[axis] = 0.0; continue; } }
                *pos = np;
            }
        }
    }
    if !r.on_ground { let mut p = *pos; p.y -= 0.02; if w.collides(c, &aabb_at(p, bw, bh)) && vel.y <= 0.0 { r.on_ground = true; } }
    r
}
pub fn in_fluid(w: &World, c: &Content, p: Vec3) -> bool { c.b(w.get(p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32)).render == Render::Fluid }
