//! Render entitas: mob/villager/pemain (GLB + animasi), drop, panah, partikel, langit, outline & retak blok, kamera.
use crate::ui::MainCam;
use crate::*;
use bevy::animation::{AnimationPlayer, AnimationTarget};
use bevy::gltf::{Gltf, GltfAssetLabel};
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use std::time::Duration;
use voxelnest_core::mob::St;

#[derive(Component)] pub struct SunLight;
#[derive(Component)] pub struct GameEntity;
#[derive(Component)] struct MobView(u32);
#[derive(Component)] struct VillagerView(u32);
#[derive(Component)] struct PlayerView;
#[derive(Component)] struct SkyBody(bool);
#[derive(Component)] struct CrackView;
#[derive(Component)] struct Particle { vel: Vec3, life: f32 }
#[derive(Component)] struct DropView(usize);
#[derive(Component)] struct ArrowView(usize);
#[derive(Component, Default)] struct AnimCtl { path: String, clip: String, player: Option<Entity>, bound: bool, applied: String }

#[derive(Resource, Default)]
pub struct Views { mobs: HashMap<u32, Entity>, villagers: HashMap<u32, Entity>, player: Option<Entity>, gltf: HashMap<String, Handle<Gltf>>, graphs: HashMap<String, (Handle<AnimationGraph>, HashMap<String, AnimationNodeIndex>)>, drop_meshes: HashMap<u16, Handle<Mesh>>, drops: Vec<Entity>, arrows: Vec<Entity>,
    drop_mat: Option<Handle<StandardMaterial>>, part_mats: HashMap<String, Handle<StandardMaterial>>, crack: Vec<Handle<Mesh>>, crack_ent: Option<Entity>, sun: Option<Entity>, moon: Option<Entity>, cube: Option<Handle<Mesh>>, arrow_mesh: Option<Handle<Mesh>>, arrow_mat: Option<Handle<StandardMaterial>> }

pub struct EntitiesPlugin;
impl Plugin for EntitiesPlugin { fn build(&self, app: &mut App) {
    app.init_resource::<Views>().add_systems(OnEnter(AppState::Playing), setup_world_entities)
        .add_systems(Update, (build_graphs, sync_mobs, sync_villagers, sync_player_view, attach_players, drive_anims, camera_follow, sky_update, sync_drops, sync_arrows, spawn_particles, update_particles, outline_and_crack).chain().run_if(in_state(AppState::Playing)));
} }
pub fn cleanup_world(mut commands: Commands, q: Query<Entity, Or<(With<GameEntity>, With<world_render::ChunkEntity>)>>, mut v: ResMut<Views>) {
    for e in &q { commands.entity(e).despawn(); } v.mobs.clear(); v.villagers.clear(); v.player = None; v.drops.clear(); v.arrows.clear(); v.crack_ent = None; v.sun = None; v.moon = None;
}
fn quad_mesh(uv: [f32; 4], s: f32) -> Mesh {
    let h = s / 2.0; let pos = vec![[-h, 0.0, 0.0], [h, 0.0, 0.0], [h, s, 0.0], [-h, s, 0.0]]; let uvs = vec![[uv[0], uv[3]], [uv[2], uv[3]], [uv[2], uv[1]], [uv[0], uv[1]]];
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default()); m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos); m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; 4]); m.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs); m.insert_indices(Indices::U32(vec![0, 1, 2, 0, 2, 3])); m
}
fn cube_uv_mesh(uv: [f32; 4]) -> Mesh {
    let e = 0.004; let (lo, hi) = (-e, 1.0 + e); let faces: [([f32; 3], [[f32; 3]; 4]); 6] = [([1., 0., 0.], [[hi, lo, hi], [hi, lo, lo], [hi, hi, lo], [hi, hi, hi]]), ([-1., 0., 0.], [[lo, lo, lo], [lo, lo, hi], [lo, hi, hi], [lo, hi, lo]]), ([0., 1., 0.], [[lo, hi, hi], [hi, hi, hi], [hi, hi, lo], [lo, hi, lo]]),
        ([0., -1., 0.], [[lo, lo, lo], [hi, lo, lo], [hi, lo, hi], [lo, lo, hi]]), ([0., 0., 1.], [[lo, lo, hi], [hi, lo, hi], [hi, hi, hi], [lo, hi, hi]]), ([0., 0., -1.], [[hi, lo, lo], [lo, lo, lo], [lo, hi, lo], [hi, hi, lo]])];
    let (mut p, mut n, mut u, mut idx) = (vec![], vec![], vec![], vec![]);
    for (nm, cs) in faces { let b = p.len() as u32; for (i, c) in cs.iter().enumerate() { p.push([c[0] - 0.5, c[1] - 0.5, c[2] - 0.5]); n.push(nm); u.push(match i { 0 => [uv[0], uv[3]], 1 => [uv[2], uv[3]], 2 => [uv[2], uv[1]], _ => [uv[0], uv[1]] }); } idx.extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]); }
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default()); m.insert_attribute(Mesh::ATTRIBUTE_POSITION, p); m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, n); m.insert_attribute(Mesh::ATTRIBUTE_UV_0, u); m.insert_indices(Indices::U32(idx)); m
}
fn setup_world_entities(mut commands: Commands, mut v: ResMut<Views>, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>, gfx: Res<Gfx>, content: Res<ContentRes>) {
    v.crack.clear(); for i in 0..10 { let t = content.0.tile(&format!("crack_{i}")); v.crack.push(meshes.add(cube_uv_mesh(t.uv))); }
    let cm = mats.add(StandardMaterial { base_color_texture: Some(gfx.atlas.clone()), unlit: true, alpha_mode: AlphaMode::Blend, fog_enabled: false, ..default() });
    v.crack_ent = Some(commands.spawn((Mesh3d(v.crack[0].clone()), MeshMaterial3d(cm), Transform::default(), Visibility::Hidden, CrackView, GameEntity)).id());
    v.drop_mat = Some(mats.add(StandardMaterial { base_color_texture: Some(gfx.icons.clone()), unlit: true, alpha_mode: AlphaMode::Mask(0.5), cull_mode: None, double_sided: true, ..default() }));
    v.arrow_mesh = Some(meshes.add(Cuboid::new(0.06, 0.06, 0.7))); v.arrow_mat = Some(mats.add(StandardMaterial { base_color: Color::srgb(0.75, 0.62, 0.4), unlit: true, ..default() })); v.cube = Some(meshes.add(Cuboid::new(0.12, 0.12, 0.12)));
    let sky_mesh = meshes.add(Rectangle::new(70.0, 70.0));
    for (is_sun, tex) in [(true, "sky_sun"), (false, "sky_moon")] { let m = mats.add(StandardMaterial { base_color_texture: Some(gfx.ui(tex)), unlit: true, alpha_mode: AlphaMode::Mask(0.5), fog_enabled: false, cull_mode: None, double_sided: true, ..default() });
        let e = commands.spawn((Mesh3d(sky_mesh.clone()), MeshMaterial3d(m), Transform::default(), SkyBody(is_sun), GameEntity)).id(); if is_sun { v.sun = Some(e); } else { v.moon = Some(e); } }
}
fn sky_update(g: Res<GameRes>, cam: Query<&Transform, (With<MainCam>, Without<SkyBody>, Without<SunLight>)>, mut bodies: Query<(&SkyBody, &mut Transform), (Without<MainCam>, Without<SunLight>)>, mut sun: Query<(&mut DirectionalLight, &mut Transform), (With<SunLight>, Without<SkyBody>, Without<MainCam>)>, mut amb: ResMut<AmbientLight>) {
    let Ok(ct) = cam.single() else { return }; let a = g.0.time * std::f32::consts::TAU; let dir = Vec3::new(a.cos(), a.sin(), 0.35).normalize(); let day = g.0.daylight();
    for (b, mut t) in &mut bodies { let d = if b.0 { dir } else { -dir }; let pos = ct.translation + d * 400.0; *t = Transform::from_translation(pos).looking_at(pos * 2.0 - ct.translation, Vec3::Y); }
    for (mut l, mut t) in &mut sun { l.illuminance = 400.0 + 9000.0 * day; l.color = Color::srgb(1.0, 0.92 + 0.08 * day, 0.8 + 0.2 * day); *t = Transform::from_translation(dir * 50.0).looking_at(Vec3::ZERO, Vec3::Y); if dir.y < 0.0 { l.illuminance = 350.0; *t = Transform::from_translation(-dir * 50.0).looking_at(Vec3::ZERO, Vec3::Y); } }
    amb.brightness = 120.0 + 420.0 * day; amb.color = Color::srgb(0.75 + 0.25 * day, 0.8 + 0.2 * day, 1.0);
}
fn camera_follow(g: Res<GameRes>, ui: Res<UiState>, mut cam: Query<&mut Transform, With<MainCam>>, content: Res<ContentRes>, mut proj: Query<&mut Projection, With<MainCam>>) {
    let Ok(mut t) = cam.single_mut() else { return }; let p = &g.0.player; let rot = Quat::from_euler(EulerRot::YXZ, p.yaw, p.pitch, 0.0); let eye = p.eye();
    if ui.third_person { let back = rot * Vec3::Z; let d = match g.0.world.raycast(&content.0, eye, back, 4.0) { Some(h) => (h.dist - 0.3).max(0.4), None => 3.8 }; t.translation = eye + back * d + Vec3::Y * 0.2; t.rotation = rot; } else { t.translation = eye; t.rotation = rot; }
    if let Ok(mut pr) = proj.single_mut() { if let Projection::Perspective(pp) = pr.as_mut() { let target = if p.sprinting { 1.32 } else { 1.2 }; pp.fov += (target - pp.fov) * 0.15; } }
}
// ---------- GLB + animasi
fn model_handle(v: &mut Views, assets: &AssetServer, path: &str) -> Handle<Gltf> { v.gltf.entry(path.to_string()).or_insert_with(|| assets.load(path.to_string())).clone() }
fn build_graphs(mut v: ResMut<Views>, gltfs: Res<Assets<Gltf>>, mut graphs: ResMut<Assets<AnimationGraph>>) {
    let paths: Vec<String> = v.gltf.keys().filter(|p| !v.graphs.contains_key(*p)).cloned().collect();
    for p in paths { let Some(g) = gltfs.get(&v.gltf[&p]) else { continue }; let mut graph = AnimationGraph::new(); let mut nodes = HashMap::new(); let root = graph.root;
        for (name, clip) in g.named_animations.iter() { let idx = graph.add_clip(clip.clone(), 1.0, root); nodes.insert(name.to_string(), idx); } v.graphs.insert(p, (graphs.add(graph), nodes)); }
}
fn spawn_model(commands: &mut Commands, v: &mut Views, assets: &AssetServer, path: &str, scale: f32, marker: impl Bundle) -> Entity {
    let _ = model_handle(v, assets, path); let scene = assets.load(GltfAssetLabel::Scene(0).from_asset(path.to_string()));
    commands.spawn((SceneRoot(scene), Transform::from_scale(Vec3::splat(scale)), Visibility::default(), AnimCtl { path: path.to_string(), clip: "idle".into(), ..default() }, marker, GameEntity)).id()
}
fn sync_mobs(mut commands: Commands, mut v: ResMut<Views>, g: Res<GameRes>, assets: Res<AssetServer>, content: Res<ContentRes>, mut q: Query<(&MobView, &mut Transform, &mut AnimCtl)>) {
    let c = &content.0; let alive: std::collections::HashSet<u32> = g.0.mobs.iter().map(|m| m.id).collect();
    let gone: Vec<u32> = v.mobs.keys().filter(|id| !alive.contains(id)).copied().collect(); for id in gone { if let Some(e) = v.mobs.remove(&id) { commands.entity(e).despawn(); } }
    for m in &g.0.mobs { if m.id == 0 { continue; } if !v.mobs.contains_key(&m.id) { let path = c.mobs[m.kind].json.model.clone(); let e = spawn_model(&mut commands, &mut v, &assets, &path, 1.0, MobView(m.id)); v.mobs.insert(m.id, e); } }
    for (mv, mut t, mut a) in &mut q { if let Some(m) = g.0.mobs.iter().find(|m| m.id == mv.0) { t.translation = m.pos; t.rotation = Quat::from_rotation_y(m.yaw); let cl = if m.st == St::Dead { "death" } else if m.hurt_t > 0.2 && false { "hurt" } else { m.clip.name() }; let have = c.mobs[m.kind].json.clips.iter().any(|x| x == cl); a.clip = if have { cl.to_string() } else if cl == "fly" { "walk".to_string() } else { "idle".to_string() }; } }
}
fn sync_villagers(mut commands: Commands, mut v: ResMut<Views>, g: Res<GameRes>, assets: Res<AssetServer>, content: Res<ContentRes>, mut q: Query<(&VillagerView, &mut Transform, &mut AnimCtl)>) {
    let alive: std::collections::HashSet<u32> = g.0.villagers.iter().map(|m| m.id).collect(); let gone: Vec<u32> = v.villagers.keys().filter(|id| !alive.contains(id)).copied().collect(); for id in gone { if let Some(e) = v.villagers.remove(&id) { commands.entity(e).despawn(); } }
    for vl in &g.0.villagers { if !v.villagers.contains_key(&vl.id) { let path = content.0.villagers[vl.variant].model.clone(); let e = spawn_model(&mut commands, &mut v, &assets, &path, 1.0, VillagerView(vl.id)); v.villagers.insert(vl.id, e); } }
    for (vv, mut t, mut a) in &mut q { if let Some(m) = g.0.villagers.iter().find(|m| m.id == vv.0) { t.translation = m.pos; t.rotation = Quat::from_rotation_y(m.yaw); a.clip = m.clip.clone(); } }
}
fn sync_player_view(mut commands: Commands, mut v: ResMut<Views>, g: Res<GameRes>, ui: Res<UiState>, assets: Res<AssetServer>, mut q: Query<(&mut Transform, &mut AnimCtl, &mut Visibility), With<PlayerView>>) {
    if v.player.is_none() { let e = spawn_model(&mut commands, &mut v, &assets, "models/player/player_rigged.glb", 1.0, PlayerView); v.player = Some(e); }
    let p = &g.0.player; for (mut t, mut a, mut vis) in &mut q { *vis = if ui.third_person { Visibility::Inherited } else { Visibility::Hidden }; t.translation = p.pos; t.rotation = Quat::from_rotation_y(p.yaw + std::f32::consts::PI);
        let moving = Vec2::new(p.vel.x, p.vel.z).length() > 0.4; a.clip = if p.dead { "death" } else if p.sleeping > 0.0 { "sleep" } else if p.hurt_t > 0.25 { "hurt" } else if p.eating.is_some() { "eat" } else if p.swing > 0.0 { if p.mine_pos.is_some() { "mine" } else { "attack" } } else if p.on_ladder { "climb" } else if p.in_water { "swim" } else if !p.on_ground && !p.flying { if p.vel.y > 0.0 { "jump" } else { "fall" } } else if p.sneaking { if moving { "sneak_walk" } else { "sneak_idle" } } else if p.sprinting && moving { "run" } else if moving { "walk" } else { "idle" }.to_string(); }
}
fn attach_players(mut roots: Query<(Entity, &mut AnimCtl)>, new: Query<Entity, Added<AnimationPlayer>>, parents: Query<&ChildOf>) {
    for e in &new { let mut cur = e; for _ in 0..16 { if let Ok((re, mut a)) = roots.get_mut(cur) { if a.player.is_none() { a.player = Some(e); } let _ = re; break; } match parents.get(cur) { Ok(p) => cur = p.parent(), Err(_) => break } } }
}
fn drive_anims(mut commands: Commands, v: Res<Views>, mut ctl: Query<&mut AnimCtl>, mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>) {
    for mut a in &mut ctl { let Some(pe) = a.player else { continue }; let Some((gh, nodes)) = v.graphs.get(&a.path) else { continue };
        if !a.bound { commands.entity(pe).insert((AnimationGraphHandle(gh.clone()), AnimationTransitions::new())); a.bound = true; continue; }
        if a.applied == a.clip { continue; } let Ok((mut pl, mut tr)) = players.get_mut(pe) else { continue }; let name = if nodes.contains_key(&a.clip) { a.clip.clone() } else { "idle".to_string() }; let Some(&idx) = nodes.get(&name) else { continue };
        let anim = tr.play(&mut pl, idx, Duration::from_millis(180)); if name != "death" { anim.repeat(); } a.applied = a.clip.clone(); }
}
// ---------- drop, panah, partikel
fn sync_drops(mut commands: Commands, mut v: ResMut<Views>, g: Res<GameRes>, mut meshes: ResMut<Assets<Mesh>>, content: Res<ContentRes>, time: Res<Time>, mut q: Query<(&DropView, &mut Transform, &mut Visibility, &mut Mesh3d)>) {
    let c = &content.0; let n = g.0.drops.len(); let Some(mat) = v.drop_mat.clone() else { return };
    while v.drops.len() < n { let i = v.drops.len(); let mesh = meshes.add(quad_mesh([0., 0., 0.1, 0.1], 0.4)); let e = commands.spawn((Mesh3d(mesh), MeshMaterial3d(mat.clone()), Transform::default(), Visibility::Hidden, DropView(i), GameEntity)).id(); v.drops.push(e); }
    let (iw, ih) = (c.icons.cols as f32 * 32.0, c.icons.rows as f32 * 32.0); let t = time.elapsed_secs();
    for (dv, mut tr, mut vis, mut mesh) in &mut q { if dv.0 < n { let d = &g.0.drops[dv.0]; let idx = c.it(d.item).icon; let key = idx as u16;
        let h = v.drop_meshes.entry(key).or_insert_with(|| { let (cx, cy) = ((idx % c.icons.cols) as f32 * 32.0, (idx / c.icons.cols) as f32 * 32.0); meshes.add(quad_mesh([cx / iw, cy / ih, (cx + 32.0) / iw, (cy + 32.0) / ih], 0.42)) }).clone();
        mesh.0 = h; *vis = Visibility::Inherited; tr.translation = d.pos + Vec3::Y * (0.12 + (t * 2.5 + dv.0 as f32).sin() * 0.05); tr.rotation = Quat::from_rotation_y(t * 1.6 + dv.0 as f32); } else { *vis = Visibility::Hidden; } }
}
fn sync_arrows(mut commands: Commands, mut v: ResMut<Views>, g: Res<GameRes>, mut q: Query<(&ArrowView, &mut Transform, &mut Visibility)>) {
    let (Some(m), Some(mat)) = (v.arrow_mesh.clone(), v.arrow_mat.clone()) else { return }; let n = g.0.arrows.len();
    while v.arrows.len() < n { let i = v.arrows.len(); let e = commands.spawn((Mesh3d(m.clone()), MeshMaterial3d(mat.clone()), Transform::default(), Visibility::Hidden, ArrowView(i), GameEntity)).id(); v.arrows.push(e); }
    for (av, mut t, mut vis) in &mut q { if av.0 < n { let a = &g.0.arrows[av.0]; *vis = Visibility::Inherited; let dir = if a.vel.length() > 0.1 { a.vel } else { Vec3::Z }; *t = Transform::from_translation(a.pos).looking_to(dir, Vec3::Y); } else { *vis = Visibility::Hidden; } }
}
fn spawn_particles(mut commands: Commands, mut fx: ResMut<FxQueue>, mut v: ResMut<Views>, mut mats: ResMut<Assets<StandardMaterial>>, gfx: Res<Gfx>, content: Res<ContentRes>, mut seed: Local<u32>) {
    let Some(cube) = v.cube.clone() else { return }; let events = std::mem::take(&mut fx.0);
    for e in events { if let Ev::Particles(p, id) = e { let name = content.0.b(id).json.id.clone(); let col = gfx.block_colors.get(&name).copied().unwrap_or([0.5, 0.5, 0.5]);
        let mat = v.part_mats.entry(name).or_insert_with(|| mats.add(StandardMaterial { base_color: Color::srgb(col[0], col[1], col[2]), unlit: true, ..default() })).clone();
        for _ in 0..10 { *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223); let r = |s: &mut u32| { *s = s.wrapping_mul(1664525).wrapping_add(1013904223); (*s >> 8) as f32 / 16777216.0 };
            let pos = p.as_vec3() + Vec3::new(r(&mut seed), r(&mut seed), r(&mut seed)); let vel = Vec3::new(r(&mut seed) - 0.5, r(&mut seed) * 0.8 + 0.2, r(&mut seed) - 0.5) * 4.0;
            commands.spawn((Mesh3d(cube.clone()), MeshMaterial3d(mat.clone()), Transform::from_translation(pos).with_scale(Vec3::splat(0.5 + r(&mut seed) * 0.6)), Particle { vel, life: 0.7 }, GameEntity)); } } }
}
fn update_particles(mut commands: Commands, time: Res<Time>, mut q: Query<(Entity, &mut Transform, &mut Particle)>) {
    let dt = time.delta_secs(); for (e, mut t, mut p) in &mut q { p.life -= dt; p.vel.y -= 14.0 * dt; t.translation += p.vel * dt; if p.life <= 0.0 { commands.entity(e).despawn(); } }
}
fn outline_and_crack(g: Res<GameRes>, ui: Res<UiState>, content: Res<ContentRes>, mut gizmos: Gizmos, v: Res<Views>, mut crack: Query<(&mut Transform, &mut Visibility, &mut Mesh3d), With<CrackView>>) {
    let p = &g.0.player; let c = &content.0; let hit = if ui.screen == Screen::None && !p.dead { g.0.world.raycast(c, p.eye(), p.look_dir(), c.config.reach) } else { None };
    if let Some(h) = hit { gizmos.cuboid(Transform::from_translation(h.pos.as_vec3() + Vec3::splat(0.5)).with_scale(Vec3::splat(1.004)), Color::srgba(0., 0., 0., 0.85)); }
    for (mut t, mut vis, mut mesh) in &mut crack { match p.mine_pos { Some(mp) if p.mine_prog > 0.05 => { let id = g.0.world.get(mp.x, mp.y, mp.z); let bt = g.0.break_time(id).max(0.01); let stage = ((p.mine_prog / bt) * 10.0).clamp(0.0, 9.0) as usize; mesh.0 = v.crack[stage].clone(); t.translation = mp.as_vec3() + Vec3::splat(0.5); t.scale = Vec3::splat(1.003); *vis = Visibility::Inherited; } _ => *vis = Visibility::Hidden } }
}
