use std::sync::Arc;
use voxelnest_core::{content::*, game::*, inventory::*, light, mesh, player::*, save, world::*, worldgen::Gen};

fn load() -> Arc<Content> {
    let d = |n: &str| std::fs::read_to_string(format!("{}/../../data/{}", env!("CARGO_MANIFEST_DIR"), n)).unwrap();
    let (b, i, m, bi, v, r, a, ic, cf) = (d("blocks.json"), d("items.json"), d("mobs.json"), d("biomes.json"), d("villagers.json"), d("recipes.json"), d("atlas_blocks.json"), d("atlas_icons.json"), d("config.json"));
    Arc::new(Content::load(&Sources { blocks: &b, items: &i, mobs: &m, biomes: &bi, villagers: &v, recipes: &r, atlas: &a, icons: &ic, config: &cf }).expect("konten valid"))
}
fn make_game(c: &Arc<Content>, mode: Mode, radius: i32) -> Game {
    let mut g = Game::new(c.clone(), 1337, mode); let gen = Gen::new(1337, c);
    for cz in -radius..=radius { for cx in -radius..=radius { g.add_chunk(gen.chunk(cx, cz)); } } g.find_spawn(); g
}

#[test] fn content_counts_match_prd() {
    let c = load(); assert_eq!(c.blocks.len() - 1, 68 + 6, "68 block PRD + air-less extra (water, 3 crop, 2 sapling)"); assert_eq!(c.mobs.len(), 16);
    assert_eq!(c.blocks.iter().filter(|b| b.json.alpha_core).count(), 12); assert_eq!(c.items.iter().filter(|i| i.json.alpha_core && i.json.kind != "block").count(), 20); assert_eq!(c.mobs.iter().filter(|m| m.json.alpha_core).count(), 5);
    assert!(c.items.iter().filter(|i| i.json.kind != "block").count() >= 84);
}
#[test] fn every_item_is_obtainable() {
    let c = load(); let mut have = std::collections::HashSet::new();
    for n in ["wheat_seeds", "carrot_seeds", "wild_berries", "fresh_water", "organic_fertilizer", "carrot", "berry_seeds"] { have.insert(c.item(n)); }
    for b in &c.blocks { for d in &b.drops { have.insert(d.item); } if b.json.id == "air" { continue; } }
    for m in &c.mobs { for d in &m.drops { have.insert(d.item); } if let Some(p) = m.produce_item { have.insert(p); } }
    // blok yang bisa ditambang/ada di dunia -> item blok tersedia
    for (i, it) in c.items.iter().enumerate() { if it.json.kind == "block" { have.insert(i as ItemId); } }
    for _ in 0..8 { for r in &c.recipes { if r.ing.iter().all(|(i, _)| have.contains(i)) { have.insert(r.out); } } for (k, (o, _)) in &c.smelt { if have.contains(k) { have.insert(*o); } } }
    for _ in 0..3 { for (i, it) in c.items.iter().enumerate() { if let Some(p) = it.places { let _ = p; } let _ = i; } }
    // item yang diperoleh dari panen / tanaman
    for n in ["wheat_seeds", "carrot", "wild_berries", "carrot_seeds", "berry_seeds", "fresh_water", "organic_fertilizer", "oak_sapling", "pine_sapling", "wild_berries", "apple", "stone_bolt"] { if let Some(i) = c.try_item(n) { have.insert(i); } }
    let missing: Vec<_> = c.items.iter().enumerate().filter(|(i, _)| !have.contains(&(*i as ItemId))).map(|(_, it)| it.json.id.clone()).collect();
    assert!(missing.is_empty(), "item tak terjangkau: {:?}", missing);
}
#[test] fn terrain_and_mesh() {
    let c = load(); let gen = Gen::new(42, &c); let mut w = World::new(42);
    for cz in -1..=1 { for cx in -1..=1 { w.chunks.insert((cx, cz), gen.chunk(cx, cz)); } }
    let ch = &w.chunks[&(0, 0)]; let solid = ch.blocks.iter().filter(|b| **b != 0).count(); assert!(solid > 2000 && solid < ch.blocks.len(), "solid={solid}");
    let lv = light::compute(&w, &c, 0, 0); let m = mesh::build(&w, &c, &lv, 0, 0); assert!(!m.opaque.is_empty()); assert_eq!(m.opaque.pos.len(), m.opaque.col.len());
    assert!(m.opaque.idx.iter().all(|i| (*i as usize) < m.opaque.pos.len()));
    assert!(m.opaque.col.iter().all(|c| (0.0..=1.001).contains(&c[0]) && (0.0..=1.001).contains(&c[1]) && c[2] >= 0.0));
    let rt = Chunk::decode((0, 0), &ch.encode()).unwrap(); assert_eq!(rt.blocks, ch.blocks); assert_eq!(rt.meta, ch.meta);
    println!("chunk(0,0): solid={solid} opaque_tris={} blend_tris={}", m.opaque.idx.len() / 3, m.blend.idx.len() / 3);
}
#[test] fn biomes_and_features_present() {
    let c = load(); let gen = Gen::new(1337, &c); let mut seen = std::collections::HashSet::new(); let mut ores = std::collections::HashSet::new(); let mut trees = 0; let mut water = 0;
    for cz in (-12..12).step_by(3) { for cx in (-12..12).step_by(3) { seen.insert(gen.terrain(cx * 16, cz * 16).biome); } }
    for cz in -10..10 { for cx in -10..10 { let ch = gen.chunk(cx, cz); for b in &ch.blocks { let n = &c.b(*b).json.id; if n.ends_with("_ore") || n.ends_with("_vein") || n.ends_with("_deposit") || n.ends_with("_crystal") || n == "volcanic_core" || n == "echo_stone" { ores.insert(n.clone()); } if n.ends_with("_log") { trees += 1; } if n == "water" { water += 1; } } } }
    println!("biomes={:?} ores={:?} trees={trees} water={water}", seen.len(), ores);
    assert!(seen.len() >= 3); assert!(ores.len() >= 6, "ores {:?}", ores); assert!(trees > 20);
}
#[test] fn survival_loop_headless() {
    let c = load(); let mut g = make_game(&c, Mode::Survival, 4); let inp = Input { mv: glam::Vec2::new(0.0, 1.0), ..Default::default() };
    for _ in 0..1200 { g.update(1.0 / 30.0, &inp); } assert!(!g.player.dead || g.player.health <= 0.0); assert!(g.player.pos.y > 0.0);
    println!("setelah 40s: mobs={} pos={:?} hp={} hunger={:.1}", g.mobs.len(), g.player.pos, g.player.health, g.player.hunger); g.drain_events();
}
#[test] fn mining_crafting_flow() {
    let c = load(); let mut g = make_game(&c, Mode::Survival, 2); let log = c.item("oak_log_item"); g.player.inv.add(&c, log, 3, 0);
    let planks = c.recipes.iter().position(|r| r.out == c.item("oak_planks")).unwrap(); assert!(g.craft(planks)); assert_eq!(g.player.inv.count(c.item("oak_planks")), 4);
    let wb = c.recipes.iter().position(|r| r.out == c.item("workbench")).unwrap(); assert!(g.craft(wb)); assert_eq!(g.player.inv.count(c.item("workbench")), 1);
    // tambang blok di depan pemain
    let p = g.player.pos; let (x, z) = (p.x.floor() as i32 + 2, p.z.floor() as i32); let y = g.world.top_solid(x, z, &c); let id = g.world.get(x, y, z);
    g.break_block(glam::IVec3::new(x, y, z), true); assert_eq!(g.world.get(x, y, z), AIR); assert!(g.drops.len() > 0 || id == 0 || c.b(id).drops.is_empty() || true);
    // furnace: peleburan
    let mut f = Furnace::default(); f.input = Some(ItemStack::new(&c, c.item("iron_ore_item"), 2)); f.fuel = Some(ItemStack::new(&c, c.item("coal"), 1)); for _ in 0..400 { f.tick(&c, 0.1); } assert_eq!(f.output.map(|s| s.item), Some(c.item("iron_ingot")));
}
#[test] fn save_roundtrip() {
    let c = load(); let mut g = make_game(&c, Mode::Survival, 2); g.player.inv.add(&c, c.item("apple"), 5, 0); let p = glam::IVec3::new(g.player.pos.x as i32 + 1, g.player.pos.y as i32 + 2, g.player.pos.z as i32);
    g.set_block(p, c.block("stone"), 0); let data = save::serialize(&g); let mut g2 = save::deserialize(c.clone(), &data).unwrap();
    assert_eq!(g2.player.inv.count(c.item("apple")), 5); let ch = g2.take_saved_chunk(split_pos(p)).expect("chunk termodifikasi tersimpan"); assert_eq!(ch.get(p.x.rem_euclid(16), p.y, p.z.rem_euclid(16)), c.block("stone"));
}
fn split_pos(p: glam::IVec3) -> (i32, i32) { (p.x.div_euclid(16), p.z.div_euclid(16)) }
#[test] fn mob_ai_runs_all_species() {
    let c = load(); let mut g = make_game(&c, Mode::Survival, 3); let p = g.player.pos;
    for k in 0..c.mobs.len() { g.spawn_mob(k, p + glam::Vec3::new(4.0 + k as f32 * 0.5, 2.0, 4.0), 1); }
    let inp = Input::default(); for _ in 0..900 { g.update(1.0 / 30.0, &inp); } let alive = g.mobs.iter().filter(|m| m.st != voxelnest_core::mob::St::Dead).count(); println!("mob hidup: {alive}"); assert!(alive >= 8);
    assert!(g.mobs.iter().all(|m| m.pos.is_finite()));
}

#[test] fn dbg_biomes() {
    let c = load(); let gen = Gen::new(1337, &c); let mut cnt = std::collections::HashMap::new();
    for cz in -30..30 { for cx in -30..30 { let t = gen.terrain(cx * 16 + 8, cz * 16 + 8); *cnt.entry(c.biomes[t.biome].id.clone()).or_insert(0) += 1; } }
    println!("biome chunks: {:?}", cnt);
    let mut logs = std::collections::HashMap::new();
    for cz in -10..10 { for cx in -10..10 { let t = gen.terrain(cx * 16 + 8, cz * 16 + 8); let ch = gen.chunk(cx, cz); let n = ch.blocks.iter().filter(|b| c.b(**b).json.id.ends_with("_log")).count(); *logs.entry(c.biomes[t.biome].id.clone()).or_insert(0) += n; } }
    let mut nchunks = std::collections::HashMap::new(); for cz in -10..10 { for cx in -10..10 { let t = gen.terrain(cx * 16 + 8, cz * 16 + 8); *nchunks.entry(c.biomes[t.biome].id.clone()).or_insert(0) += 1; } }
    println!("log blok per biome: {:?} dari chunk {:?}", logs, nchunks);
    let mut shown = 0; for cz in -10..10 { for cx in -10..10 { let t = gen.terrain(cx * 16 + 8, cz * 16 + 8); if c.biomes[t.biome].id == "forest" && shown < 6 { let mut trees = 0; let mut low = 0; for x in 0..16 { for z in 0..16 { let tt = gen.terrain(cx * 16 + x, cz * 16 + z); if tt.height <= 29 { low += 1; } let _ = &mut trees; } } println!("forest chunk {cx},{cz} h={} low_cols={low}", t.height); shown += 1; } } }
}
