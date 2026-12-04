//! Registri konten dimuat dari JSON (data/*.json) — block, item, mob, resep, biome, atlas.
use serde::Deserialize;
use std::collections::HashMap;

pub type BlockId = u8;
pub type ItemId = u16;
pub const AIR: BlockId = 0;

#[derive(Deserialize, Clone, Debug, Default)]
pub struct TileNames { pub top: Option<String>, pub side: Option<String>, pub bottom: Option<String>, pub front: Option<String>, pub front_on: Option<String> }
#[derive(Deserialize, Clone, Debug)]
pub struct DropJson { pub item: String, pub min: u32, pub max: u32, pub chance: f32 }
#[derive(Deserialize, Clone, Debug)]
pub struct BlockJson {
    pub id: String, pub name: String, #[serde(default)] pub category: String, #[serde(default)] pub alpha_core: bool, pub render: String, pub tiles: TileNames, pub hardness: f32, pub tool: String, pub tier: u8,
    pub sound: String, pub light: u8, pub solid: bool, pub transparent: bool, #[serde(default)] pub blend: bool, #[serde(default)] pub interact: Option<String>,
    #[serde(default, rename = "box")] pub aabb: Option<[f32; 6]>, #[serde(default)] pub drops: Vec<DropJson>, #[serde(default)] pub item: Option<String>,
    #[serde(default)] pub fuel: Option<f32>, #[serde(default)] pub crop: Option<String>, #[serde(default)] pub stages: Option<Vec<String>>, #[serde(default)] pub sapling: Option<String>,
}
#[derive(Deserialize, Clone, Debug, Default)]
pub struct ItemJson {
    pub id: String, pub name: String, #[serde(default)] pub category: String, #[serde(default)] pub alpha_core: bool, pub icon: String, pub stack: u16, pub kind: String, #[serde(default)] pub places: Option<String>,
    #[serde(default)] pub tool: Option<String>, #[serde(default)] pub tier: u8, #[serde(default)] pub speed: f32, #[serde(default)] pub durability: u16, #[serde(default)] pub damage: f32,
    #[serde(default)] pub hunger: f32, #[serde(default)] pub saturation: f32, #[serde(default)] pub heal: f32, #[serde(default)] pub drink: bool, #[serde(default)] pub plant: Option<String>,
    #[serde(default)] pub fuel: Option<f32>, #[serde(default)] pub boost: u8, #[serde(default)] pub amount: u16, #[serde(default)] pub light: u8, #[serde(default)] pub defense: u8,
    #[serde(default)] pub slot: u8, #[serde(default)] pub block: f32, #[serde(default)] pub range: f32,
}
#[derive(Deserialize, Clone, Debug)]
pub struct MobProduce { pub item: String, pub every: f32, #[serde(default)] pub shear: bool }
#[derive(Deserialize, Clone, Debug)]
pub struct MobJson {
    pub id: String, pub name: String, pub category: String, #[serde(default)] pub alpha_core: bool, pub health: f32, pub walk_speed: f32, pub run_speed: f32, pub detect_range: f32, pub habitat: Vec<String>, pub ai: String,
    pub hitbox: [f32; 3], pub clips: Vec<String>, pub can_fly: bool, pub model: String, pub sound: String, pub drops: Vec<DropJson>,
    #[serde(default)] pub damage: f32, #[serde(default)] pub attack_range: f32, #[serde(default)] pub group: u32, #[serde(default)] pub night_only: bool,
    #[serde(default)] pub light_fear: u8, #[serde(default)] pub lure: Option<String>, #[serde(default)] pub produces: Option<MobProduce>,
}
#[derive(Deserialize, Clone, Debug)]
pub struct BiomeJson {
    pub id: String, pub name: String, pub surface: String, pub sub: String, pub base: f32, pub amp: f32, pub tree: Option<String>, pub tree_density: f32,
    pub flora: Vec<String>, pub flora_density: f32, pub mobs: Vec<String>, pub fog: [f32; 3],
}
#[derive(Deserialize, Clone, Debug)] pub struct VillagerJson { pub id: String, pub model: String, pub name: String }
#[derive(Deserialize, Clone, Debug)] pub struct RecipeJson { pub out: String, pub count: u16, pub ingredients: Vec<(String, u16)>, pub station: String }
#[derive(Deserialize, Clone, Debug)] pub struct SmeltJson { pub input: String, pub output: String, pub time: f32 }
#[derive(Deserialize, Clone, Debug)] pub struct CompostJson { pub accept: Vec<String>, pub per_fertilizer: u32 }
#[derive(Deserialize, Clone, Debug)] pub struct RecipesJson { pub crafting: Vec<RecipeJson>, pub smelting: Vec<SmeltJson>, pub compost: CompostJson }
#[derive(Deserialize, Clone, Debug)] pub struct AtlasTile { pub x: u32, pub y: u32, pub frames: u32, pub uv: [f32; 4] }
#[derive(Deserialize, Clone, Debug)] pub struct AtlasJson { pub size: [u32; 2], pub tile: u32, pub anim_fps: f32, pub tiles: HashMap<String, AtlasTile> }
#[derive(Deserialize, Clone, Debug)] pub struct IconAtlas { pub cell: u32, pub cols: u32, pub rows: u32, pub index: HashMap<String, u32> }
#[derive(Deserialize, Clone, Debug)]
pub struct Config {
    pub day_length_s: f32, pub start_time: f32, pub view_distance: i32, pub world_height: i32, pub sea_level: i32, pub gravity: f32, pub jump_speed: f32, pub walk_speed: f32,
    pub sprint_speed: f32, pub sneak_speed: f32, pub swim_speed: f32, pub fly_speed: f32, pub reach: f32, pub auto_jump: bool, pub max_health: f32, pub max_hunger: f32,
    pub respawn_invulnerable_s: f32, pub spawn_interval_s: f32, pub mob_caps: HashMap<String, usize>, pub despawn_distance: f32, pub random_ticks_per_chunk: u32, pub autosave_s: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Render { Cube, Cross, Box, Door, Ladder, Fluid }
#[derive(Clone, Copy, Debug, Default)]
pub struct Tile { pub uv: [f32; 4], pub frames: u8 }
#[derive(Clone, Debug, Default)]
pub struct BlockTiles { pub top: Tile, pub side: Tile, pub bottom: Tile, pub front: Tile, pub front_on: Tile, pub stages: Vec<Tile>, pub upper: Tile }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolKind { Hand, Pickaxe, Axe, Shovel, Hoe, Blade }
#[derive(Clone, Debug)]
pub struct Drop { pub item: ItemId, pub min: u32, pub max: u32, pub chance: f32 }
#[derive(Clone, Debug)]
pub struct BlockDef {
    pub json: BlockJson, pub render: Render, pub tiles: BlockTiles, pub tool: ToolKind, pub drops: Vec<Drop>, pub item: ItemId, pub opaque: bool,
    pub aabb: [f32; 6], pub interact: Interact,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interact { None, Workbench, Furnace, Crate, Door, Hatch, Bed, RainCollector, GardenPlot, CompostBin, EchoStone, WindChime, MemoryCrystal }
#[derive(Clone, Debug)] pub struct ItemDef { pub json: ItemJson, pub places: Option<BlockId>, pub icon: u32 }
#[derive(Clone, Debug)] pub struct MobDef { pub json: MobJson, pub drops: Vec<Drop>, pub produce_item: Option<ItemId>, pub lure: Option<ItemId> }
#[derive(Clone, Debug)] pub struct Recipe { pub out: ItemId, pub count: u16, pub ing: Vec<(ItemId, u16)>, pub workbench: bool }

pub struct Content {
    pub blocks: Vec<BlockDef>, pub items: Vec<ItemDef>, pub mobs: Vec<MobDef>, pub biomes: Vec<BiomeJson>, pub villagers: Vec<VillagerJson>,
    pub recipes: Vec<Recipe>, pub smelt: HashMap<ItemId, (ItemId, f32)>, pub fuel: HashMap<ItemId, f32>, pub compost: Vec<ItemId>, pub compost_per: u32,
    pub atlas: AtlasJson, pub icons: IconAtlas, pub config: Config,
    block_idx: HashMap<String, BlockId>, item_idx: HashMap<String, ItemId>, mob_idx: HashMap<String, usize>, pub item_of_block: Vec<ItemId>,
}

pub struct Sources<'a> { pub blocks: &'a str, pub items: &'a str, pub mobs: &'a str, pub biomes: &'a str, pub villagers: &'a str, pub recipes: &'a str, pub atlas: &'a str, pub icons: &'a str, pub config: &'a str }

impl Content {
    pub fn load(s: &Sources) -> Result<Content, String> {
        let e = |n: &str, er: serde_json::Error| format!("{n}: {er}");
        let bj: Vec<BlockJson> = serde_json::from_str(s.blocks).map_err(|x| e("blocks", x))?;
        let ij: Vec<ItemJson> = serde_json::from_str(s.items).map_err(|x| e("items", x))?;
        let mj: Vec<MobJson> = serde_json::from_str(s.mobs).map_err(|x| e("mobs", x))?;
        let biomes: Vec<BiomeJson> = serde_json::from_str(s.biomes).map_err(|x| e("biomes", x))?;
        let villagers: Vec<VillagerJson> = serde_json::from_str(s.villagers).map_err(|x| e("villagers", x))?;
        let rj: RecipesJson = serde_json::from_str(s.recipes).map_err(|x| e("recipes", x))?;
        let atlas: AtlasJson = serde_json::from_str(s.atlas).map_err(|x| e("atlas", x))?;
        let icons: IconAtlas = serde_json::from_str(s.icons).map_err(|x| e("icons", x))?;
        let config: Config = serde_json::from_str(s.config).map_err(|x| e("config", x))?;
        let tile = |n: &Option<String>| -> Result<Tile, String> {
            match n { None => Ok(Tile::default()), Some(n) => atlas.tiles.get(n).map(|t| Tile { uv: t.uv, frames: t.frames as u8 }).ok_or(format!("tile '{n}' tidak ada di atlas")) }
        };
        let mut item_idx = HashMap::new(); for (i, it) in ij.iter().enumerate() { item_idx.insert(it.id.clone(), i as ItemId); }
        let mut block_idx = HashMap::new(); block_idx.insert("air".to_string(), 0u8); for (i, b) in bj.iter().enumerate() { block_idx.insert(b.id.clone(), (i + 1) as u8); }
        let find_item = |n: &str| item_idx.get(n).copied().ok_or(format!("item '{n}' tidak ada"));
        let mkdrops = |d: &Vec<DropJson>| -> Result<Vec<Drop>, String> { d.iter().map(|x| Ok(Drop { item: find_item(&x.item)?, min: x.min, max: x.max, chance: x.chance })).collect() };
        // blok (index 0 = udara)
        let air = BlockJson { id: "air".into(), name: "Air".into(), category: "".into(), alpha_core: false, render: "cube".into(), tiles: TileNames::default(), hardness: 0.0, tool: "hand".into(), tier: 0, sound: "grass".into(), light: 0, solid: false, transparent: true, blend: false, interact: None, aabb: None, drops: vec![], item: None, fuel: None, crop: None, stages: None, sapling: None };
        let mut blocks = vec![BlockDef { json: air, render: Render::Cube, tiles: BlockTiles::default(), tool: ToolKind::Hand, drops: vec![], item: 0, opaque: false, aabb: [0.; 6], interact: Interact::None }];
        for b in &bj {
            let render = match b.render.as_str() { "cube" => Render::Cube, "cross" | "hanging" | "torch" => Render::Cross, "box" | "carpet" => Render::Box, "door" => Render::Door, "ladder" => Render::Ladder, "fluid" => Render::Fluid, o => return Err(format!("render '{o}'")) };
            let tool = match b.tool.as_str() { "pickaxe" => ToolKind::Pickaxe, "axe" => ToolKind::Axe, "shovel" => ToolKind::Shovel, "hoe" => ToolKind::Hoe, _ => ToolKind::Hand };
            let mut tiles = BlockTiles { top: tile(&b.tiles.top)?, side: tile(&b.tiles.side)?, bottom: tile(&b.tiles.bottom)?, front: tile(&b.tiles.front)?, front_on: tile(&b.tiles.front_on)?, ..Default::default() };
            if b.tiles.front.is_none() { tiles.front = tiles.side; tiles.front_on = tiles.side; }
            if let Some(st) = &b.stages { for n in st { tiles.stages.push(tile(&Some(n.clone()))?); } }
            if b.render == "door" { tiles.upper = tiles.top; tiles.top = tiles.side; }
            let bb = b.aabb.map(|a| [a[0] / 16., a[1] / 16., a[2] / 16., a[3] / 16., a[4] / 16., a[5] / 16.]).unwrap_or([0., 0., 0., 1., 1., 1.]);
            let interact = match b.interact.as_deref() { Some("workbench") => Interact::Workbench, Some("furnace") => Interact::Furnace, Some("crate") => Interact::Crate, Some("door") => Interact::Door, Some("hatch") => Interact::Hatch, Some("bed") => Interact::Bed,
                Some("rain_collector") => Interact::RainCollector, Some("garden_plot") => Interact::GardenPlot, Some("compost_bin") => Interact::CompostBin, Some("echo_stone") => Interact::EchoStone, Some("wind_chime") => Interact::WindChime, Some("memory_crystal") => Interact::MemoryCrystal, _ => Interact::None };
            let opaque = render == Render::Cube && !b.transparent && b.solid;
            blocks.push(BlockDef { json: b.clone(), render, tiles, tool, drops: mkdrops(&b.drops)?, item: 0, opaque, aabb: bb, interact });
        }
        // item
        let mut items = Vec::new();
        for it in &ij {
            let icon = icons.index.get(&it.icon).copied().ok_or(format!("ikon '{}' tidak ada", it.icon))?;
            let places = match &it.places { Some(p) => Some(*block_idx.get(p).ok_or(format!("places '{p}'"))?), None => None };
            items.push(ItemDef { json: it.clone(), places, icon });
        }
        let mut item_of_block = vec![0 as ItemId; blocks.len()];
        for (i, it) in items.iter().enumerate() { if let Some(p) = it.places { if item_of_block[p as usize] == 0 || it.json.kind == "block" { item_of_block[p as usize] = i as ItemId; } } }
        for (i, b) in blocks.iter_mut().enumerate() { b.item = item_of_block[i]; }
        let mut mobs = Vec::new(); let mut mob_idx = HashMap::new();
        for (i, m) in mj.iter().enumerate() {
            mob_idx.insert(m.id.clone(), i);
            mobs.push(MobDef { json: m.clone(), drops: mkdrops(&m.drops)?, produce_item: match &m.produces { Some(p) => Some(find_item(&p.item)?), None => None }, lure: match &m.lure { Some(l) => Some(find_item(l)?), None => None } });
        }
        let recipes = rj.crafting.iter().map(|r| Ok(Recipe { out: find_item(&r.out)?, count: r.count, ing: r.ingredients.iter().map(|(a, n)| Ok((find_item(a)?, *n))).collect::<Result<_, String>>()?, workbench: r.station == "workbench" })).collect::<Result<Vec<_>, String>>()?;
        let smelt = rj.smelting.iter().map(|s| Ok((find_item(&s.input)?, (find_item(&s.output)?, s.time)))).collect::<Result<HashMap<_, _>, String>>()?;
        let mut fuel = HashMap::new(); for (i, it) in items.iter().enumerate() { if let Some(f) = it.json.fuel { fuel.insert(i as ItemId, f); } }
        let compost = rj.compost.accept.iter().map(|n| find_item(n)).collect::<Result<Vec<_>, _>>()?;
        Ok(Content { blocks, items, mobs, biomes, villagers, recipes, smelt, fuel, compost, compost_per: rj.compost.per_fertilizer, atlas, icons, config, block_idx, item_idx, mob_idx, item_of_block })
    }
    pub fn block(&self, name: &str) -> BlockId { *self.block_idx.get(name).unwrap_or_else(|| panic!("blok '{name}'")) }
    pub fn try_block(&self, name: &str) -> Option<BlockId> { self.block_idx.get(name).copied() }
    pub fn item(&self, name: &str) -> ItemId { *self.item_idx.get(name).unwrap_or_else(|| panic!("item '{name}'")) }
    pub fn try_item(&self, name: &str) -> Option<ItemId> { self.item_idx.get(name).copied() }
    pub fn mob_index(&self, name: &str) -> usize { *self.mob_idx.get(name).unwrap_or_else(|| panic!("mob '{name}'")) }
    #[inline] pub fn b(&self, id: BlockId) -> &BlockDef { &self.blocks[id as usize] }
    #[inline] pub fn it(&self, id: ItemId) -> &ItemDef { &self.items[id as usize] }
    pub fn biome(&self, name: &str) -> usize { self.biomes.iter().position(|b| b.id == name).unwrap_or(0) }
}

impl Content {
    pub fn tile(&self, name: &str) -> Tile { self.atlas.tiles.get(name).map(|t| Tile { uv: t.uv, frames: t.frames as u8 }).unwrap_or_default() }
}
