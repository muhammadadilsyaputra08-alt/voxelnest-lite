//! UI: menu utama, HUD, kontrol sentuh, inventaris/crafting/furnace/crate, pause, mati.
use crate::input::*;
use crate::*;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::sprite::{BorderRect, SliceScaleMode, TextureSlicer};
use bevy::ui::widget::NodeImageMode;
use voxelnest_core::content::*;
use voxelnest_core::inventory::*;
use voxelnest_core::world::split;

#[derive(Component)] pub struct MainCam;
#[derive(Component)] struct MenuRoot;
#[derive(Component)] struct HudRoot;
#[derive(Component)] struct ScreenRoot;
#[derive(Component)] struct HotbarBg(usize);
#[derive(Component)] struct HotbarIcon(usize);
#[derive(Component)] struct HotbarCount(usize);
#[derive(Component)] struct HotbarDur(usize);
#[derive(Component)] struct HeartIdx(usize);
#[derive(Component)] struct HungerIdx(usize);
#[derive(Component)] struct ArmorIdx(usize);
#[derive(Component)] struct BubbleIdx(usize);
#[derive(Component)] struct ToastText;
#[derive(Component)] struct NameText;
#[derive(Component)] struct InfoText;
#[derive(Component)] struct VignetteNode;
#[derive(Component)] struct JoyBase;
#[derive(Component)] struct JoyKnob;
#[derive(Component)] struct BtnNode(Btn);
#[derive(Component)] struct HandItem;
#[derive(Component)] struct MineBar;
#[derive(Component)] struct MineBarFill;
#[derive(Component)] struct MenuBtn(MenuAction);
#[derive(Component, Clone, Copy, Debug)] enum SlotRef { Inv(usize), Armor(usize), FurnaceIn, FurnaceFuel, FurnaceOut, Crate(usize), Creative(u16), Recipe(usize), Page(i32), Close, Split, Trash, Respawn, Resume, SaveQuit, View(i32), Sens(i32), Vol(i32) }
#[derive(Component)] struct SlotBtn(SlotRef);
#[derive(Clone, Copy)] enum MenuAction { Continue, NewSurvival, NewCreative }

pub struct UiPlugin;
impl Plugin for UiPlugin { fn build(&self, app: &mut App) {
    app.add_systems(Update, ensure_menu.run_if(in_state(AppState::Menu))).add_systems(OnExit(AppState::Menu), despawn_all::<MenuRoot>)
        .add_systems(Update, menu_buttons.run_if(in_state(AppState::Menu)))
        .add_systems(OnEnter(AppState::Playing), (prepare_world, spawn_hud).chain()).add_systems(OnExit(AppState::Playing), (despawn_all::<HudRoot>, despawn_all::<ScreenRoot>, crate::entities::cleanup_world))
        .add_systems(Update, (hud_status, hud_texts, touch_visuals, rebuild_screen, slot_buttons, death_check).run_if(in_state(AppState::Playing)));
} }
fn despawn_all<T: Component>(mut commands: Commands, q: Query<Entity, With<T>>) { for e in &q { commands.entity(e).despawn(); } }

pub fn setup_camera_and_light(mut commands: Commands) {
    commands.spawn((Camera3d::default(), Camera { hdr: false, ..default() }, Projection::Perspective(PerspectiveProjection { fov: 1.2, near: 0.08, far: 600.0, ..default() }), Tonemapping::None, bevy::render::view::Msaa::Off, Transform::from_xyz(0., 80., 0.),
        DistanceFog { color: Color::srgb(0.6, 0.78, 0.95), falloff: FogFalloff::Linear { start: 40.0, end: 100.0 }, ..default() }, MainCam));
    // Kamera UI terpisah: HUD digambar di pass sendiri, tidak berbagi target/tonemapping/fog dengan kamera dunia (anti-kedip di GPU Mali).
    commands.spawn((Camera2d, Camera { order: 1, clear_color: ClearColorConfig::None, ..default() }, bevy::render::view::Msaa::Off, bevy::ui::IsDefaultUiCamera));
    commands.spawn((DirectionalLight { illuminance: 9000.0, shadows_enabled: false, ..default() }, Transform::from_xyz(0.3, 1.0, 0.2).looking_at(Vec3::ZERO, Vec3::Y), crate::entities::SunLight));
    commands.insert_resource(AmbientLight { color: Color::WHITE, brightness: 350.0, ..default() });
}

fn set_vis(v: &mut Mut<Visibility>, n: Visibility) { if **v != n { **v = n; } }
fn set_img(im: &mut Mut<ImageNode>, h: Handle<Image>) { if im.image != h { im.image = h; } }
fn set_icon(im: &mut Mut<ImageNode>, n: ImageNode) {
    let same = im.image == n.image && match (&im.texture_atlas, &n.texture_atlas) { (Some(a), Some(b)) => a.index == b.index && a.layout == b.layout, (None, None) => true, _ => false };
    if !same { **im = n; }
}
fn set_text(t: &mut Mut<Text>, n: String) { if t.0 != n { t.0 = n; } }
fn set_col(im: &mut Mut<ImageNode>, c: Color) { if im.color != c { im.color = c; } }
fn txt(s: impl Into<String>, size: f32, col: Color) -> impl Bundle { (Text::new(s), TextFont { font_size: size, ..default() }, TextColor(col)) }
fn panel_img(g: &Gfx, name: &str, border: f32) -> ImageNode {
    ImageNode { image: g.ui(name), image_mode: NodeImageMode::Sliced(TextureSlicer { border: BorderRect::all(border), center_scale_mode: SliceScaleMode::Stretch, sides_scale_mode: SliceScaleMode::Stretch, max_corner_scale: 1.0 }), ..default() }
}
fn abs(x: f32, y: f32, w: f32, h: f32) -> Node { Node { position_type: PositionType::Absolute, left: Val::Px(x), top: Val::Px(y), width: Val::Px(w), height: Val::Px(h), ..default() } }

// ------------------------------------------------------------------ menu
fn ensure_menu(mut commands: Commands, gfx: Option<Res<Gfx>>, q: Query<(), With<MenuRoot>>) {
    let Some(gfx) = gfx else { return }; if !q.is_empty() { return; }
    let k = gfx.k; let has = persist::has_save();
    commands.spawn((Node { width: Val::Percent(100.), height: Val::Percent(100.), flex_direction: FlexDirection::Column, justify_content: JustifyContent::Center, align_items: AlignItems::Center, row_gap: Val::Px(12. * k), ..default() }, BackgroundColor(Color::srgb(0.16, 0.30, 0.48)), MenuRoot)).with_children(|p| {
        p.spawn((ImageNode::new(gfx.ui("player_portrait")), Node { width: Val::Px(96. * k), height: Val::Px(96. * k), ..default() }));
        p.spawn(txt("VOXELNEST LITE", 44. * k, Color::srgb(1.0, 0.92, 0.55)));
        p.spawn(txt("Bangun - Jelajah - Bertahan", 16. * k, Color::srgb(0.8, 0.9, 1.0)));
        let mut btn = |label: &str, a: MenuAction, accent: bool, enabled: bool| { p.spawn((Button, Node { width: Val::Px(300. * k), height: Val::Px(52. * k), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() }, panel_img(&gfx, if accent { "button_accent" } else { "button" }, 8.), if enabled { Visibility::Inherited } else { Visibility::Hidden }, MenuBtn(a))).with_children(|b| { b.spawn(txt(label, 20. * k, Color::WHITE)); }); };
        btn("Lanjutkan", MenuAction::Continue, true, has); btn("Dunia Baru - Survival", MenuAction::NewSurvival, false, true); btn("Dunia Baru - Creative", MenuAction::NewCreative, false, true);
        p.spawn(txt("Offline - tanpa internet - data tersimpan di perangkat", 13. * k, Color::srgb(0.7, 0.8, 0.9)));
    });
}
fn menu_buttons(q: Query<(&Interaction, &MenuBtn, &Visibility), Changed<Interaction>>, mut commands: Commands, content: Res<ContentRes>, mut next: ResMut<NextState<AppState>>, mut ui: ResMut<UiState>) {
    for (i, b, vis) in &q { if *i != Interaction::Pressed || *vis == Visibility::Hidden { continue; }
        let c = content.0.clone(); let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| (d.as_millis() % 1_000_000_007) as u32).unwrap_or(1337);
        let g = match b.0 { MenuAction::Continue => match persist::load_game(c.clone()) { Some(g) => g, None => Game::new(c, seed, Mode::Survival) }, MenuAction::NewSurvival => { let _ = std::fs::remove_file(persist::save_path()); Game::new(c, seed, Mode::Survival) } MenuAction::NewCreative => { let _ = std::fs::remove_file(persist::save_path()); Game::new(c, seed, Mode::Creative) } };
        let fresh = !matches!(b.0, MenuAction::Continue); commands.insert_resource(GameRes(g)); ui.screen = Screen::None; ui.cursor = None; if fresh { commands.insert_resource(NeedSpawn(true)); } else { commands.insert_resource(NeedSpawn(false)); }
        next.set(AppState::Playing); }
}
#[derive(Resource)] pub struct NeedSpawn(pub bool);

fn prepare_world(mut g: ResMut<GameRes>, need: Res<NeedSpawn>, content: Res<ContentRes>, mut st: ResMut<world_render::Streaming>, settings: Res<Settings>) {
    use voxelnest_core::worldgen::Gen; st.view = settings.view; st.dirty.clear(); st.gen_tasks.clear(); st.mesh_tasks.clear(); st.ents.clear();
    let seed = g.0.seed(); let gen = Gen::new(seed, &content.0);
    let (cx, cz) = if need.0 { (0, 0) } else { (split(g.0.player.pos.x.floor() as i32).0, split(g.0.player.pos.z.floor() as i32).0) };
    let r = if need.0 { 6 } else { 1 }; for dz in -r..=r { for dx in -r..=r { let p = (cx + dx, cz + dz); if let Some(c) = g.0.take_saved_chunk(p) { g.0.add_chunk(c); } else { g.0.add_chunk(gen.chunk(p.0, p.1)); } } }
    if need.0 { g.0.find_spawn(); if g.0.mode == Mode::Creative { g.0.player.flying = false; } }
}

// ------------------------------------------------------------------ HUD
fn spawn_hud(mut commands: Commands, gfx: Res<Gfx>, windows: Query<&Window>, g: Res<GameRes>) {
    let Ok(win) = windows.single() else { return }; let (w, h) = (win.width(), win.height()); let k = gfx.k; let creative = g.0.mode == Mode::Creative;
    commands.spawn((Node { width: Val::Percent(100.), height: Val::Percent(100.), ..default() }, HudRoot)).with_children(|r| {
        // crosshair
        r.spawn((ImageNode::new(gfx.ui("crosshair")), abs(w / 2. - 16., h / 2. - 16., 32., 32.)));
        // vignette
        r.spawn((ImageNode { image: gfx.ui("vignette"), color: Color::srgba(1., 1., 1., 0.), ..default() }, abs(0., 0., w, h), VignetteNode));
        // hotbar
        for i in 0..9 { let (x, y, s, _) = hotbar_rect(i, k, w, h);
            r.spawn((panel_img(&gfx, "slot", 6.), abs(x, y, s, s), HotbarBg(i))).with_children(|b| {
                b.spawn((ImageNode::default(), abs(s * 0.1, s * 0.1, s * 0.8, s * 0.8), Visibility::Hidden, HotbarIcon(i)));
                b.spawn((txt("", 13. * k, Color::WHITE), Node { position_type: PositionType::Absolute, right: Val::Px(3.), bottom: Val::Px(1.), ..default() }, HotbarCount(i)));
                b.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(s * 0.12), bottom: Val::Px(3.), width: Val::Px(s * 0.76), height: Val::Px(3.), ..default() }, BackgroundColor(Color::srgb(0.3, 0.9, 0.3)), Visibility::Hidden, HotbarDur(i)));
            }); }
        // status
        let sy = h - 46. * k - 8. * k - 30. * k; let ic = 27. * k * 0.75; let x0 = (w - 9. * 46. * k) / 2.;
        for i in 0..10 { r.spawn((ImageNode::new(gfx.ui("heart_full")), abs(x0 + i as f32 * ic, sy, ic, ic), HeartIdx(i))); r.spawn((ImageNode::new(gfx.ui("hunger_full")), abs(x0 + 9. * 46. * k - (i as f32 + 1.) * ic, sy, ic, ic), HungerIdx(i))); r.spawn((ImageNode::new(gfx.ui("armor_full")), abs(x0 + i as f32 * ic, sy - ic - 2., ic, ic), Visibility::Hidden, ArmorIdx(i))); r.spawn((ImageNode::new(gfx.ui("bubble")), abs(x0 + 9. * 46. * k - (i as f32 + 1.) * ic, sy - ic - 2., ic, ic), Visibility::Hidden, BubbleIdx(i))); }
        r.spawn((txt("", 18. * k, Color::WHITE), Node { position_type: PositionType::Absolute, left: Val::Px(w / 2. - 150. * k), width: Val::Px(300. * k), top: Val::Px(h * 0.22), justify_content: JustifyContent::Center, ..default() }, ToastText));
        r.spawn((txt("", 16. * k, Color::srgb(1., 1., 0.8)), Node { position_type: PositionType::Absolute, left: Val::Px(w / 2. - 150. * k), width: Val::Px(300. * k), top: Val::Px(h - 46. * k - 8. * k - 60. * k - 26. * k), justify_content: JustifyContent::Center, ..default() }, NameText));
        r.spawn((txt("", 13. * k, Color::srgb(1., 1., 1.)), Node { position_type: PositionType::Absolute, left: Val::Px(8.), top: Val::Px(6.), ..default() }, InfoText));
        // joystick + tombol
        r.spawn((ImageNode { image: gfx.ui("joy_base"), color: Color::srgba(1., 1., 1., 0.35), ..default() }, abs(70. * k, h - 190. * k, 128. * k, 128. * k), JoyBase)).with_children(|_| {});
        r.spawn((ImageNode { image: gfx.ui("joy_knob"), color: Color::srgba(1., 1., 1., 0.55), ..default() }, abs(70. * k + 32. * k, h - 190. * k + 32. * k, 64. * k, 64. * k), JoyKnob));
        for b in ALL_BTNS { if b == Btn::Fly && !creative { continue; } let (x, y, s, _) = btn_rect(b, k, w, h); let icon = match b { Btn::Jump => "ic_jump", Btn::Mine => "ic_mine", Btn::Use => "ic_place", Btn::Sneak => "ic_sneak", Btn::Sprint => "ic_fly", Btn::Fly => "ic_fly", Btn::Inv => "ic_inventory", Btn::Pause => "ic_pause", Btn::Cam => "ic_camera" };
            let big = matches!(b, Btn::Mine | Btn::Use | Btn::Jump);
            r.spawn((ImageNode { color: Color::srgba(1., 1., 1., if big { 0.78 } else { 0.62 }), ..panel_img(&gfx, if b == Btn::Mine { "button_accent" } else { "button" }, 8.) }, abs(x, y, s, s), BtnNode(b))).with_children(|p| {
                p.spawn((ImageNode::new(gfx.ui(icon)), Node { width: Val::Percent(70.), height: Val::Percent(70.), position_type: PositionType::Absolute, left: Val::Percent(15.), top: Val::Percent(15.), ..default() })); if b == Btn::Sprint { p.spawn((txt("RUN", 11. * k, Color::WHITE), Node { position_type: PositionType::Absolute, bottom: Val::Px(2.), left: Val::Px(8.), ..default() })); } });
        }
        // item di tangan
        r.spawn((ImageNode::default(), abs(w - 230. * k, h - 170. * k, 96. * k, 96. * k), Visibility::Hidden, HandItem, GlobalZIndex(-1)));
        // bar progres tambang
        r.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(w / 2. - 40.), top: Val::Px(h / 2. + 26.), width: Val::Px(80.), height: Val::Px(6.), ..default() }, BackgroundColor(Color::srgba(0., 0., 0., 0.55)), Visibility::Hidden, MineBar)).with_children(|b| { b.spawn((Node { width: Val::Percent(0.), height: Val::Percent(100.), ..default() }, BackgroundColor(Color::srgb(1., 0.85, 0.3)), MineBarFill)); });
    });
}

#[allow(clippy::type_complexity)]
fn hud_status(g: Res<GameRes>, gfx: Res<Gfx>, content: Res<ContentRes>,
    mut hearts: Query<(&HeartIdx, &mut ImageNode), (Without<HungerIdx>, Without<HotbarIcon>)>, mut hungers: Query<(&HungerIdx, &mut ImageNode), (Without<HeartIdx>, Without<HotbarIcon>)>,
    mut armors: Query<(&ArmorIdx, &mut ImageNode, &mut Visibility), (Without<HeartIdx>, Without<HungerIdx>, Without<HotbarIcon>)>, mut bubbles: Query<(&BubbleIdx, &mut Visibility), (Without<ArmorIdx>, Without<HotbarIcon>, Without<HotbarDur>)>,
    mut bg: Query<(&HotbarBg, &mut ImageNode), (Without<HeartIdx>, Without<HungerIdx>, Without<HotbarIcon>, Without<ArmorIdx>)>,
    mut icons: Query<(&HotbarIcon, &mut ImageNode, &mut Visibility), (Without<HotbarBg>, Without<ArmorIdx>, Without<HeartIdx>, Without<HungerIdx>, Without<HandItem>, Without<BubbleIdx>)>,
    mut counts: Query<(&HotbarCount, &mut Text), (Without<ToastText>, Without<NameText>, Without<InfoText>)>, mut durs: Query<(&HotbarDur, &mut Node, &mut Visibility), (Without<HotbarIcon>, Without<BubbleIdx>, Without<ArmorIdx>, Without<MineBar>)>) {
    let c = &content.0; let p = &g.0.player;
    for (h, mut im) in &mut hearts { let v = p.health - h.0 as f32 * 2.0; set_img(&mut im, gfx.ui(if v >= 2.0 { "heart_full" } else if v >= 1.0 { "heart_half" } else { "heart_empty" })); }
    for (h, mut im) in &mut hungers { let v = p.hunger - h.0 as f32 * 2.0; set_img(&mut im, gfx.ui(if v >= 2.0 { "hunger_full" } else if v >= 1.0 { "hunger_half" } else { "hunger_empty" })); }
    let def = p.inv.defense(c) as f32; for (a, mut im, mut vis) in &mut armors { let v = def - a.0 as f32 * 2.0; set_vis(&mut vis, if def > 0.0 { Visibility::Inherited } else { Visibility::Hidden }); set_img(&mut im, gfx.ui(if v >= 2.0 { "armor_full" } else if v >= 1.0 { "armor_half" } else { "armor_empty" })); }
    for (b, mut vis) in &mut bubbles { set_vis(&mut vis, if p.air < 10.0 && (b.0 as f32) < p.air { Visibility::Inherited } else { Visibility::Hidden }); }
    for (b, mut im) in &mut bg { set_img(&mut im, gfx.ui(if b.0 == p.inv.selected { "slot_sel" } else { "slot" })); }
    for (ic, mut im, mut vis) in &mut icons { match p.inv.slots[ic.0] { Some(s) => { set_icon(&mut im, gfx.icon(c.it(s.item).icon)); set_vis(&mut vis, Visibility::Inherited); } None => set_vis(&mut vis, Visibility::Hidden) } }
    for (cn, mut t) in &mut counts { let n = match p.inv.slots[cn.0] { Some(s) if s.count > 1 => s.count.to_string(), _ => String::new() }; set_text(&mut t, n); }
    for (d, mut n, mut vis) in &mut durs { match p.inv.slots[d.0] { Some(s) if c.it(s.item).json.durability > 0 && c.it(s.item).json.stack == 1 && s.dur < c.it(s.item).json.durability => { let f = s.dur as f32 / c.it(s.item).json.durability as f32; let wv = Val::Px(46. * gfx.k * 0.76 * f); if n.width != wv { n.width = wv; } set_vis(&mut vis, Visibility::Inherited); } _ => set_vis(&mut vis, Visibility::Hidden) } }
}
#[allow(clippy::type_complexity)]
fn hud_texts(g: Res<GameRes>, gfx: Res<Gfx>, mut ui: ResMut<UiState>, time: Res<Time>, content: Res<ContentRes>,
    mut toast: Query<(&mut Text, &mut TextColor), (With<ToastText>, Without<NameText>, Without<InfoText>)>, mut name: Query<&mut Text, (With<NameText>, Without<ToastText>, Without<InfoText>)>, mut info: Query<&mut Text, (With<InfoText>, Without<ToastText>, Without<NameText>)>,
    mut vig: Query<&mut ImageNode, (With<VignetteNode>, Without<HandItem>)>,
    mut hand: Query<(&mut ImageNode, &mut Visibility, &mut Transform), (With<HandItem>, Without<MineBar>)>,
    mut bar: Query<&mut Visibility, (With<MineBar>, Without<HandItem>)>, mut fill: Query<&mut Node, With<MineBarFill>>) {
    let c = &content.0; let p = &g.0.player; let max = c.config.max_health;
    if let Some((s, t)) = ui.toast.as_mut() { *t -= time.delta_secs(); let a = (*t).clamp(0., 1.); for (mut tx, mut col) in &mut toast { if tx.0 != *s { tx.0 = s.clone(); } let nc = Color::srgba(1., 1., 1., a); if col.0 != nc { col.0 = nc; } } if *t <= 0.0 { ui.toast = None; } } else { for (mut tx, _) in &mut toast { if !tx.0.is_empty() { tx.0.clear(); } } }
    if ui.last_sel != p.inv.selected { ui.last_sel = p.inv.selected; ui.name_t = 2.0; } ui.name_t = (ui.name_t - time.delta_secs()).max(0.0);
    for mut t in &mut name { let n = if ui.name_t > 0.0 { p.inv.held().map(|s| c.it(s.item).json.name.clone()).unwrap_or_default() } else { String::new() }; set_text(&mut t, n); }
    for mut t in &mut info { let mut s = format!("{}  Hari {}", g.0.clock_string(), g.0.day + 1); if g.0.mode == Mode::Creative { s += "  [Creative]"; }
        let has = |n: &str| p.inv.slots.iter().flatten().any(|st| c.it(st.item).json.id == n);
        if has("compass") { let t = p.compass_target.unwrap_or(p.spawn); let d = t - p.pos; let ang = (d.x.atan2(-d.z).to_degrees() + p.yaw.to_degrees()).rem_euclid(360.0); let arrows = ["^", "^>", ">", "v>", "v", "<v", "<", "<^"]; s += &format!("\nKompas {} {}m", arrows[((ang + 22.5) / 45.0) as usize % 8], Vec2::new(d.x, d.z).length() as i32); }
        if has("pocket_clock") || g.0.mode == Mode::Creative { s += &format!("\nXYZ {:.0} {:.0} {:.0}", p.pos.x, p.pos.y, p.pos.z); }
        set_text(&mut t, s); }
    let a = (p.hurt_t / 0.45).clamp(0., 1.) * 0.9 + if p.health <= 6.0 && max > 0.0 { 0.25 } else { 0.0 }; for mut im in &mut vig { set_col(&mut im, Color::srgba(1., 1., 1., a.min(1.0))); }
    for (mut im, mut vis, mut tf) in &mut hand { match p.inv.held() { Some(s) => { set_icon(&mut im, gfx.icon(c.it(s.item).icon)); set_vis(&mut vis, Visibility::Inherited); let sw = (p.swing / 0.35).clamp(0., 1.); let eat = if p.eating.is_some() { (p.eat_t * 12.0).sin() * 0.12 } else { 0.0 }; let rot = Quat::from_rotation_z(-sw * 1.0 + eat); if tf.rotation != rot { tf.rotation = rot; } } None => set_vis(&mut vis, Visibility::Hidden) } }
    let mining = p.mine_pos.is_some(); for mut v in &mut bar { set_vis(&mut v, if mining { Visibility::Inherited } else { Visibility::Hidden }); }
    if let Some(mp) = p.mine_pos { let id = g.0.world.get(mp.x, mp.y, mp.z); let bt = g.0.break_time(id).max(0.01); for mut n in &mut fill { let wv = Val::Percent((p.mine_prog / bt * 100.0).clamp(0., 100.)); if n.width != wv { n.width = wv; } } }
}
fn touch_visuals(ts: Res<TouchState>, gfx: Res<Gfx>, windows: Query<&Window>, mut base: Query<(&mut Node, &mut ImageNode), (With<JoyBase>, Without<JoyKnob>)>, mut knob: Query<&mut Node, (With<JoyKnob>, Without<JoyBase>)>, mut btns: Query<(&BtnNode, &mut ImageNode), (Without<JoyBase>, Without<JoyKnob>)>, input: Res<InputRes>) {
    let Ok(win) = windows.single() else { return }; let h = win.height(); let k = gfx.k; let def = Vec2::new(70. * k + 64. * k, h - 190. * k + 64. * k);
    let o = ts.joy_origin.unwrap_or(def); let v = if ts.joy_origin.is_some() { (ts.joy_pos - o).clamp_length_max(64. * k) } else { Vec2::ZERO };
    for (mut n, mut im) in &mut base { let (l, t) = (Val::Px(o.x - 64. * k), Val::Px(o.y - 64. * k)); if n.left != l { n.left = l; } if n.top != t { n.top = t; } set_col(&mut im, Color::srgba(1., 1., 1., if ts.joy_origin.is_some() { 0.6 } else { 0.28 })); }
    for mut n in &mut knob { let (l, t) = (Val::Px(o.x + v.x - 32. * k), Val::Px(o.y + v.y - 32. * k)); if n.left != l { n.left = l; } if n.top != t { n.top = t; } }
    for (b, mut im) in &mut btns { let on = match b.0 { Btn::Sneak => ts.sneak, Btn::Sprint => ts.sprint, other => *ts.held.get(&other).unwrap_or(&false) }; let base_a = if matches!(b.0, Btn::Mine | Btn::Use | Btn::Jump) { 0.78 } else { 0.62 }; set_col(&mut im, if on { Color::srgba(1., 0.9, 0.5, 0.95) } else { Color::srgba(1., 1., 1., base_a) }); }
    let _ = input;
}
fn death_check(g: Res<GameRes>, mut ui: ResMut<UiState>) { if g.0.player.dead && ui.screen != Screen::Dead { ui.screen = Screen::Dead; ui.dirty = true; } }

// ------------------------------------------------------------------ layar (inventaris dll.)
fn slot_node(p: &mut ChildSpawnerCommands, gfx: &Gfx, c: &Content, s: Option<ItemStack>, r: SlotRef, size: f32, selected: bool, hint: Option<&str>) {
    p.spawn((Button, Node { width: Val::Px(size), height: Val::Px(size), margin: UiRect::all(Val::Px(1.0)), ..default() }, panel_img(gfx, if selected { "slot_sel" } else { "slot" }, 6.), SlotBtn(r))).with_children(|b| {
        if let Some(s) = s { b.spawn((gfx.icon(c.it(s.item).icon), Node { position_type: PositionType::Absolute, left: Val::Px(size * 0.1), top: Val::Px(size * 0.1), width: Val::Px(size * 0.8), height: Val::Px(size * 0.8), ..default() }));
            if s.count > 1 { b.spawn((txt(s.count.to_string(), size * 0.32, Color::WHITE), Node { position_type: PositionType::Absolute, right: Val::Px(2.), bottom: Val::Px(0.), ..default() })); }
            let m = c.it(s.item).json.durability; if m > 0 && c.it(s.item).json.stack == 1 && s.dur < m { b.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(size * 0.12), bottom: Val::Px(3.), width: Val::Px(size * 0.76 * s.dur as f32 / m as f32), height: Val::Px(3.), ..default() }, BackgroundColor(Color::srgb(0.3, 0.9, 0.3)))); } }
        else if let Some(h) = hint { b.spawn((txt(h, size * 0.28, Color::srgba(1., 1., 1., 0.35)), Node { position_type: PositionType::Absolute, left: Val::Px(3.), top: Val::Px(size * 0.3), ..default() })); }
    });
}
fn small_btn(p: &mut ChildSpawnerCommands, gfx: &Gfx, label: &str, r: SlotRef, w: f32, h: f32, fs: f32, accent: bool) {
    p.spawn((Button, Node { width: Val::Px(w), height: Val::Px(h), justify_content: JustifyContent::Center, align_items: AlignItems::Center, margin: UiRect::all(Val::Px(2.)), ..default() }, panel_img(gfx, if accent { "button_accent" } else { "button" }, 8.), SlotBtn(r))).with_children(|b| { b.spawn(txt(label, fs, Color::WHITE)); });
}
fn rebuild_screen(mut commands: Commands, mut ui: ResMut<UiState>, g: Res<GameRes>, gfx: Res<Gfx>, content: Res<ContentRes>, old: Query<Entity, With<ScreenRoot>>, settings: Res<Settings>) {
    if !ui.dirty { return; } ui.dirty = false; for e in &old { commands.entity(e).despawn(); } if ui.screen == Screen::None { return; }
    let c = &content.0; let k = gfx.k; let sz = 40. * k; let p = &g.0.player; let creative = g.0.mode == Mode::Creative; let scr = ui.screen;
    commands.spawn((Node { width: Val::Percent(100.), height: Val::Percent(100.), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() }, BackgroundColor(Color::srgba(0., 0., 0., 0.55)), GlobalZIndex(10), ScreenRoot)).with_children(|root| {
        root.spawn((Node { flex_direction: FlexDirection::Column, padding: UiRect::all(Val::Px(10. * k)), row_gap: Val::Px(4. * k), align_items: AlignItems::Center, ..default() }, panel_img(&gfx, "panel", 10.))).with_children(|pn| {
            match scr {
                Screen::Pause => {
                    pn.spawn(txt("Jeda", 26. * k, Color::WHITE));
                    small_btn(pn, &gfx, "Lanjutkan", SlotRef::Resume, 260. * k, 44. * k, 18. * k, true);
                    for (label, mk) in [("Jarak pandang", 0), ("Sensitivitas", 1), ("Volume", 2)] { pn.spawn(Node { align_items: AlignItems::Center, ..default() }).with_children(|r| {
                        let (m, pl, val) = match mk { 0 => (SlotRef::View(-1), SlotRef::View(1), format!("{} chunk", settings.view)), 1 => (SlotRef::Sens(-1), SlotRef::Sens(1), format!("{:.1}x", settings.sens)), _ => (SlotRef::Vol(-1), SlotRef::Vol(1), format!("{:.0}%", settings.volume * 100.)) };
                        r.spawn((txt(label, 15. * k, Color::WHITE), Node { width: Val::Px(120. * k), ..default() })); small_btn(r, &gfx, "-", m, 36. * k, 36. * k, 20. * k, false); r.spawn((txt(val, 15. * k, Color::srgb(1., 0.9, 0.5)), Node { width: Val::Px(80. * k), justify_content: JustifyContent::Center, ..default() })); small_btn(r, &gfx, "+", pl, 36. * k, 36. * k, 20. * k, false); }); }
                    small_btn(pn, &gfx, "Simpan & Keluar ke Menu", SlotRef::SaveQuit, 260. * k, 44. * k, 16. * k, false);
                }
                Screen::Dead => { pn.spawn(txt("Kamu Mati", 30. * k, Color::srgb(1., 0.4, 0.4))); pn.spawn(txt("Barang yang kamu bawa jatuh di tempat kamu mati.", 14. * k, Color::WHITE)); small_btn(pn, &gfx, "Hidup Kembali", SlotRef::Respawn, 240. * k, 46. * k, 18. * k, true); }
                _ => {
                    let title = match scr { Screen::Workbench => "Workbench", Screen::Furnace(_) => "Stone Furnace", Screen::Crate(_) => "Storage Crate", _ => if creative { "Creative" } else { "Inventaris" } };
                    pn.spawn(Node { width: Val::Percent(100.), justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, ..default() }).with_children(|h| {
                        h.spawn(txt(title, 20. * k, Color::WHITE));
                        h.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(4.), ..default() }).with_children(|r| {
                            if let Some(cs) = ui.cursor { r.spawn(txt(format!("Pegang: {} x{}", c.it(cs.item).json.name, cs.count), 13. * k, Color::srgb(1., 0.9, 0.5))); }
                            small_btn(r, &gfx, if ui.split { "Bagi: ON" } else { "Bagi" }, SlotRef::Split, 64. * k, 30. * k, 13. * k, ui.split); small_btn(r, &gfx, "Buang", SlotRef::Trash, 56. * k, 30. * k, 13. * k, false); small_btn(r, &gfx, "X", SlotRef::Close, 34. * k, 30. * k, 16. * k, false); }); });
                    pn.spawn(Node { column_gap: Val::Px(14. * k), align_items: AlignItems::FlexStart, ..default() }).with_children(|row| {
                        row.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, ..default() }).with_children(|left| {
                            match scr {
                                Screen::Furnace(pos) => { let f = match g.0.bes.get(&(pos.x, pos.y, pos.z)) { Some(BE::Furnace(f)) => f.clone(), _ => Furnace::default() };
                                    left.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(8. * k), margin: UiRect::vertical(Val::Px(6. * k)), ..default() }).with_children(|r| {
                                        r.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, ..default() }).with_children(|col| { slot_node(col, &gfx, c, f.input, SlotRef::FurnaceIn, sz * 1.2, false, Some("Bahan")); col.spawn((ImageNode { image: gfx.ui("ic_flame"), color: if f.lit() { Color::WHITE } else { Color::srgba(1., 1., 1., 0.25) }, ..default() }, Node { width: Val::Px(26. * k), height: Val::Px(26. * k), ..default() })); slot_node(col, &gfx, c, f.fuel, SlotRef::FurnaceFuel, sz * 1.2, false, Some("Bahan bakar")); });
                                        r.spawn((ImageNode::new(gfx.ui("ic_arrow")), Node { width: Val::Px(40. * k), height: Val::Px(40. * k), ..default() }));
                                        slot_node(r, &gfx, c, f.output, SlotRef::FurnaceOut, sz * 1.5, false, Some("Hasil")); }); }
                                Screen::Crate(pos) => { let v = match g.0.bes.get(&(pos.x, pos.y, pos.z)) { Some(BE::Crate(v)) => v.clone(), _ => vec![None; 27] };
                                    for row in 0..3 { left.spawn(Node::default()).with_children(|r| { for col in 0..9 { slot_node(r, &gfx, c, v[row * 9 + col], SlotRef::Crate(row * 9 + col), sz, false, None); } }); } left.spawn(Node { height: Val::Px(6. * k), ..default() }); }
                                _ => { left.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(6. * k), ..default() }).with_children(|r| { r.spawn(txt("Armor", 12. * k, Color::WHITE)); for a in 0..4 { slot_node(r, &gfx, c, p.inv.armor[a], SlotRef::Armor(a), sz * 0.9, false, Some(["Topi", "Baju", "Celana", "Sepatu"][a])); } }); }
                            }
                            for row in 0..3 { left.spawn(Node::default()).with_children(|r| { for col in 0..9 { let i = 9 + row * 9 + col; slot_node(r, &gfx, c, p.inv.slots[i], SlotRef::Inv(i), sz, false, None); } }); }
                            left.spawn(Node { height: Val::Px(6. * k), ..default() });
                            left.spawn(Node::default()).with_children(|r| { for i in 0..9 { slot_node(r, &gfx, c, p.inv.slots[i], SlotRef::Inv(i), sz, i == p.inv.selected, None); } });
                        });
                        if matches!(scr, Screen::Inventory | Screen::Workbench) {
                            row.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, width: Val::Px(if creative { 5.0 * (sz + 2.) } else { 270. * k }), ..default() }).with_children(|right| {
                                if creative {
                                    let items: Vec<u16> = c.items.iter().enumerate().map(|(i, _)| i as u16).filter(|i| *i != 0 || true).collect(); let per = 25; let pages = items.len().div_ceil(per); let pg = ui.page.min(pages - 1);
                                    right.spawn(Node { align_items: AlignItems::Center, ..default() }).with_children(|r| { small_btn(r, &gfx, "<", SlotRef::Page(-1), 34. * k, 28. * k, 16. * k, false); r.spawn(txt(format!("{}/{}", pg + 1, pages), 14. * k, Color::WHITE)); small_btn(r, &gfx, ">", SlotRef::Page(1), 34. * k, 28. * k, 16. * k, false); });
                                    for row in 0..5 { right.spawn(Node::default()).with_children(|r| { for col in 0..5 { if let Some(&i) = items.get(pg * per + row * 5 + col) { slot_node(r, &gfx, c, Some(ItemStack { item: i, count: 1, dur: 0 }), SlotRef::Creative(i), sz, false, None); } } }); }
                                } else {
                                    let wb = scr == Screen::Workbench; let list: Vec<(usize, &Recipe)> = recipes_for(c, wb).collect(); let per = 5; let pages = list.len().div_ceil(per).max(1); let pg = ui.page.min(pages - 1);
                                    right.spawn(Node { align_items: AlignItems::Center, ..default() }).with_children(|r| { small_btn(r, &gfx, "<", SlotRef::Page(-1), 34. * k, 28. * k, 16. * k, false); r.spawn(txt(format!("Resep {}/{}", pg + 1, pages), 14. * k, Color::WHITE)); small_btn(r, &gfx, ">", SlotRef::Page(1), 34. * k, 28. * k, 16. * k, false); });
                                    if !wb { right.spawn(txt("Resep lanjutan butuh Workbench", 11. * k, Color::srgb(0.8, 0.8, 0.6))); }
                                    for (ri, r) in list.iter().skip(pg * per).take(per) { let can = p.inv.can_craft(r);
                                        right.spawn((Button, Node { width: Val::Px(266. * k), height: Val::Px(44. * k), align_items: AlignItems::Center, column_gap: Val::Px(4. * k), padding: UiRect::horizontal(Val::Px(4.)), margin: UiRect::vertical(Val::Px(1.)), ..default() }, panel_img(&gfx, if can { "button_accent" } else { "button_down" }, 8.), SlotBtn(SlotRef::Recipe(*ri)))).with_children(|row| {
                                            row.spawn((gfx.icon(c.it(r.out).icon), Node { width: Val::Px(30. * k), height: Val::Px(30. * k), ..default() })); row.spawn((txt(format!("{}{}", if r.count > 1 { format!("{}x ", r.count) } else { String::new() }, c.it(r.out).json.name), 12. * k, Color::WHITE), Node { width: Val::Px(86. * k), ..default() }));
                                            for (ing, n) in &r.ing { let have = p.inv.count(*ing) >= *n as u32; row.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, ..default() }).with_children(|c2| { c2.spawn((gfx.icon(c.it(*ing).icon), Node { width: Val::Px(20. * k), height: Val::Px(20. * k), ..default() })); c2.spawn(txt(format!("{}/{}", p.inv.count(*ing).min(99), n), 9. * k, if have { Color::srgb(0.7, 1., 0.7) } else { Color::srgb(1., 0.6, 0.6) })); }); } }); }
                                }
                            });
                        }
                    });
                }
            }
        });
    });
}

fn click_slot(slot: &mut Option<ItemStack>, cursor: &mut Option<ItemStack>, split: bool, c: &Content, take_only: bool, accepts: &dyn Fn(ItemId) -> bool) {
    match *cursor {
        None => { if let Some(s) = *slot { if split && s.count > 1 { let take = s.count.div_ceil(2); *cursor = Some(ItemStack { count: take, ..s }); let mut r = s; r.count -= take; *slot = Some(r); } else { *cursor = Some(s); *slot = None; } } }
        Some(cs) => { if take_only || !accepts(cs.item) { return; }
            match *slot { None => { if split && cs.count > 1 { *slot = Some(ItemStack { count: 1, ..cs }); let mut r = cs; r.count -= 1; *cursor = Some(r); } else { *slot = Some(cs); *cursor = None; } }
                Some(s) if s.item == cs.item && c.it(s.item).json.stack > 1 => { let max = c.it(s.item).json.stack; let n = if split { 1.min(cs.count) } else { (max - s.count).min(cs.count) }; if s.count < max { let mut ns = s; ns.count += n; *slot = Some(ns); let mut r = cs; r.count -= n; *cursor = if r.count == 0 { None } else { Some(r) }; } }
                Some(s) => { if accepts(s.item) || true { *slot = Some(cs); *cursor = Some(s); } } } } }
}
#[allow(clippy::too_many_arguments)]
fn slot_buttons(q: Query<(&Interaction, &SlotBtn), Changed<Interaction>>, mut g: ResMut<GameRes>, mut ui: ResMut<UiState>, content: Res<ContentRes>, mut settings: ResMut<Settings>, mut next: ResMut<NextState<AppState>>, mut st: ResMut<world_render::Streaming>) {
    let c = content.0.clone();
    for (i, b) in &q { if *i != Interaction::Pressed { continue; } let split = ui.split; let mut cursor = ui.cursor; let scr = ui.screen; let mut changed = true;
        match b.0 {
            SlotRef::Close => { ui.close(); changed = false; if let Some(cs) = cursor.take() { let left = g.0.player.inv.add(&c, cs.item, cs.count, cs.dur); if left > 0 { let p = g.0.player.pos + Vec3::Y; g.0.spawn_drop(p, cs.item, left); } } ui.cursor = None; }
            SlotRef::Resume => { ui.close(); changed = false; }
            SlotRef::SaveQuit => { persist::save_game(&g.0); ui.close(); next.set(AppState::Menu); changed = false; }
            SlotRef::Respawn => { g.0.respawn(); ui.close(); changed = false; }
            SlotRef::Split => { ui.split = !ui.split; }
            SlotRef::Trash => { if let Some(cs) = cursor.take() { let pl = &g.0.player; let pos = pl.eye() + pl.look_dir() * 1.0; g.0.spawn_drop_stack(pos, cs); } }
            SlotRef::Page(d) => { ui.page = (ui.page as i32 + d).max(0) as usize; }
            SlotRef::View(d) => { settings.view = (settings.view + d).clamp(2, 10); st.view = settings.view; }
            SlotRef::Sens(d) => { settings.sens = (settings.sens + d as f32 * 0.2).clamp(0.3, 3.0); }
            SlotRef::Vol(d) => { settings.volume = (settings.volume + d as f32 * 0.1).clamp(0.0, 1.0); }
            SlotRef::Inv(n) => { let mut s = g.0.player.inv.slots[n]; click_slot(&mut s, &mut cursor, split, &c, false, &|_| true); g.0.player.inv.slots[n] = s; if matches!(scr, Screen::Furnace(_) | Screen::Crate(_)) {} }
            SlotRef::Armor(a) => { let mut s = g.0.player.inv.armor[a]; click_slot(&mut s, &mut cursor, false, &c, false, &|it| c.it(it).json.kind == "armor" && c.it(it).json.slot as usize == a); g.0.player.inv.armor[a] = s; }
            SlotRef::Creative(item) => { let max = c.it(item).json.stack.max(1); let left = g.0.player.inv.add(&c, item, max, c.it(item).json.durability); if left == max { ui.toast("Inventaris penuh".into()); } }
            SlotRef::Recipe(ri) => { let r = &c.recipes[ri]; if r.workbench && scr != Screen::Workbench { ui.toast("Butuh Workbench".into()); changed = false; } else if !g.0.craft(ri) { ui.toast("Bahan kurang / tas penuh".into()); changed = false; } }
            SlotRef::FurnaceIn | SlotRef::FurnaceFuel | SlotRef::FurnaceOut => { if let Screen::Furnace(pos) = scr { g.0.be(pos); let kind = b.0; if let Some(BE::Furnace(f)) = g.0.bes.get_mut(&(pos.x, pos.y, pos.z)) { match kind {
                SlotRef::FurnaceIn => click_slot(&mut f.input, &mut cursor, split, &c, false, &|_| true), SlotRef::FurnaceFuel => click_slot(&mut f.fuel, &mut cursor, split, &c, false, &|it| c.fuel.contains_key(&it)), _ => click_slot(&mut f.output, &mut cursor, split, &c, true, &|_| false) } } } }
            SlotRef::Crate(n) => { if let Screen::Crate(pos) = scr { g.0.be(pos); if let Some(BE::Crate(v)) = g.0.bes.get_mut(&(pos.x, pos.y, pos.z)) { let mut s = v[n]; click_slot(&mut s, &mut cursor, split, &c, false, &|_| true); v[n] = s; } } }
        }
        if changed { ui.cursor = cursor; ui.dirty = true; } }
}
/// Perbarui layar furnace tiap 0.5 dtk agar progres terlihat.
pub fn refresh_furnace(mut ui: ResMut<UiState>, time: Res<Time>, mut acc: Local<f32>) { *acc += time.delta_secs(); if *acc > 0.5 { *acc = 0.0; if matches!(ui.screen, Screen::Furnace(_)) { ui.dirty = true; } } }
