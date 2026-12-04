//! Mode uji otomatis (hanya aktif bila env VNL_AUTOTEST diset): mulai dunia baru, jalankan skenario, ambil screenshot, keluar.
use crate::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};
#[derive(Resource)] pub struct AutoTest { pub creative: bool, pub frame: u32, pub out: String }
pub struct AutoTestPlugin;
impl Plugin for AutoTestPlugin { fn build(&self, app: &mut App) {
    let v = std::env::var("VNL_AUTOTEST").unwrap_or_default(); app.insert_resource(AutoTest { creative: v == "creative", frame: 0, out: std::env::var("VNL_OUT").unwrap_or_else(|_| "/tmp/shots".into()) })
        .add_systems(Update, drive);
} }
fn drive(mut commands: Commands, mut at: ResMut<AutoTest>, state: Res<State<AppState>>, mut next: ResMut<NextState<AppState>>, content: Res<ContentRes>, g: Option<ResMut<GameRes>>, mut ui: ResMut<UiState>, mut exit: EventWriter<AppExit>, mut fx: Local<bool>) {
    let _ = &mut fx;
    if *state.get() == AppState::Menu { at.frame += 1; if at.frame > 30 { let mode = if at.creative { Mode::Creative } else { Mode::Survival }; commands.insert_resource(GameRes(Game::new(content.0.clone(), 777, mode))); commands.insert_resource(ui::NeedSpawn(true)); next.set(AppState::Playing); at.frame = 0; let _ = std::fs::create_dir_all(&at.out); } return; }
    let Some(mut g) = g else { return }; at.frame += 1; let f = at.frame; let c = content.0.clone(); let shot = |commands: &mut Commands, n: &str, out: &str| { commands.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("{out}/{n}.png"))); };
    match f {
        2 => { let p = &mut g.0.player; p.invuln = 1.0e9; p.yaw = 0.6; p.pitch = -0.15; if at.creative { for n in ["torch_item", "stone_pickaxe", "workbench", "stone_furnace", "bread", "hunting_bow", "stone_bolt", "iron_chestplate", "compass"] { let it = c.item(n); let d = c.it(it).json.durability; g.0.player.inv.add(&c, it, 16, d); } } else { for (n, k) in [("oak_log_item", 10u16), ("coal", 5), ("iron_ingot", 6), ("stick", 8), ("apple", 3), ("wooden_pickaxe", 1)] { let it = c.item(n); let d = c.it(it).json.durability; g.0.player.inv.add(&c, it, k, d); } } }
        240 => shot(&mut commands, "01_firstperson_day", &at.out),
        250 => { g.0.time = 0.46; ui.third_person = true; }
        330 => shot(&mut commands, "02_thirdperson_dusk", &at.out),
        340 => { ui.third_person = false; g.0.time = 0.04; let p = g.0.player.pos; let gens = c.mobs.len(); for k in 0..gens { let a = k as f32 / gens as f32 * 1.4 - 0.7; let pos = p + Vec3::new(a.sin() * 7.0 - 1.0, 2.0, -a.cos() * 7.0 - 3.0); g.0.spawn_mob(k, pos, 1000 + k as u32); } g.0.player.yaw = 0.0; g.0.player.pitch = -0.12; g.0.player.invuln = 1.0e9; }
        480 => shot(&mut commands, "03_mobs_lineup", &at.out),
        490 => { ui.screen = Screen::Inventory; ui.dirty = true; }
        520 => shot(&mut commands, "04_inventory", &at.out),
        530 => { ui.screen = Screen::Workbench; ui.dirty = true; }
        560 => shot(&mut commands, "05_workbench", &at.out),
        570 => { ui.close(); g.0.player.pitch = -0.9; g.0.time = 0.7; }
        620 => shot(&mut commands, "06_night_down", &at.out),
        640 => { exit.write(AppExit::Success); }
        _ => {}
    }
}
