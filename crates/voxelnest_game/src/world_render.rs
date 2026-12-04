//! Streaming chunk (generate async), meshing async, render entity.
use crate::material::*;
use crate::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use bevy::tasks::{block_on, futures_lite::future, AsyncComputeTaskPool, Task};
use std::collections::{HashMap, HashSet};
use voxelnest_core::light;
use voxelnest_core::mesh::{self, ChunkMesh, MeshBuf};
use voxelnest_core::world::{Chunk, ChunkPos, World};
use voxelnest_core::worldgen::Gen;

#[derive(Component)] pub struct ChunkEntity(pub ChunkPos);
#[derive(Resource, Default)]
pub struct Streaming {
    pub gen_tasks: HashMap<ChunkPos, Task<Chunk>>, pub mesh_tasks: HashMap<ChunkPos, Task<ChunkMesh>>, pub dirty: HashSet<ChunkPos>,
    pub ents: HashMap<ChunkPos, [Option<Entity>; 2]>, pub view: i32,
}
pub fn buf_to_mesh(b: &MeshBuf) -> Mesh {
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, b.pos.clone()); m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, b.nor.clone()); m.insert_attribute(Mesh::ATTRIBUTE_UV_0, b.uv.clone()); m.insert_attribute(Mesh::ATTRIBUTE_COLOR, b.col.clone());
    m.insert_indices(Indices::U32(b.idx.clone())); m
}
pub fn player_chunk(g: &Game) -> ChunkPos { ((g.player.pos.x.floor() as i32).div_euclid(16), (g.player.pos.z.floor() as i32).div_euclid(16)) }

pub fn stream_chunks(mut g: ResMut<GameRes>, mut st: ResMut<Streaming>, content: Res<ContentRes>) {
    let pc = player_chunk(&g.0); let view = st.view; let pool = AsyncComputeTaskPool::get(); let seed = g.0.seed();
    // 1) hasil generate
    let done: Vec<ChunkPos> = st.gen_tasks.iter_mut().filter_map(|(p, t)| if t.is_finished() { Some(*p) } else { None }).take(2).collect();
    for p in done { if let Some(t) = st.gen_tasks.remove(&p) { let ch = block_on(future::poll_once(t)).unwrap_or_else(|| Chunk::new(p)); g.0.add_chunk(ch); } }
    // 2) minta chunk baru (urut jarak), maks 4 task bersamaan
    let need = view + 1; let mut want: Vec<(i32, ChunkPos)> = vec![];
    for dz in -need..=need { for dx in -need..=need { let p = (pc.0 + dx, pc.1 + dz); if !g.0.world.chunks.contains_key(&p) && !st.gen_tasks.contains_key(&p) { want.push((dx * dx + dz * dz, p)); } } }
    want.sort(); for (_, p) in want { if st.gen_tasks.len() >= 4 { break; }
        if let Some(ch) = g.0.take_saved_chunk(p) { g.0.add_chunk(ch); continue; }
        let c = content.0.clone(); st.gen_tasks.insert(p, pool.spawn(async move { Gen::new(seed, &c).chunk(p.0, p.1) })); }
    // 3) buang chunk jauh
    let keep = view + 3; let far: Vec<ChunkPos> = st.ents.keys().filter(|p| (p.0 - pc.0).abs() > keep || (p.1 - pc.1).abs() > keep).copied().collect();
    if !far.is_empty() { g.0.unload_far(pc, keep); }
    st.gen_tasks.retain(|p, _| (p.0 - pc.0).abs() <= keep + 1 && (p.1 - pc.1).abs() <= keep + 1);
}
pub fn collect_dirty(mut g: ResMut<GameRes>, mut st: ResMut<Streaming>, mut sfx: EventWriter<SfxEvent>, mut ui: ResMut<UiState>, mut fx: ResMut<FxQueue>) {
    for e in g.0.drain_events() { match e {
        Ev::Dirty(p) => { st.dirty.insert(p); }
        Ev::Sound(n, p, v) => { sfx.write(SfxEvent { name: n, pos: p, vol: v }); }
        Ev::Msg(m) => ui.toast(m), Ev::Open(u) => ui.open_screen(u),
        other => fx.0.push(other),
    } }
}
pub fn start_meshing(mut g: ResMut<GameRes>, mut st: ResMut<Streaming>, content: Res<ContentRes>) {
    let pool = AsyncComputeTaskPool::get(); let pc = player_chunk(&g.0); let mut order: Vec<ChunkPos> = st.dirty.iter().copied().collect(); order.sort_by_key(|p| (p.0 - pc.0).pow(2) + (p.1 - pc.1).pow(2));
    for p in order { if st.mesh_tasks.len() >= 3 { break; }
        if st.mesh_tasks.contains_key(&p) { continue; }
        let ready = (-1..=1).all(|dz| (-1..=1).all(|dx| g.0.world.chunks.contains_key(&(p.0 + dx, p.1 + dz)))); if !ready { if !g.0.world.chunks.contains_key(&p) { st.dirty.remove(&p); } continue; }
        st.dirty.remove(&p); let mut w = World::new(g.0.seed()); for dz in -1..=1 { for dx in -1..=1 { let q = (p.0 + dx, p.1 + dz); w.chunks.insert(q, g.0.world.chunks[&q].clone()); } }
        let c = content.0.clone(); st.mesh_tasks.insert(p, pool.spawn(async move { let lv = light::compute(&w, &c, p.0, p.1); mesh::build(&w, &c, &lv, p.0, p.1) }));
    }
    let _ = &mut g;
}
pub fn apply_meshes(mut commands: Commands, mut st: ResMut<Streaming>, mut meshes: ResMut<Assets<Mesh>>, gfx: Res<Gfx>, mut grave: Local<Vec<(Entity, u8)>>) {
    grave.retain_mut(|(e, n)| { if *n == 0 { commands.entity(*e).try_despawn(); false } else { *n -= 1; true } });
    let done: Vec<ChunkPos> = st.mesh_tasks.iter().filter(|(_, t)| t.is_finished()).map(|(p, _)| *p).take(3).collect();
    for p in done { let Some(t) = st.mesh_tasks.remove(&p) else { continue }; let Some(cm) = block_on(future::poll_once(t)) else { continue };
        let olds = st.ents.remove(&p).unwrap_or([None, None]); for e in olds.into_iter().flatten() { grave.push((e, 3)); }
        let tf = Transform::from_xyz(p.0 as f32 * 16.0, 0.0, p.1 as f32 * 16.0); let mut ents = [None, None];
        if !cm.opaque.is_empty() { ents[0] = Some(commands.spawn((Mesh3d(meshes.add(buf_to_mesh(&cm.opaque))), MeshMaterial3d(gfx.mat_opaque.clone()), tf, ChunkEntity(p))).id()); }
        if !cm.blend.is_empty() { ents[1] = Some(commands.spawn((Mesh3d(meshes.add(buf_to_mesh(&cm.blend))), MeshMaterial3d(gfx.mat_blend.clone()), tf, ChunkEntity(p))).id()); }
        st.ents.insert(p, ents);
    }
}
pub fn cull_far_chunks(mut commands: Commands, mut st: ResMut<Streaming>, g: Res<GameRes>) {
    let pc = player_chunk(&g.0); let keep = st.view + 3; let far: Vec<ChunkPos> = st.ents.keys().filter(|p| (p.0 - pc.0).abs() > keep || (p.1 - pc.1).abs() > keep).copied().collect();
    for p in far { if let Some(es) = st.ents.remove(&p) { for e in es.into_iter().flatten() { commands.entity(e).despawn(); } } }
    st.dirty.retain(|p| (p.0 - pc.0).abs() <= keep && (p.1 - pc.1).abs() <= keep);
}
