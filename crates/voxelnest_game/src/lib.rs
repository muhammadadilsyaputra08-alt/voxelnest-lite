//! VoxelNest Lite — front-end Bevy (render, input sentuh, UI, audio). Logika game ada di `voxelnest_core`.
use bevy::prelude::*;
use std::collections::HashMap;
use std::sync::Arc;
pub use voxelnest_core::content::{Content, Sources};
pub use voxelnest_core::game::*;
pub use voxelnest_core::player::Mode;

pub mod audio;
pub mod autotest;
pub mod entities;
pub mod input;
pub mod material;
pub mod persist;
pub mod ui;
pub mod world_render;
use material::*;

#[derive(States, Default, Clone, Eq, PartialEq, Hash, Debug)]
pub enum AppState { #[default] Menu, Playing }
#[derive(Resource)] pub struct GameRes(pub Game);
#[derive(Resource, Clone)] pub struct ContentRes(pub Arc<Content>);
#[derive(Event)] pub struct SfxEvent { pub name: String, pub pos: Vec3, pub vol: f32 }
#[derive(Resource, Default)] pub struct FxQueue(pub Vec<Ev>);
#[derive(Resource, Clone)]
pub struct Settings { pub view: i32, pub sens: f32, pub volume: f32 }
impl Default for Settings { fn default() -> Self { Settings { view: if cfg!(target_os = "android") { 4 } else { 6 }, sens: 1.0, volume: 0.8 } } }
#[derive(Resource)]
pub struct Gfx {
    pub atlas: Handle<Image>, pub mat_opaque: Handle<VoxelMaterial>, pub mat_blend: Handle<VoxelMaterial>, pub icons: Handle<Image>, pub icon_layout: Handle<TextureAtlasLayout>,
    pub ui: HashMap<String, Handle<Image>>, pub sounds: HashMap<String, Handle<AudioSource>>, pub block_colors: HashMap<String, [f32; 3]>, pub k: f32,
}
impl Gfx {
    pub fn ui(&self, n: &str) -> Handle<Image> { self.ui.get(n).cloned().unwrap_or_else(|| panic!("ui asset {n}")) }
    pub fn icon(&self, idx: u32) -> ImageNode { ImageNode::from_atlas_image(self.icons.clone(), TextureAtlas { layout: self.icon_layout.clone(), index: idx as usize }) }
}
#[derive(Resource, Default, Clone, Copy, PartialEq, Debug)]
pub enum Screen { #[default] None, Inventory, Workbench, Furnace(IVec3), Crate(IVec3), Pause, Dead }
use bevy::math::IVec3;
#[derive(Resource, Default)]
pub struct UiState { pub screen: Screen, pub dirty: bool, pub toast: Option<(String, f32)>, pub cursor: Option<voxelnest_core::inventory::ItemStack>, pub page: usize, pub split: bool, pub name_t: f32, pub last_sel: usize, pub third_person: bool }
impl UiState {
    pub fn toast(&mut self, s: String) { self.toast = Some((s, 3.0)); }
    pub fn open_screen(&mut self, u: Ui) { self.screen = match u { Ui::Inventory => Screen::Inventory, Ui::Workbench => Screen::Workbench, Ui::Furnace(p) => Screen::Furnace(p), Ui::Crate(p) => Screen::Crate(p) }; self.dirty = true; self.page = 0; }
    pub fn close(&mut self) { self.screen = Screen::None; self.dirty = true; }
}

const BLOCKS: &str = include_str!("../../../data/blocks.json");
const ITEMS: &str = include_str!("../../../data/items.json");
const MOBS: &str = include_str!("../../../data/mobs.json");
const BIOMES: &str = include_str!("../../../data/biomes.json");
const VILLAGERS: &str = include_str!("../../../data/villagers.json");
const RECIPES: &str = include_str!("../../../data/recipes.json");
const ATLAS: &str = include_str!("../../../data/atlas_blocks.json");
const ICONS: &str = include_str!("../../../data/atlas_icons.json");
const CONFIG: &str = include_str!("../../../data/config.json");
const BLOCK_COLORS: &str = include_str!("../../../data/block_colors.json");

pub fn load_content() -> Arc<Content> {
    Arc::new(Content::load(&Sources { blocks: BLOCKS, items: ITEMS, mobs: MOBS, biomes: BIOMES, villagers: VILLAGERS, recipes: RECIPES, atlas: ATLAS, icons: ICONS, config: CONFIG }).expect("konten JSON valid"))
}

pub fn build_app() -> App {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(ImagePlugin::default_nearest()).set(WindowPlugin { primary_window: Some(Window { title: "VoxelNest Lite".into(), resolution: if std::env::var("VNL_AUTOTEST").is_ok() { (960.0_f32, 540.0_f32).into() } else { (1280.0_f32, 720.0_f32).into() }, ..default() }), ..default() }))
        .add_plugins(MaterialPlugin::<VoxelMaterial> { prepass_enabled: false, shadows_enabled: false, ..default() })
        .init_state::<AppState>()
        .insert_resource(ContentRes(load_content())).init_resource::<Settings>().init_resource::<UiState>().init_resource::<Screen>().init_resource::<FxQueue>().init_resource::<world_render::Streaming>()
        .init_resource::<input::InputRes>().init_resource::<input::TouchState>()
        .add_event::<SfxEvent>()
        .add_systems(Startup, (setup_gfx, ui::setup_camera_and_light).chain())
        .add_plugins((ui::UiPlugin, input::InputPlugin, entities::EntitiesPlugin, audio::AudioPlugin))
        .add_systems(Update, ui::refresh_furnace.run_if(in_state(AppState::Playing)))
        .add_systems(Update, (world_render::stream_chunks, world_render::collect_dirty, world_render::start_meshing, world_render::apply_meshes, world_render::cull_far_chunks, game_tick, update_materials, autosave).chain().run_if(in_state(AppState::Playing)));
    if std::env::var("VNL_AUTOTEST").is_ok() { app.add_plugins(autotest::AutoTestPlugin); }
    app
}
pub fn run() { build_app().run(); }

#[cfg(target_os = "android")]
#[bevy_main]
fn main() { run(); }

fn setup_gfx(mut commands: Commands, assets: Res<AssetServer>, mut materials: ResMut<Assets<VoxelMaterial>>, mut layouts: ResMut<Assets<TextureAtlasLayout>>, content: Res<ContentRes>, windows: Query<&Window>) {
    let c = &content.0; let atlas = assets.load("textures/blocks_atlas.png"); let tile_v = 16.0 / c.atlas.size[1] as f32;
    let mk = |blend: bool| VoxelMaterial { params: VoxelParams { day: Vec4::new(1.0, 0.1, 0.0, tile_v), fog: Vec4::new(0.6, 0.78, 0.95, 90.0), misc: Vec4::new(if blend { 1.0 } else { 0.0 }, 0.0, 40.0, 0.0) }, atlas: atlas.clone(), blend };
    let (mat_opaque, mat_blend) = (materials.add(mk(false)), materials.add(mk(true)));
    let ic = &c.icons; let layout = layouts.add(TextureAtlasLayout::from_grid(UVec2::splat(ic.cell), ic.cols, ic.rows, None, None));
    let mut ui = HashMap::new(); for n in ["panel", "slot", "slot_sel", "button", "button_down", "button_accent", "joy_base", "joy_knob", "ic_jump", "ic_mine", "ic_place", "ic_sneak", "ic_inventory", "ic_camera", "ic_pause", "ic_fly", "ic_attack", "ic_use", "ic_close", "ic_sun", "ic_moon", "heart_full", "heart_half", "heart_empty", "hunger_full", "hunger_half", "hunger_empty", "armor_full", "armor_half", "armor_empty", "bubble", "crosshair", "bar_fill", "ic_flame", "ic_arrow", "vignette", "sky_sun", "sky_moon", "player_portrait"] { ui.insert(n.to_string(), assets.load(format!("ui/{n}.png"))); }
    let mut sounds = HashMap::new(); for n in audio::SOUND_NAMES { sounds.insert(n.to_string(), assets.load(format!("audio/{n}.wav"))); }
    for m in ["stone", "dirt", "grass", "sand", "wood", "gravel", "snow", "glass", "leaves", "metal", "crystal", "water"] { for p in ["dig", "step", "place"] { let n = format!("{p}_{m}"); sounds.insert(n.clone(), assets.load(format!("audio/{n}.wav"))); } }
    for d in &c.mobs { for s in ["idle", "hurt"] { let n = format!("{}_{}", d.json.sound, s); sounds.insert(n.clone(), assets.load(format!("audio/{n}.wav"))); } }
    let block_colors: HashMap<String, [f32; 3]> = serde_json::from_str(BLOCK_COLORS).unwrap_or_default();
    let h = windows.iter().next().map(|w| w.height()).unwrap_or(720.0); let k = (h / 720.0).clamp(0.8, 1.8);
    commands.insert_resource(Gfx { atlas, mat_opaque, mat_blend, icons: assets.load(&c.icons_path()), icon_layout: layout, ui, sounds, block_colors, k });
}
trait IconPath { fn icons_path(&self) -> String; }
impl IconPath for Content { fn icons_path(&self) -> String { "textures/icons_atlas.png".to_string() } }

fn game_tick(time: Res<Time>, mut g: ResMut<GameRes>, inp: Res<input::InputRes>, ui: Res<UiState>) {
    let mut i = inp.0; if ui.screen != Screen::None { i = Input::default(); }
    g.0.update(time.delta_secs(), &i);
}
fn update_materials(g: Res<GameRes>, gfx: Res<Gfx>, mut mats: ResMut<Assets<VoxelMaterial>>, time: Res<Time>, settings: Res<Settings>, mut clear: ResMut<ClearColor>, content: Res<ContentRes>, mut flash: Local<f32>, fx: ResMut<FxQueue>) {
    let day = g.0.daylight(); let night = Vec3::new(0.02, 0.03, 0.08); let dayc = Vec3::new(0.55, 0.76, 0.96); let dusk = (1.0 - (g.0.sun_height().abs() * 6.0).min(1.0)) * 0.5; let sky = night.lerp(dayc, day).lerp(Vec3::new(0.95, 0.55, 0.35), dusk * (1.0 - (day - 0.5).abs() * 1.4).clamp(0.0, 1.0) * 0.5);
    let held = g.0.player.inv.held().map_or(0.0, |s| { let j = &content.0.it(s.item).json; if j.id == "torch_item" { 0.8 } else if j.light > 0 { j.light as f32 / 14.0 } else { 0.0 } });
    *flash = (*flash - time.delta_secs() * 3.0).max(0.0); for e in fx.0.iter() { if let Ev::Flash(_) | Ev::Pulse(_) = e { *flash = 1.0; } }
    let fog_end = (settings.view as f32 * 16.0 + 8.0).max(48.0); let sc = sky.to_array();
    clear.0 = Color::srgb(sc[0], sc[1], sc[2]);
    let underwater = g.0.player.head_in_water; let (fogc, fend) = if underwater { (Vec3::new(0.1, 0.25, 0.5) * (0.3 + day * 0.7), 24.0) } else { (sky, fog_end) };
    for h in [&gfx.mat_opaque, &gfx.mat_blend] { if let Some(m) = mats.get_mut(h) { m.params.day = Vec4::new(day, 0.06 + 0.06 * day, time.elapsed_secs(), m.params.day.w); m.params.fog = Vec4::new(fogc.x, fogc.y, fogc.z, fend); m.params.misc.y = held; m.params.misc.z = fend * 0.55; m.params.misc.w = *flash; } }
}
fn autosave(time: Res<Time>, mut g: ResMut<GameRes>, mut acc: Local<f32>) {
    *acc += time.delta_secs(); if *acc > g.0.c.config.autosave_s { *acc = 0.0; persist::save_game(&g.0); }
    let _ = &mut g;
}
