//! Struktur mob, villager, pathfinding A* sederhana.
use crate::content::*;
use crate::world::*;
use glam::{IVec3, Vec3};
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ai { Skittish, Flock, Follow, Hider, Aquatic, Territorial, Pack, Pollinator, Hanger, Shell, Persistent, Skirmisher, Ranged, Ambusher, Bouncer, SoundReactive }
impl Ai {
    pub fn parse(s: &str) -> Ai { match s { "skittish" => Ai::Skittish, "flock" => Ai::Flock, "follow" => Ai::Follow, "hider" => Ai::Hider, "aquatic_flock" => Ai::Aquatic, "territorial" => Ai::Territorial, "pack" => Ai::Pack,
        "pollinator" => Ai::Pollinator, "hanger" => Ai::Hanger, "shell" => Ai::Shell, "persistent" => Ai::Persistent, "skirmisher" => Ai::Skirmisher, "ranged" => Ai::Ranged, "ambusher" => Ai::Ambusher, "bouncer" => Ai::Bouncer, _ => Ai::SoundReactive } }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum St { Idle, Wander, Eat, Flee, Warn, Chase, Attack, Sleep, Hide, Hang, Fly, Retreat, Investigate, Shoot, Search, Dead }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Clip { Idle, Walk, Run, Eat, Sleep, Death, Attack, Fly }
impl Clip { pub fn name(self) -> &'static str { match self { Clip::Idle => "idle", Clip::Walk => "walk", Clip::Run => "run", Clip::Eat => "eat", Clip::Sleep => "sleep", Clip::Death => "death", Clip::Attack => "attack", Clip::Fly => "fly" } } }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Mob {
    pub id: u32, pub kind: usize, pub pos: Vec3, pub vel: Vec3, pub yaw: f32, pub hp: f32, pub st: St, pub timer: f32, pub target: Option<Vec3>, pub home: Vec3,
    pub path: Vec<IVec3>, pub path_t: f32, pub clip: Clip, pub attack_cd: f32, pub tame: bool, pub prod_t: f32, pub group: u32, pub hurt_t: f32, pub aggro: f32, pub los: bool, pub los_t: f32,
    pub fails: u8, pub phase: f32, pub death_t: f32, pub sheared: f32, pub idle_snd: f32, pub on_ground: bool, pub ai: Ai, pub extra: f32, pub clip_t: f32,
    #[serde(default)] pub chk_t: f32, #[serde(default)] pub chk_pos: Vec3, #[serde(default)] pub stuck_n: u8, #[serde(default)] pub detour_t: f32, #[serde(default)] pub detour_dir: Vec3,
}
impl Mob {
    pub fn new(id: u32, kind: usize, c: &Content, pos: Vec3, group: u32) -> Mob {
        let d = &c.mobs[kind].json;
        Mob { id, kind, pos, vel: Vec3::ZERO, yaw: (id as f32 * 1.7) % 6.28, hp: d.health, st: St::Idle, timer: 1.0 + (id % 5) as f32, target: None, home: pos, path: vec![], path_t: 0.0, clip: Clip::Idle, attack_cd: 0.0, tame: false,
            prod_t: 0.0, group, hurt_t: 0.0, aggro: 0.0, los: false, los_t: 0.0, fails: 0, phase: (id % 7) as f32, death_t: 0.0, sheared: 0.0, idle_snd: 5.0 + (id % 9) as f32, on_ground: false, ai: Ai::parse(&d.ai), extra: 0.0, clip_t: 0.0, chk_t: 0.0, chk_pos: pos, stuck_n: 0, detour_t: 0.0, detour_dir: Vec3::ZERO }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Villager { pub id: u32, pub variant: usize, pub pos: Vec3, pub vel: Vec3, pub yaw: f32, pub home: Vec3, pub st: St, pub timer: f32, pub target: Option<Vec3>, pub clip: String, pub talk_t: f32, pub on_ground: bool }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DropItem { pub pos: Vec3, pub vel: Vec3, pub item: ItemId, pub count: u16, pub dur: u16, pub age: f32, pub delay: f32 }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Arrow { pub pos: Vec3, pub vel: Vec3, pub damage: f32, pub from_player: bool, pub age: f32, pub stuck: f32 }

fn walkable(w: &World, c: &Content, p: IVec3) -> bool {
    let solid = |q: IVec3| { let d = c.b(w.get(q.x, q.y, q.z)); d.json.solid && d.render != Render::Cross && d.render != Render::Ladder };
    !solid(p) && !solid(p + IVec3::Y) && (solid(p - IVec3::Y) || c.b(w.get(p.x, p.y - 1, p.z)).render == Render::Fluid)
}
/// A* terbatas (maks `max` simpul). Jalur berisi sel kaki yang dilalui.
pub fn find_path(w: &World, c: &Content, start: IVec3, goal: IVec3, max: usize) -> Vec<IVec3> {
    let h = |a: IVec3| ((a.x - goal.x).abs() + (a.y - goal.y).abs() + (a.z - goal.z).abs()) as i32;
    let mut open = BinaryHeap::new(); let mut g: HashMap<IVec3, i32> = HashMap::new(); let mut from: HashMap<IVec3, IVec3> = HashMap::new();
    open.push(Reverse((h(start), 0, start.to_array()))); g.insert(start, 0); let mut best = start; let mut n = 0;
    while let Some(Reverse((_, gc, a))) = open.pop() {
        let cur = IVec3::from_array(a); if gc > *g.get(&cur).unwrap_or(&i32::MAX) { continue; }
        if h(cur) < h(best) { best = cur; } if cur == goal || (cur.x == goal.x && cur.z == goal.z && (cur.y - goal.y).abs() <= 1) { best = cur; break; }
        n += 1; if n > max { break; }
        for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] { for dy in [0, 1, -1, -2, -3] {
            let nb = cur + IVec3::new(dx, dy, dz);
            if dy == 1 && c.b(w.get(cur.x, cur.y + 2, cur.z)).json.solid { continue; }
            if !walkable(w, c, nb) { continue; }
            let ng = gc + 1 + (dy != 0) as i32; if ng < *g.get(&nb).unwrap_or(&i32::MAX) { g.insert(nb, ng); from.insert(nb, cur); open.push(Reverse((ng + h(nb), ng, nb.to_array()))); }
            break;
        } }
    }
    let mut path = vec![best]; let mut cur = best; while let Some(&p) = from.get(&cur) { path.push(p); cur = p; if path.len() > 400 { break; } } path.reverse(); path
}
