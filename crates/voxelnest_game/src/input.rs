//! Input: sentuh multi-touch (joystick melayang + look-pad + tombol aksi dengan hit-test sendiri) dan keyboard/mouse untuk desktop.
use crate::*;
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::input::touch::Touches;
use bevy::window::{CursorGrabMode, PrimaryWindow};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Btn { Jump, Mine, Use, Sneak, Sprint, Fly, Inv, Pause, Cam }
pub const ALL_BTNS: [Btn; 9] = [Btn::Jump, Btn::Mine, Btn::Use, Btn::Sneak, Btn::Sprint, Btn::Fly, Btn::Inv, Btn::Pause, Btn::Cam];
/// (x, y, lebar, tinggi) dalam piksel logis, origin kiri-atas. Dipakai UI dan hit-test agar identik.
pub fn btn_rect(b: Btn, k: f32, w: f32, h: f32) -> (f32, f32, f32, f32) {
    let (right, bottom, top, s) = match b {
        Btn::Mine => (24.0, 40.0, -1.0, 100.0), Btn::Use => (140.0, 28.0, -1.0, 84.0), Btn::Jump => (34.0, 156.0, -1.0, 84.0), Btn::Sneak => (236.0, 20.0, -1.0, 60.0), Btn::Sprint => (150.0, 124.0, -1.0, 56.0), Btn::Fly => (214.0, 124.0, -1.0, 56.0),
        Btn::Pause => (14.0, -1.0, 14.0, 52.0), Btn::Inv => (74.0, -1.0, 14.0, 52.0), Btn::Cam => (134.0, -1.0, 14.0, 52.0) };
    let s = s * k; let x = w - right * k - s; let y = if top >= 0.0 { top * k } else { h - bottom * k - s }; (x, y, s, s)
}
pub fn hotbar_rect(i: usize, k: f32, w: f32, h: f32) -> (f32, f32, f32, f32) { let s = 46.0 * k; let x0 = (w - 9.0 * s) / 2.0; (x0 + i as f32 * s, h - s - 8.0 * k, s, s) }
fn inside(p: Vec2, r: (f32, f32, f32, f32)) -> bool { p.x >= r.0 && p.x <= r.0 + r.2 && p.y >= r.1 && p.y <= r.1 + r.3 }

#[derive(Clone, Copy)] enum Role { Joy(Vec2), Look(Vec2), Btn(Btn), Hot }
#[derive(Resource, Default)] pub struct InputRes(pub Input);
#[derive(Resource, Default)]
pub struct TouchState { roles: HashMap<u64, Role>, pub joy_origin: Option<Vec2>, pub joy_pos: Vec2, pub sprint: bool, pub sneak: bool, pub held: HashMap<Btn, bool>, pub k: f32 }

pub struct InputPlugin;
impl Plugin for InputPlugin { fn build(&self, app: &mut App) { app.add_systems(Update, (gather_input, cursor_lock).run_if(in_state(AppState::Playing))); } }

fn cursor_lock(mut windows: Query<&mut Window, With<PrimaryWindow>>, ui: Res<UiState>) {
    if cfg!(target_os = "android") { return; } let Ok(mut w) = windows.single_mut() else { return };
    let lock = ui.screen == Screen::None; w.cursor_options.grab_mode = if lock { CursorGrabMode::Locked } else { CursorGrabMode::None }; w.cursor_options.visible = !lock;
}
#[allow(clippy::too_many_arguments)]
fn gather_input(touches: Res<Touches>, keys: Res<ButtonInput<KeyCode>>, mouse: Res<ButtonInput<MouseButton>>, motion: Res<AccumulatedMouseMotion>, windows: Query<&Window, With<PrimaryWindow>>, mut ts: ResMut<TouchState>, mut out: ResMut<InputRes>,
    settings: Res<Settings>, mut ui: ResMut<UiState>, g: Res<GameRes>, gfx: Res<Gfx>, mut sc: EventReader<bevy::input::mouse::MouseWheel>) {
    let Ok(win) = windows.single() else { return }; let (w, h) = (win.width(), win.height()); let k = gfx.k; ts.k = k; let creative = g.0.mode == Mode::Creative;
    if ui.screen != Screen::None { out.0 = Input::default(); ts.roles.clear(); ts.joy_origin = None; for e in sc.read() { let _ = e; } return; }
    let mut inp = Input::default(); let mut press: Vec<Btn> = vec![]; let mut hot: Option<usize> = None;
    // --- peran sentuh baru
    for t in touches.iter_just_pressed() { let p = t.position(); let mut role = None;
        for b in ALL_BTNS { if b == Btn::Fly && !creative { continue; } if inside(p, btn_rect(b, k, w, h)) { role = Some(Role::Btn(b)); press.push(b); break; } }
        if role.is_none() { for i in 0..9 { if inside(p, hotbar_rect(i, k, w, h)) { role = Some(Role::Hot); hot = Some(i); break; } } }
        let role = role.unwrap_or(if p.x < w * 0.45 { Role::Joy(p) } else { Role::Look(p) });
        if let Role::Joy(o) = role { ts.joy_origin = Some(o); } ts.roles.insert(t.id(), role); }
    let mut held: HashMap<Btn, bool> = HashMap::new(); let mut joy = Vec2::ZERO; let mut look = Vec2::ZERO; let mut joy_active = false;
    for t in touches.iter() { let Some(role) = ts.roles.get_mut(&t.id()) else { continue }; match role {
        Role::Btn(b) => { held.insert(*b, true); }
        Role::Joy(o) => { let v = (t.position() - *o) / (64.0 * k); joy = v.clamp_length_max(1.0); joy_active = true; ts.joy_pos = t.position(); }
        Role::Look(last) => { look += t.position() - *last; *last = t.position(); }
        Role::Hot => {} } }
    for t in touches.iter_just_released().chain(touches.iter_just_canceled()) { ts.roles.remove(&t.id()); }
    if !joy_active { ts.joy_origin = None; }
    if joy.length() < 0.14 { joy = Vec2::ZERO; }
    inp.mv = Vec2::new(joy.x, -joy.y); inp.look = look * 0.0062 * settings.sens;
    inp.jump = *held.get(&Btn::Jump).unwrap_or(&false); inp.mine = *held.get(&Btn::Mine).unwrap_or(&false); inp.use_held = *held.get(&Btn::Use).unwrap_or(&false); inp.use_press = press.contains(&Btn::Use);
    for b in &press { match b { Btn::Sneak => ts.sneak = !ts.sneak, Btn::Sprint => ts.sprint = !ts.sprint, Btn::Fly => inp.fly_toggle = true, Btn::Inv => { ui.screen = Screen::Inventory; ui.dirty = true; ui.page = 0; } Btn::Pause => { ui.screen = Screen::Pause; ui.dirty = true; } Btn::Cam => ui.third_person = !ui.third_person, _ => {} } }
    if inp.mv == Vec2::ZERO { ts.sprint = false; }
    inp.sneak = ts.sneak; inp.sprint = ts.sprint || (inp.mv.y > 0.92);
    if let Some(i) = hot { inp.select = Some(i); }
    // --- keyboard + mouse (desktop & uji)
    let kb = |c: KeyCode| keys.pressed(c); let mut kmv = Vec2::ZERO;
    if kb(KeyCode::KeyW) { kmv.y += 1.0; } if kb(KeyCode::KeyS) { kmv.y -= 1.0; } if kb(KeyCode::KeyD) { kmv.x += 1.0; } if kb(KeyCode::KeyA) { kmv.x -= 1.0; }
    if kmv != Vec2::ZERO { inp.mv = kmv.normalize(); } if !cfg!(target_os = "android") { inp.look += motion.delta * 0.0025 * settings.sens; }
    inp.jump |= kb(KeyCode::Space); inp.sneak |= kb(KeyCode::ShiftLeft); inp.sprint |= kb(KeyCode::ControlLeft); inp.mine |= mouse.pressed(MouseButton::Left); inp.use_held |= mouse.pressed(MouseButton::Right); inp.use_press |= mouse.just_pressed(MouseButton::Right);
    if keys.just_pressed(KeyCode::KeyF) { inp.fly_toggle = true; } if keys.just_pressed(KeyCode::KeyE) { ui.screen = Screen::Inventory; ui.dirty = true; ui.page = 0; } if keys.just_pressed(KeyCode::Escape) { ui.screen = Screen::Pause; ui.dirty = true; } if keys.just_pressed(KeyCode::F5) { ui.third_person = !ui.third_person; }
    for (i, key) in [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6, KeyCode::Digit7, KeyCode::Digit8, KeyCode::Digit9].into_iter().enumerate() { if keys.just_pressed(key) { inp.select = Some(i); } }
    for e in sc.read() { let cur = g.0.player.inv.selected as i32; let n = (cur - e.y.signum() as i32).rem_euclid(9); inp.select = Some(n as usize); }
    out.0 = inp; ts.held = held;
}
