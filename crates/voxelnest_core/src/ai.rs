//! AI mob adaptif (PRD §3.5, §7, §8), villager, spawn & populate.
use crate::content::*;
use crate::game::*;
use crate::mob::*;
use crate::noise::*;
use crate::player::*;
use crate::world::*;
use crate::worldgen::Gen;
use glam::{IVec3, Vec3};
use std::f32::consts::{PI, TAU};

fn hv(v: Vec3) -> Vec3 { Vec3::new(v.x, 0.0, v.z) }
fn turn(cur: f32, tgt: f32, rate: f32) -> f32 { let mut d = (tgt - cur + PI).rem_euclid(TAU) - PI; d = d.clamp(-rate, rate); cur + d }

impl Game {
    pub fn spawn_mob(&mut self, kind: usize, pos: Vec3, group: u32) -> u32 { let id = self.next_id; self.next_id += 1; let m = Mob::new(id, kind, &self.c, pos, group); self.mobs.push(m); id }
    fn los(&self, a: Vec3, b: Vec3) -> bool { let d = b - a; let l = d.length(); if l < 0.01 { return true; } self.world.raycast(&self.c, a, d, l).is_none() }

    pub fn update_mobs(&mut self, dt: f32) {
        let c = self.c.clone(); let pp = self.player.pos; let mut i = 0;
        while i < self.mobs.len() {
            let mut m = std::mem::replace(&mut self.mobs[i], Mob::new(0, 0, &c, Vec3::ZERO, 0)); let d = &c.mobs[m.kind];
            let dist3 = m.pos.distance(pp); let mut remove = dist3 > c.config.despawn_distance;
            if m.st == St::Dead { m.death_t += dt; m.clip = Clip::Death; if m.death_t > 1.8 { remove = true; } }
            else if self.world.loaded(m.pos.x.floor() as i32, m.pos.z.floor() as i32) {
                m.attack_cd = (m.attack_cd - dt).max(0.0); m.hurt_t = (m.hurt_t - dt).max(0.0); m.aggro = (m.aggro - dt).max(0.0); m.sheared = (m.sheared - dt).max(0.0); m.idle_snd -= dt; m.clip_t += dt;
                if d.json.night_only && !self.is_night() && self.daylight() > 0.8 && self.world.sky_exposed(m.pos.x.floor() as i32, m.pos.y.floor() as i32, m.pos.z.floor() as i32, &c) { m.extra += dt; if m.extra > 20.0 { remove = true; } }
                if m.idle_snd <= 0.0 { m.idle_snd = self.rng.range(6.0, 16.0); if dist3 < 22.0 { let n = format!("{}_idle", d.json.sound); self.events.push(Ev::Sound(n, m.pos, 1.0)); } }
                if m.tame { if let Some(p) = &d.json.produces { m.prod_t += dt; if m.prod_t >= p.every { m.prod_t = 0.0; let it = d.produce_item.unwrap(); if !p.shear { self.spawn_drop(m.pos + Vec3::Y * 0.3, it, 1); } } } }
                m.los_t -= dt; if m.los_t <= 0.0 { m.los_t = 0.3; m.los = dist3 < 40.0 && self.los(m.pos + Vec3::Y * 0.8, self.player.eye()); }
                let (goal, speed) = self.think(&mut m, dt); self.mob_move(&mut m, goal, speed, dt);
            }
            if remove { self.mobs.swap_remove(i); continue; }
            self.mobs[i] = m; i += 1;
        }
    }

    fn mob_move(&mut self, m: &mut Mob, goal: Option<Vec3>, speed: f32, dt: f32) {
        let c = self.c.clone(); let d = &c.mobs[m.kind].json; let (w, h) = ((d.hitbox[0] + d.hitbox[2]) * 0.5, d.hitbox[1]); let w = w.clamp(0.3, 0.8);
        let flying = d.can_fly && m.st != St::Hang; let dead = m.st == St::Dead;
        let mut want = Vec3::ZERO;
        if let (Some(g), false) = (goal, dead) { let dir = if flying { g - m.pos } else { hv(g - m.pos) }; let l = dir.length(); if l > 0.15 { want = dir / l * speed; } }
        if !flying && !dead && m.ai != Ai::Bouncer { want = self.steer(m, want, w, h, dt); }
        if want.length() > 0.01 { m.yaw = turn(m.yaw, want.x.atan2(want.z), 7.0 * dt); }
        let k = (if m.on_ground || flying { 10.0 } else { 2.0 } * dt).min(1.0); m.vel.x += (want.x - m.vel.x) * k; m.vel.z += (want.z - m.vel.z) * k;
        let wet = in_fluid(&self.world, &c, m.pos + Vec3::Y * h * 0.4);
        if flying { m.vel.y += (want.y - m.vel.y) * k; if m.st == St::Idle || m.st == St::Fly && goal.is_none() { m.vel.y += (m.phase + self.elapsed).sin() * 0.3 * dt; } }
        else if wet { let aqua = m.ai == Ai::Aquatic; m.vel.y += ((if aqua { 0.6 } else { 2.2 }) - m.vel.y) * (3.0 * dt).min(1.0); if aqua { let top = (m.pos.y + h * 0.4).floor() + 0.875 - h * 0.45; m.vel.y = (top - m.pos.y) * 4.0; } }
        else { m.vel.y -= c.config.gravity * dt; }
        if m.on_ground && !dead && speed > 0.0 && want.length() > 0.1 && m.ai != Ai::Bouncer {
            let f = hv(want).normalize_or_zero(); let ahead = m.pos + f * (w / 2.0 + 0.35); let (ax, ay, az) = (ahead.x.floor() as i32, m.pos.y.floor() as i32, ahead.z.floor() as i32);
            if c.b(self.world.get(ax, ay, az)).json.solid && !c.b(self.world.get(ax, ay + 1, az)).json.solid && !c.b(self.world.get(ax, ay + 2, az)).json.solid { m.vel.y = 7.4; m.on_ground = false; } }
        let mut pos = m.pos; let mut vel = m.vel; let r = move_box(&self.world, &c, &mut pos, &mut vel, w, h, dt, false);
        m.pos = pos; m.vel = vel; m.on_ground = r.on_ground;
        if (r.hit_x || r.hit_z) && !dead { m.extra = 0.0; m.fails = m.fails.saturating_add(0); if goal.is_some() && m.path.is_empty() { m.timer = m.timer.min(0.3); } }
        let sp = hv(m.vel).length();
        if m.st != St::Dead { m.clip = match m.st { St::Attack => Clip::Attack, St::Eat => Clip::Eat, St::Sleep | St::Hide => Clip::Sleep, St::Hang => Clip::Sleep, _ => if flying { Clip::Fly } else if sp > d.walk_speed * 1.4 + 0.2 { Clip::Run } else if sp > 0.25 { Clip::Walk } else { Clip::Idle } }; }
        if m.pos.y < -10.0 { m.hp = 0.0; m.st = St::Dead; }
    }


    /// Apakah mob bisa melangkah ke arah `dir`? (kaki+kepala kosong, atau bisa naik 1 blok, tidak ada jurang dalam)
    fn passable(&self, c: &Content, pos: Vec3, dir: Vec3, w: f32, h: f32) -> bool {
        let f = hv(dir).normalize_or_zero(); if f == Vec3::ZERO { return true; }
        let hh = (h.ceil() as i32).max(1); let y = pos.y.floor() as i32;
        for dist in [w * 0.5 + 0.3, w * 0.5 + 0.8] {
            let a = pos + f * dist; let (x, z) = (a.x.floor() as i32, a.z.floor() as i32);
            let solid = |yy: i32| { let d = c.b(self.world.get(x, yy, z)); d.json.solid && d.render != Render::Cross && d.render != Render::Ladder };
            let mut free = true; for k in 0..hh { if solid(y + k) { free = false; break; } }
            if free { let mut drop = 0; while drop < 4 && !solid(y - 1 - drop) { drop += 1; } if drop >= 4 { return false; } continue; }
            let mut step = true; for k in 1..=hh { if solid(y + k) { step = false; break; } }
            if !step { return false; }
        }
        true
    }
    /// Steering lokal: hindari rintangan & jurang, deteksi macet, cari arah bersih, reset tujuan bila buntu.
    fn steer(&mut self, m: &mut Mob, want: Vec3, w: f32, h: f32, dt: f32) -> Vec3 {
        let spd = want.length();
        if spd < 0.01 { m.stuck_n = 0; m.detour_t = 0.0; m.chk_t = 0.0; m.chk_pos = m.pos; return want; }
        let c = self.c.clone();
        m.chk_t += dt;
        if m.chk_t >= 0.5 { let moved = hv(m.pos - m.chk_pos).length(); let exp = spd * 0.5; if m.on_ground && moved < exp * 0.2 { m.stuck_n = m.stuck_n.saturating_add(1); } else if moved > exp * 0.5 { m.stuck_n = 0; } m.chk_t = 0.0; m.chk_pos = m.pos; }
        if m.detour_t > 0.0 { m.detour_t -= dt; if m.detour_t > 0.0 { return m.detour_dir * spd; } }
        let dir = hv(want).normalize_or_zero(); if dir == Vec3::ZERO { return want; }
        if self.passable(&c, m.pos, dir, w, h) && m.stuck_n == 0 { return want; }
        let side = if (m.id + m.stuck_n as u32) % 2 == 0 { 1.0f32 } else { -1.0 };
        for ang in [0.8f32, 1.57, 2.3, 3.14] { for sg in [side, -side] {
            let a = ang * sg; let (sn, cs) = a.sin_cos(); let d = Vec3::new(dir.x * cs - dir.z * sn, 0.0, dir.x * sn + dir.z * cs);
            if self.passable(&c, m.pos, d, w, h) { m.detour_dir = d; m.detour_t = 0.7 + 0.25 * (m.stuck_n.min(4) as f32); return d * spd; } } }
        // buntu total: lupakan tujuan lama agar otak memilih tujuan baru
        m.target = None; m.path.clear(); m.timer = 0.0; m.stuck_n = 1;
        if matches!(m.st, St::Wander | St::Chase | St::Flee | St::Retreat) && m.ai != Ai::Territorial { m.st = St::Idle; }
        Vec3::ZERO
    }

    // arah menjauh dari titik ancaman
    fn away(&mut self, m: &Mob, from: Vec3, dist: f32) -> Vec3 { let mut a = hv(m.pos - from).normalize_or_zero(); if a == Vec3::ZERO { a = Vec3::X; } let j = self.rng.range(-0.5, 0.5); let (s, co) = j.sin_cos(); let a = Vec3::new(a.x * co - a.z * s, 0.0, a.x * s + a.z * co); m.pos + a * dist }
    fn pick_wander(&mut self, m: &Mob, center: Vec3, r: f32) -> Vec3 { let a = self.rng.range(0.0, TAU); let d = self.rng.range(2.0, r); center + Vec3::new(a.cos() * d, 0.0, a.sin() * d) }
    fn leader_pos(&self, m: &Mob) -> Option<Vec3> { self.mobs.iter().filter(|o| o.kind == m.kind && o.group == m.group && o.id != m.id && o.st != St::Dead && o.id != 0).min_by_key(|o| o.id).map(|o| o.pos) }
    fn path_goal(&mut self, m: &mut Mob, target: Vec3, dt: f32) -> Vec3 {
        m.path_t -= dt;
        if m.path_t <= 0.0 || m.path.is_empty() { m.path_t = 0.9; let s = m.pos.floor().as_ivec3(); let g = target.floor().as_ivec3(); if s.distance_squared(g) < 400 { m.path = find_path(&self.world, &self.c, s, g, 350); if m.path.len() > 1 { m.path.remove(0); } } }
        while let Some(&n) = m.path.first() { if hv(n.as_vec3() + Vec3::splat(0.5) - m.pos).length() < 0.55 && (n.y as f32 - m.pos.y).abs() < 1.2 { m.path.remove(0); } else { break; } }
        match m.path.first() { Some(&n) => n.as_vec3() + Vec3::new(0.5, 0.0, 0.5), None => target }
    }
    /// siklus tenang Idle/Wander/Eat umum.
    fn calm(&mut self, m: &mut Mob, dt: f32, center: Vec3, r: f32, eat: bool) -> (Option<Vec3>, f32) {
        let spd = self.c.mobs[m.kind].json.walk_speed; m.timer -= dt;
        if m.timer <= 0.0 { let roll = self.rng.f(); if roll < 0.45 { m.st = St::Wander; m.target = Some(self.pick_wander(m, center, r)); m.timer = self.rng.range(3.0, 7.0); } else if roll < 0.75 && eat { m.st = St::Eat; m.target = None; m.timer = self.rng.range(2.5, 4.5); } else { m.st = St::Idle; m.target = None; m.timer = self.rng.range(2.0, 5.0); } }
        match m.st { St::Wander => { if let Some(t) = m.target { if hv(t - m.pos).length() < 0.6 { m.st = St::Idle; m.timer = 1.0; } } (m.target, spd) } _ => (None, 0.0) }
    }

    fn mob_attack(&mut self, m: &mut Mob, cd: f32) -> bool {
        let c = self.c.clone(); let d = &c.mobs[m.kind].json; let pc = self.player.pos + Vec3::Y; let dist = (m.pos + Vec3::Y * d.hitbox[1] * 0.5).distance(pc);
        if m.attack_cd <= 0.0 && dist < d.attack_range + 0.5 { m.attack_cd = cd; m.st = St::Attack; m.timer = 0.6; self.hurt_player(d.damage, Some(m.pos), "mob"); if d.sound == "slime" { m.vel.y = 3.0; } true } else { false }
    }

    fn think(&mut self, m: &mut Mob, dt: f32) -> (Option<Vec3>, f32) {
        let c = self.c.clone(); let d = &c.mobs[m.kind]; let j = &d.json; let pp = self.player.pos; let dvec = hv(pp - m.pos); let dist = dvec.length(); let dist3 = (pp + Vec3::Y - m.pos - Vec3::Y * j.hitbox[1] * 0.5).length();
        let alive_p = !self.player.dead; let creative = self.mode == Mode::Creative; let sneak = self.player.sneaking; let spr = self.player.sprinting;
        let fear = self.fear[m.kind]; let wary = self.wary[m.kind]; let night = self.is_night();
        let see = |m: &Mob, r: f32| alive_p && dist < r && (m.los || dist < 3.0);
        let holds_lure = d.lure.map_or(false, |l| self.player.inv.held().map_or(false, |s| s.item == l));
        let lured = alive_p && dist < 14.0 && fear < 0.7 && dist > 2.4 && (holds_lure || (self.lure_t > 0.0 && self.lure_pos.distance(pp) < 20.0 && j.category != "hostile" && j.ai != "hanger"));
        // pengamatan perubahan: ketakutan naik bila pemain terus mendekat cepat
        match m.ai {
            Ai::Skittish | Ai::Flock | Ai::Follow | Ai::Hider => {
                let base = match m.ai { Ai::Skittish => j.detect_range, Ai::Flock => 5.0, Ai::Follow => 4.5, _ => j.detect_range };
                let thr = base * (1.0 + 0.55 * fear) * if sneak { 0.5 } else if spr { 1.35 } else { 1.0 };
                let threat = see(m, thr) && !creative_safe(&c, m);
                if (threat || m.aggro > 0.0) && m.st != St::Flee && m.st != St::Hide { if m.ai == Ai::Hider && !m.tame {
                        // cari semak/tempat bersembunyi terdekat
                        m.st = St::Hide; m.timer = self.rng.range(3.5, 6.0); m.target = self.find_cover(m); } else { m.st = St::Flee; m.timer = 3.0 + fear * 2.0; }
                    if dist < 6.0 && alive_p { self.fear[m.kind] = (fear + 0.05).min(1.5); }
                    for o in self.mobs.iter_mut() { if o.kind == m.kind && o.group == m.group && o.id != m.id && o.pos.distance(m.pos) < 12.0 && o.st != St::Flee && o.st != St::Dead { o.st = St::Flee; o.timer = 3.0; } } }
                if m.st == St::Flee { m.timer -= dt; let g = self.away(m, pp, 9.0); if m.timer <= 0.0 && !threat { m.st = St::Idle; m.timer = 2.0; } return (Some(g), j.run_speed * (1.0 + 0.2 * fear)); }
                if m.st == St::Hide { m.timer -= dt; if let Some(t) = m.target { if hv(t - m.pos).length() > 0.6 { return (Some(t), j.run_speed); } } if m.timer <= 0.0 { m.st = St::Idle; m.timer = 2.0; } return (None, 0.0); }
                if lured { m.st = St::Wander; return (Some(pp), j.walk_speed * 1.2); }
                let (center, r) = match m.ai { Ai::Follow | Ai::Flock | Ai::Skittish => { match self.leader_pos(m) { Some(l) if l.distance(m.pos) > 4.0 => { m.st = St::Wander; return (Some(l), j.walk_speed); } Some(l) => (l, 5.0), None => (m.home, 8.0) } } _ => (m.home, 8.0) };
                self.calm(m, dt, center, r, true)
            }
            Ai::Aquatic => {
                let thr = 5.0 * if sneak { 0.5 } else { 1.0 }; let wet = in_fluid(&self.world, &c, m.pos + Vec3::Y * 0.3);
                if see(m, thr) { m.st = St::Flee; m.timer = 2.0; } if m.st == St::Flee { m.timer -= dt; if m.timer <= 0.0 { m.st = St::Idle; } return (Some(self.away(m, pp, 6.0)), j.run_speed); }
                if !wet && m.on_ground { if let Some(w) = self.find_water(m) { m.st = St::Wander; return (Some(w), j.walk_speed); } }
                if lured { return (Some(pp), j.walk_speed); }
                let r = self.calm(m, dt, m.home, 6.0, true); if m.st == St::Eat && wet { m.st = St::Eat; } r
            }
            Ai::Territorial => {
                let home_d = hv(m.home - m.pos).length(); let near_home = hv(pp - m.home).length();
                let aggr_r = 4.0 + 5.0 * wary + if m.aggro > 0.0 { 6.0 } else { 0.0 }; let territory = 13.0;
                if alive_p && !creative_safe(&c, m) && m.st != St::Chase && m.st != St::Warn && m.st != St::Attack && near_home < territory && dist < aggr_r + 4.0 && (m.los || dist < 4.0) && !sneak {
                    m.st = St::Warn; m.timer = 1.6; self.events.push(Ev::Sound("bear_roar".into(), m.pos, 1.0)); self.wary[m.kind] = (wary + 0.08).min(2.0); }
                match m.st {
                    St::Warn => { m.timer -= dt; m.yaw = turn(m.yaw, dvec.x.atan2(dvec.z), 6.0 * dt); if dist > aggr_r + 6.0 || !alive_p { m.st = St::Idle; m.timer = 2.0; } else if m.timer <= 0.0 { if dist < aggr_r + 1.5 || m.aggro > 0.0 { m.st = St::Chase; m.timer = 10.0; } else { m.st = St::Idle; m.timer = 3.0; } } (None, 0.0) }
                    St::Chase | St::Attack => { m.timer -= dt; let away_home = hv(pp - m.home).length() > territory + 8.0 || dist > 22.0 || !alive_p || m.timer <= 0.0 && dist > 6.0;
                        if away_home || (m.hp < j.health * 0.25 && wary < 1.0) { m.st = St::Retreat; m.timer = 4.0; return (Some(m.home), j.walk_speed * 1.4); }
                        if self.mob_attack(m, 1.5) { return (None, 0.0); } if m.st == St::Attack { m.timer -= dt; if m.timer > 0.0 { return (None, 0.0); } m.st = St::Chase; }
                        let g = self.path_goal(m, pp, dt); (Some(g), j.run_speed) }
                    St::Retreat => { m.timer -= dt; if home_d < 3.0 || m.timer <= 0.0 { m.st = St::Idle; m.timer = 3.0; m.path.clear(); } (Some(m.home), j.walk_speed * 1.4) }
                    _ => { if lured && wary < 0.8 { return (Some(pp), j.walk_speed); } self.calm(m, dt, m.home, territory * 0.6, true) } }
            }
            Ai::Pack => {
                let alerted = self.pack_alert > 0.0 || m.aggro > 0.0; let lead = self.leader_pos(m); let alone = lead.is_none(); let weak = m.hp < j.health * 0.4;
                let low_player = alive_p && self.player.health < 7.0 && night && dist < 16.0 && !creative;
                if alerted && alive_p && !weak && !(alone && m.aggro <= 0.0) { m.st = St::Chase; } else if weak && m.st == St::Chase { m.st = St::Retreat; m.timer = 5.0; }
                match m.st {
                    St::Chase | St::Attack => { if dist > 26.0 || (!alerted && !low_player) { m.st = St::Idle; return (None, 0.0); } if self.mob_attack(m, 1.2) { return (None, 0.0); } if m.st == St::Attack { m.timer -= dt; if m.timer > 0.0 { return (None, 0.0); } m.st = St::Chase; }
                        // koordinasi: serigala mengapit dari sisi berbeda
                        let ang = (m.id % 3) as f32 * 2.1 - 2.1; let off = Vec3::new(ang.cos(), 0.0, ang.sin()) * if dist > 5.0 { 3.0 } else { 0.0 }; let g = self.path_goal(m, pp + off, dt); (Some(g), j.run_speed) }
                    St::Retreat => { m.timer -= dt; if m.timer <= 0.0 { m.st = St::Idle; } (Some(self.away(m, pp, 10.0)), j.run_speed) }
                    _ => { // mengamati dari jarak
                        if see(m, 16.0) && !creative_safe(&c, m) { let ring = 9.0 + (m.id % 4) as f32; if dist < ring - 2.5 { return (Some(self.away(m, pp, 4.0)), j.walk_speed); } if dist > ring + 3.0 && m.timer < 0.0 { m.st = St::Wander; return (Some(pp - dvec.normalize_or_zero() * ring), j.walk_speed); } }
                        match lead { Some(l) if l.distance(m.pos) > 5.0 => { m.st = St::Wander; (Some(l), j.walk_speed * 1.2) } Some(l) => self.calm(m, dt, l, 5.0, true), None => self.calm(m, dt, m.home, 10.0, true) } } }
            }
            Ai::Pollinator => {
                if m.aggro > 0.0 && alive_p { if self.mob_attack(m, 1.0) { return (None, 0.0); } if m.st == St::Attack { m.timer -= dt; if m.timer > 0.0 { return (None, 0.0); } } m.st = St::Chase; return (Some(pp + Vec3::Y), j.run_speed); }
                m.timer -= dt; if m.timer <= 0.0 || m.target.is_none() { m.timer = self.rng.range(2.0, 4.0); m.target = Some(self.find_flower(m)); m.st = St::Fly; } let t = m.target.unwrap(); if m.pos.distance(t) < 0.7 { m.st = St::Eat; return (None, 0.0); } m.st = St::Fly; (Some(t), j.walk_speed)
            }
            Ai::Hanger => {
                let ceil = self.find_ceiling(m); let light_near = self.light_level(pp + Vec3::Y) > 11.0 && dist < 8.0 && false; let _ = light_near;
                let disturbed = (see(m, 5.0) && !sneak) || m.aggro > 0.0 || self.torch_near(m.pos, 4);
                if m.st == St::Hang { if disturbed { m.st = St::Fly; m.timer = self.rng.range(5.0, 8.0); } else if let Some(ct) = ceil { m.pos.y = ct.y; m.vel = Vec3::ZERO; return (None, 0.0); } else { m.st = St::Fly; } }
                if m.aggro > 0.0 && alive_p && dist < 12.0 { if self.mob_attack(m, 1.2) { return (None, 0.0); } return (Some(pp + Vec3::Y * 1.2), j.run_speed); }
                m.st = St::Fly; m.timer -= dt; if m.timer <= 0.0 && !disturbed { if let Some(ct) = ceil { if m.pos.distance(ct) < 0.6 { m.st = St::Hang; m.pos.y = ct.y; return (None, 0.0); } return (Some(ct), j.walk_speed); } }
                if m.target.is_none() || m.pos.distance(m.target.unwrap()) < 1.0 || self.rng.chance(0.01) { let a = self.rng.range(0.0, TAU); m.target = Some(m.home + Vec3::new(a.cos() * 5.0, self.rng.range(-2.0, 2.0), a.sin() * 5.0)); } (m.target, j.run_speed * 0.8)
            }
            Ai::Shell => {
                if see(m, 4.5) || m.aggro > 0.0 { m.st = St::Hide; m.timer = 5.0; } if m.st == St::Hide { m.timer -= dt; if m.timer <= 0.0 && !see(m, 4.5) { m.st = St::Idle; m.timer = 2.0; } return (None, 0.0); }
                self.calm(m, dt, m.home, 6.0, true)
            }
            Ai::Persistent => {
                let lit = self.light_level(m.pos + Vec3::Y) >= j.light_fear as f32 && self.light_level(m.pos + Vec3::Y) > 5.0 + self.daylight() * 6.0 && !self.world.sky_exposed(m.pos.x as i32, m.pos.y as i32, m.pos.z as i32, &c) || self.torch_near(m.pos, 5);
                let det = if night { j.detect_range } else { 6.0 }; let spd = j.walk_speed * if night { 1.0 } else { 0.5 };
                if see(m, det) && !creative_safe(&c, m) { m.target = Some(pp); m.st = St::Chase; m.timer = 8.0; }
                match m.st {
                    St::Chase | St::Attack => { if !see(m, det * 1.4) { m.timer -= dt; } if lit && m.st == St::Chase { return (Some(self.away(m, m.target.unwrap_or(pp), 3.0)), spd * 0.4); } // ragu pada cahaya kuat
                        if self.mob_attack(m, 1.6) { return (None, 0.0); } if m.st == St::Attack { m.timer -= dt; if m.timer > 0.0 { return (None, 0.0); } m.st = St::Chase; }
                        if see(m, det * 1.4) { m.target = Some(pp); } let tgt = m.target.unwrap_or(pp); if m.timer <= 0.0 && hv(tgt - m.pos).length() < 1.5 { m.st = St::Search; m.timer = 6.0; return (None, 0.0); }
                        if m.timer <= -6.0 { m.st = St::Idle; }
                        let g = self.path_goal(m, tgt, dt); (Some(g), spd * 1.1) }
                    St::Search => { m.timer -= dt; if m.timer <= 0.0 { m.st = St::Idle; m.timer = 2.0; } if m.target.is_none() || self.rng.chance(0.02) { let t = m.target.unwrap_or(m.pos); m.target = Some(self.pick_wander(m, t, 4.0)); } (m.target, spd * 0.7) }
                    _ => self.calm(m, dt, m.home, 10.0, false) }
            }
            Ai::Skirmisher => {
                let det = j.detect_range; let open = self.world.sky_exposed(m.pos.x as i32, m.pos.y as i32, m.pos.z as i32, &c) && self.daylight() > 0.5;
                if see(m, det) && !creative_safe(&c, m) && !(open && m.hp < j.health) { if m.st != St::Chase && m.st != St::Retreat && m.st != St::Attack { m.st = St::Chase; m.timer = 6.0; } }
                match m.st {
                    St::Chase => { m.timer -= dt; if dist > det * 1.5 || m.timer <= 0.0 { m.st = St::Idle; m.timer = 2.0; m.fails = m.fails.saturating_add(1); return (None, 0.0); }
                        if self.mob_attack(m, 1.0) { m.st = St::Retreat; m.timer = 1.4; return (None, 0.0); }
                        // gagal berulang -> ubah pola: dekati dari samping
                        let flank = if m.fails > 1 { let a: f32 = if m.id % 2 == 0 { 1.2 } else { -1.2 }; let r = dvec.normalize_or_zero(); Vec3::new(r.x * a.cos() - r.z * a.sin(), 0.0, r.x * a.sin() + r.z * a.cos()) * 2.5 } else { Vec3::ZERO };
                        let g = self.path_goal(m, pp + flank, dt); (Some(g), j.run_speed) }
                    St::Attack => { m.timer -= dt; if m.timer <= 0.0 { m.st = St::Retreat; m.timer = 1.4; } (None, 0.0) }
                    St::Retreat => { m.timer -= dt; if m.timer <= 0.0 { m.st = if dist < det { St::Chase } else { St::Idle }; m.timer = 5.0; m.fails = 0; } (Some(self.away(m, pp, 6.0)), j.run_speed) }
                    _ => { if open { if let Some(cv) = self.find_cover(m) { return (Some(cv), j.walk_speed); } } self.calm(m, dt, m.home, 6.0, false) } }
            }
            Ai::Ranged => {
                let det = j.attack_range; let in_det = see(m, det) && !creative_safe(&c, m);
                if in_det { m.timer -= dt; if dist < 5.5 { m.st = St::Retreat; return (Some(self.away(m, pp, 7.0)), j.run_speed * 0.9); }
                    if m.los && dist < det && m.attack_cd <= 0.0 && self.los(m.pos + Vec3::Y * 1.3, self.player.eye()) { m.attack_cd = 2.0; m.st = St::Shoot; m.yaw = dvec.x.atan2(dvec.z);
                        let o = m.pos + Vec3::Y * 1.3; let tgt = self.player.pos + Vec3::Y * 1.2 + Vec3::new(self.rng.range(-0.4, 0.4), self.rng.range(-0.2, 0.3), self.rng.range(-0.4, 0.4)); let dir = (tgt - o).normalize_or_zero();
                        self.arrows.push(Arrow { pos: o, vel: dir * 24.0 + Vec3::Y * (dist * 0.18), damage: j.damage, from_player: false, age: 0.0, stuck: 0.0 }); self.events.push(Ev::Sound("bow_shot".into(), o, 1.0)); return (None, 0.0); }
                    if m.st == St::Shoot { if m.attack_cd > 1.0 { return (None, 0.0); } m.st = St::Idle; }
                    if !m.los { let side = Vec3::new(-dvec.z, 0.0, dvec.x).normalize_or_zero() * if m.id % 2 == 0 { 4.0 } else { -4.0 }; m.st = St::Chase; return (Some(m.pos + side + dvec.normalize_or_zero() * 2.0), j.walk_speed * 1.2); }
                    if dist > det * 0.75 { m.st = St::Chase; return (Some(pp), j.walk_speed); } m.st = St::Idle; return (None, 0.0); }
                self.calm(m, dt, m.home, 6.0, false)
            }
            Ai::Ambusher => {
                let pl = self.light_level(pp + Vec3::Y); let ml = self.light_level(m.pos + Vec3::Y); let bright = ml >= j.light_fear as f32 || pl > 11.0 || self.player.inv.held().map_or(false, |s| c.it(s.item).json.light > 0);
                let look = self.player.look_dir(); let to_m = (m.pos - pp).normalize_or_zero(); let watched = look.dot(to_m) > 0.55 && m.los;
                if bright && see(m, j.detect_range) { // mundur ke tempat lebih gelap
                    let g = self.darker_spot(m); m.st = St::Hide; return (Some(g), j.run_speed); }
                if see(m, j.detect_range) && !creative_safe(&c, m) { m.st = St::Chase;
                    if self.mob_attack(m, 1.6) { return (None, 0.0); } if m.st == St::Attack { m.timer -= dt; if m.timer > 0.0 { return (None, 0.0); } m.st = St::Chase; }
                    if watched && dist > 3.0 { m.st = St::Hide; return (None, 0.0); } // membeku ketika diperhatikan
                    let g = self.path_goal(m, pp, dt); return (Some(g), j.walk_speed * if dist < 5.0 { 1.9 } else { 1.0 }); }
                self.calm(m, dt, m.home, 5.0, false)
            }
            Ai::Bouncer => {
                m.timer -= dt; let hot = self.near_block(m.pos, 6, &["thermal_rock", "volcanic_core"]); let active = if hot { 1.0 } else { 0.6 };
                if m.on_ground { m.vel.x *= 0.5; m.vel.z *= 0.5; if m.timer <= 0.0 { m.timer = (1.5 / active) + self.rng.range(0.0, 0.8); let tgt = if see(m, j.detect_range) && !creative_safe(&c, m) { pp } else { self.pick_wander(m, m.home, 5.0) };
                        let dir = hv(tgt - m.pos).normalize_or_zero(); m.vel = Vec3::new(dir.x * 4.4 * active, 7.4, dir.z * 4.4 * active); m.on_ground = false; m.yaw = dir.x.atan2(dir.z); m.st = St::Chase; if see(m, 2.2) { self.mob_attack(m, 1.1); } } else { m.st = St::Idle; } }
                (None, 0.0)
            }
            Ai::SoundReactive => {
                let night_ok = night || !self.world.sky_exposed(m.pos.x as i32, m.pos.y as i32, m.pos.z as i32, &c);
                if !night_ok { m.st = St::Idle; return self.calm(m, dt, m.home, 8.0, false); }
                // dengar kebisingan (tidak menembus dinding untuk visual; hanya suara)
                if m.st != St::Chase && m.st != St::Warn && m.st != St::Attack { if let Some(nz) = self.noises.iter().filter(|n| n.loud > 0.0 && n.pos.distance(m.pos) < n.loud * 1.6 && n.pos.distance(m.pos) < j.detect_range * 1.6).max_by(|a, b| a.loud.partial_cmp(&b.loud).unwrap()) { m.target = Some(nz.pos); m.st = St::Warn; m.timer = 1.8; self.events.push(Ev::Howl(m.pos)); self.events.push(Ev::Sound("howler_call".into(), m.pos, 1.0)); } }
                match m.st {
                    St::Warn => { m.timer -= dt; if let Some(t) = m.target { m.yaw = turn(m.yaw, (t.x - m.pos.x).atan2(t.z - m.pos.z), 5.0 * dt); } if m.timer <= 0.0 { m.st = St::Investigate; m.timer = 12.0; } (None, 0.0) }
                    St::Investigate | St::Chase | St::Attack => { m.timer -= dt; if see(m, 14.0) && m.los && !creative_safe(&c, m) { m.st = St::Chase; m.target = Some(pp); }
                        if m.st == St::Chase { if self.mob_attack(m, 1.8) { return (None, 0.0); } if m.st == St::Attack { m.timer -= dt; if m.timer > 0.0 { return (None, 0.0); } m.st = St::Chase; } if !m.los { m.timer -= dt * 2.0; } }
                        if m.timer <= 0.0 { m.st = St::Idle; m.timer = 2.0; m.target = None; return (None, 0.0); }
                        let Some(t) = m.target else { m.st = St::Idle; return (None, 0.0) }; if hv(t - m.pos).length() < 1.5 && m.st == St::Investigate { m.st = St::Search; m.timer = 4.0; return (None, 0.0); }
                        let g = self.path_goal(m, t, dt); (Some(g), if m.st == St::Chase { j.run_speed } else { j.walk_speed * 1.2 }) }
                    St::Search => { m.timer -= dt; if m.timer <= 0.0 { m.st = St::Idle; } (None, 0.0) }
                    _ => self.calm(m, dt, m.home, 12.0, false) }
            }
        }
    }

    // ---- util pencarian lokasi
    fn find_cover(&mut self, m: &Mob) -> Option<Vec3> {
        let (x, y, z) = (m.pos.x.floor() as i32, m.pos.y.floor() as i32, m.pos.z.floor() as i32); let mut best: Option<(i32, Vec3)> = None;
        for dz in -8..=8 { for dx in -8..=8 { for dy in -1..=1 { let id = self.world.get(x + dx, y + dy, z + dz); if id == AIR { continue; } let n = &self.c.b(id).json.id; if n.ends_with("bush") || n.ends_with("leaves") || n == "tall_grass" || n == "roots" || n == "hollow_log" || n.ends_with("mushroom") {
            let d = dx * dx + dz * dz; if d > 1 && best.map_or(true, |b| d < b.0) { best = Some((d, Vec3::new((x + dx) as f32 + 0.5, (y + dy) as f32, (z + dz) as f32 + 0.5))); } } } } }
        best.map(|b| b.1)
    }
    fn find_water(&mut self, m: &Mob) -> Option<Vec3> {
        let (x, y, z) = (m.pos.x.floor() as i32, m.pos.y.floor() as i32, m.pos.z.floor() as i32); let w = self.c.block("water"); let mut best: Option<(i32, Vec3)> = None;
        for dz in -12..=12 { for dx in -12..=12 { for dy in -3..=1 { if self.world.get(x + dx, y + dy, z + dz) == w { let d = dx * dx + dz * dz; if best.map_or(true, |b| d < b.0) { best = Some((d, Vec3::new((x + dx) as f32 + 0.5, (y + dy) as f32 + 0.8, (z + dz) as f32 + 0.5))); } } } } }
        best.map(|b| b.1)
    }
    fn find_flower(&mut self, m: &Mob) -> Vec3 {
        let (x, y, z) = (m.home.x.floor() as i32, m.home.y.floor() as i32, m.home.z.floor() as i32); let f = self.c.block("wild_flower"); let mut cands = vec![];
        for dz in -10..=10 { for dx in -10..=10 { for dy in -4..=4 { if self.world.get(x + dx, y + dy, z + dz) == f { cands.push(Vec3::new((x + dx) as f32 + 0.5, (y + dy) as f32 + 0.8, (z + dz) as f32 + 0.5)); } } } }
        if cands.is_empty() { let a = self.rng.range(0.0, TAU); return m.home + Vec3::new(a.cos() * 4.0, self.rng.range(0.5, 2.5), a.sin() * 4.0); } cands[self.rng.int(0, cands.len() as i32 - 1) as usize]
    }
    fn find_ceiling(&self, m: &Mob) -> Option<Vec3> {
        let (x, y, z) = (m.pos.x.floor() as i32, m.pos.y.floor() as i32, m.pos.z.floor() as i32);
        for dy in 0..4 { if self.c.b(self.world.get(x, y + dy, z)).opaque { return Some(Vec3::new(x as f32 + 0.5, (y + dy) as f32 - 0.4, z as f32 + 0.5)); } }
        // cari langit-langit di sekitar
        for dz in -4..=4 { for dx in -4..=4 { for dy in 0..4 { if self.c.b(self.world.get(x + dx, y + dy, z + dz)).opaque && !self.c.b(self.world.get(x + dx, y + dy - 1, z + dz)).opaque { return Some(Vec3::new((x + dx) as f32 + 0.5, (y + dy) as f32 - 0.4, (z + dz) as f32 + 0.5)); } } } } None
    }
    fn torch_near(&self, p: Vec3, r: i32) -> bool { self.near_block(p, r, &["torch", "hanging_lantern", "luminite_lamp"]) }
    fn near_block(&self, p: Vec3, r: i32, names: &[&str]) -> bool {
        let (x, y, z) = (p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32);
        for dy in -r..=r { for dz in -r..=r { for dx in -r..=r { let id = self.world.get(x + dx, y + dy, z + dz); if id != AIR && names.contains(&self.c.b(id).json.id.as_str()) { return true; } } } } false
    }
    fn darker_spot(&mut self, m: &Mob) -> Vec3 { let mut best = (self.light_level(m.pos + Vec3::Y), m.pos);
        for _ in 0..6 { let a = self.rng.range(0.0, TAU); let t = m.pos + Vec3::new(a.cos() * 4.0, 0.0, a.sin() * 4.0); let l = self.light_level(t + Vec3::Y); if l < best.0 { best = (l, t); } } best.1 }

    // ---------------------------------------------------------------- villager
    pub fn update_villagers(&mut self, dt: f32) {
        let c = self.c.clone(); let pp = self.player.pos;
        for i in 0..self.villagers.len() {
            let mut v = self.villagers[i].clone(); if !self.world.loaded(v.pos.x.floor() as i32, v.pos.z.floor() as i32) { continue; }
            v.talk_t = (v.talk_t - dt).max(0.0); v.timer -= dt; let mut goal = None;
            if v.talk_t > 0.0 { v.yaw = turn(v.yaw, (pp.x - v.pos.x).atan2(pp.z - v.pos.z), 6.0 * dt); } else {
                if v.timer <= 0.0 { let r = self.rng.f(); if r < 0.5 { let a = self.rng.range(0.0, TAU); let d = self.rng.range(1.5, 7.0); v.target = Some(v.home + Vec3::new(a.cos() * d, 0.0, a.sin() * d)); v.timer = self.rng.range(4.0, 8.0); v.st = St::Wander; v.clip = "walk".into(); }
                    else if r < 0.7 { v.target = None; v.st = St::Idle; v.clip = "work".into(); v.timer = self.rng.range(3.0, 5.0); } else { v.target = None; v.st = St::Idle; v.clip = "idle".into(); v.timer = self.rng.range(2.0, 5.0); } }
                if let Some(t) = v.target { if hv(t - v.pos).length() < 0.6 { v.target = None; v.clip = "idle".into(); } else { goal = Some(t); } } else if v.clip == "walk" { v.clip = "idle".into(); } if v.talk_t <= 0.0 && (v.clip == "talk" || v.clip == "nod" || v.clip == "shake") { v.clip = "idle".into(); } }
            let mut want = Vec3::ZERO; if let Some(g) = goal { let d = hv(g - v.pos).normalize_or_zero(); want = d * 1.1; v.yaw = turn(v.yaw, d.x.atan2(d.z), 6.0 * dt); }
            v.vel.x += (want.x - v.vel.x) * (8.0 * dt).min(1.0); v.vel.z += (want.z - v.vel.z) * (8.0 * dt).min(1.0); v.vel.y -= c.config.gravity * dt;
            if v.on_ground && want.length() > 0.1 { let f = want.normalize(); let a = v.pos + f * 0.6; if c.b(self.world.get(a.x.floor() as i32, v.pos.y.floor() as i32, a.z.floor() as i32)).json.solid && !c.b(self.world.get(a.x.floor() as i32, v.pos.y.floor() as i32 + 1, a.z.floor() as i32)).json.solid { v.vel.y = 7.0; } }
            let mut pos = v.pos; let mut vel = v.vel; let r = move_box(&self.world, &c, &mut pos, &mut vel, 0.5, 1.85, dt, false); v.pos = pos; v.vel = vel; v.on_ground = r.on_ground; self.villagers[i] = v;
        }
    }

    // ---------------------------------------------------------------- spawn
    pub fn populate(&mut self, cp: ChunkPos) {
        if !self.populated.insert(cp) { return; } let c = self.c.clone(); let gen = Gen::new(self.world.seed, &c);
        if gen.hut_chunk(cp.0, cp.1) { let (x, y, z) = gen.hut_center(cp.0, cp.1); let n = 2;
            for k in 0..n { let variant = ((hash2(self.world.seed, cp.0, cp.1) as usize) + k * 2) % c.villagers.len(); let pos = Vec3::new(x as f32 + 0.5 + k as f32 * 1.5, y as f32 + 0.2, z as f32 - 2.5); let id = self.next_id; self.next_id += 1;
                self.villagers.push(Villager { id, variant, pos, vel: Vec3::ZERO, yaw: 0.0, home: pos, st: St::Idle, timer: 1.0 + k as f32, target: None, clip: "idle".into(), talk_t: 0.0, on_ground: false }); } }
        let h = hash2(self.world.seed ^ 0x3F, cp.0, cp.1); if rnd01(h) > 0.45 { return; }
        let (x, z) = (cp.0 * CS + 8, cp.1 * CS + 8); let t = gen.terrain(x, z); if t.height <= SEA { return; } let b = &c.biomes[t.biome];
        let pass: Vec<&String> = b.mobs.iter().filter(|n| { let k = c.mob_index(n); c.mobs[k].json.category == "passive" && c.mobs[k].json.habitat.iter().all(|h| h != "water") }).collect(); if pass.is_empty() { return; }
        let kind = c.mob_index(pass[(h >> 12) as usize % pass.len()]); self.spawn_group(kind, x as f32 + 0.5, z as f32 + 0.5, true);
    }
    fn ground_at(&self, x: f32, z: f32) -> Option<f32> {
        let (xi, zi) = (x.floor() as i32, z.floor() as i32); if !self.world.loaded(xi, zi) { return None; } let y = self.world.top_solid(xi, zi, &self.c); let above = self.c.b(self.world.get(xi, y + 1, zi)); if above.render == Render::Fluid { return None; } Some(y as f32 + 1.0)
    }
    fn spawn_group(&mut self, kind: usize, x: f32, z: f32, surface: bool) {
        let c = self.c.clone(); let n = self.rng.int(1, c.mobs[kind].json.group.max(1) as i32); let gid = self.next_id;
        for _ in 0..n { let (px, pz) = (x + self.rng.range(-2.5, 2.5), z + self.rng.range(-2.5, 2.5)); if surface { if let Some(y) = self.ground_at(px, pz) { let id = c.b(self.world.get(px.floor() as i32, y as i32 - 1, pz.floor() as i32)).json.id.clone(); if id == "water" { continue; } self.spawn_mob(kind, Vec3::new(px, y + 0.05, pz), gid); } } }
    }
    pub fn spawn_tick(&mut self, dt: f32) {
        self.spawn_t += dt; if self.spawn_t < self.c.config.spawn_interval_s { return; } self.spawn_t = 0.0; let c = self.c.clone(); let pp = self.player.pos; let gen = Gen::new(self.world.seed, &c);
        let mut cnt = [0usize; 4]; for m in &self.mobs { if m.st == St::Dead { continue; } let d = &c.mobs[m.kind].json; let k = if d.ai == "hanger" { 3 } else { match d.category.as_str() { "passive" => 0, "neutral" => 1, _ => 2 } }; cnt[k] += 1; }
        let caps = [c.config.mob_caps["passive"], c.config.mob_caps["neutral"], c.config.mob_caps["hostile"], c.config.mob_caps["ambient"]];
        for _ in 0..3 {
            let a = self.rng.range(0.0, TAU); let r = self.rng.range(22.0, 46.0); let (x, z) = (pp.x + a.cos() * r, pp.z + a.sin() * r); let (xi, zi) = (x.floor() as i32, z.floor() as i32); if !self.world.loaded(xi, zi) { continue; }
            let t = gen.terrain(xi, zi); let b = &c.biomes[t.biome]; let day = self.daylight(); let night = self.is_night();
            let cave = self.rng.chance(0.45);
            if !cave {
                let Some(y) = self.ground_at(x, z) else { continue }; let pos = Vec3::new(x, y + 0.05, z); let light = self.light_level(pos + Vec3::Y);
                if night || light < 7.0 { if cnt[2] >= caps[2] { continue; }
                    let mut pool: Vec<&str> = vec![]; let bid = b.id.as_str(); if bid == "plains" || bid == "forest" { pool.push("hollow_walker"); if night { pool.push("night_howler"); pool.push("hollow_walker"); } } if bid == "forest" || bid == "desert" { pool.push("thorn_crawler"); } if bid == "mountain" { pool.push("bone_ranger"); }
                    if pool.is_empty() || light > 8.0 { continue; } let k = c.mob_index(pool[self.rng.int(0, pool.len() as i32 - 1) as usize]); if c.mobs[k].json.night_only && !night { continue; } self.spawn_group(k, x, z, true); cnt[2] += 1; }
                else if day > 0.35 && light >= 9.0 {
                    // air: bebek
                    if t.height < SEA && (b.id == "plains" || b.id == "forest") && cnt[0] < caps[0] && self.world.get(xi, SEA, zi) == c.block("water") { let k = c.mob_index("pond_duck"); self.spawn_group_water(k, x, z); cnt[0] += 1; continue; }
                    let cat_pass = self.rng.chance(0.65); let list: Vec<usize> = b.mobs.iter().map(|n| c.mob_index(n)).filter(|&k| { let d = &c.mobs[k].json; d.habitat.iter().all(|h| h != "water") && (d.category == "passive") == cat_pass && d.category != "hostile" }).collect();
                    if list.is_empty() { continue; } let k = list[self.rng.int(0, list.len() as i32 - 1) as usize]; let ci = if c.mobs[k].json.category == "passive" { 0 } else { 1 }; if cnt[ci] >= caps[ci] { continue; } if c.mobs[k].json.ai == "shell" && t.height < SEA + 2 { continue; } self.spawn_group(k, x, z, true); cnt[ci] += 1; }
            } else {
                // gua: cari ruang udara di bawah permukaan
                let y0 = self.rng.int(5, (t.height - 4).max(6).min(SEA + 10)); let mut found = None; for y in y0..(y0 + 14).min(H - 2) { if self.world.get(xi, y, zi) == AIR && self.world.get(xi, y + 1, zi) == AIR && c.b(self.world.get(xi, y - 1, zi)).opaque { found = Some(y); break; } }
                let Some(y) = found else { continue }; if self.world.sky_exposed(xi, y, zi, &c) { continue; } let pos = Vec3::new(x, y as f32 + 0.05, z); let light = self.light_level(pos + Vec3::Y); if light > 5.0 { continue; }
                let hot = y < 16 || self.near_block(pos, 6, &["thermal_rock", "volcanic_core"]); let mut pool: Vec<&str> = vec!["cave_bat", "thorn_crawler", "bone_ranger"]; if y < SEA - 4 { pool.push("cave_stalker"); pool.push("cave_stalker"); } if hot { pool.push("ember_slime"); pool.push("ember_slime"); }
                let k = c.mob_index(pool[self.rng.int(0, pool.len() as i32 - 1) as usize]); let ci = if c.mobs[k].json.ai == "hanger" { 3 } else { 2 }; if cnt[ci] >= caps[ci] { continue; }
                let gid = self.next_id; let n = self.rng.int(1, c.mobs[k].json.group.max(1) as i32); for _ in 0..n { let (jx, jz) = (self.rng.range(-1.0, 1.0), self.rng.range(-1.0, 1.0)); self.spawn_mob(k, pos + Vec3::new(jx, 0.0, jz), gid); } cnt[ci] += 1;
            }
        }
    }
    fn spawn_group_water(&mut self, kind: usize, x: f32, z: f32) { let gid = self.next_id; let n = self.rng.int(1, 4); for _ in 0..n { let (jx, jz) = (self.rng.range(-2., 2.), self.rng.range(-2., 2.)); self.spawn_mob(kind, Vec3::new(x + jx, SEA as f32 + 0.6, z + jz), gid); } }
}
fn creative_safe(_c: &Content, _m: &Mob) -> bool { false }
