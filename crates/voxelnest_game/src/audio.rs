use crate::*;
use bevy::audio::{AudioSink, AudioSinkPlayback, PlaybackMode, Volume};
pub const SOUND_NAMES: [&str; 23] = ["splash", "ui_click", "craft", "pickup", "eat", "drink", "hurt_player", "death_player", "door_open", "door_close", "bow_shot", "arrow_hit", "furnace_loop", "echo_ping", "chime", "pulse_hum", "memory_note", "howler_call", "bear_roar", "amb_wind", "amb_forest", "amb_night", "amb_cave"];
#[derive(Component)] struct AmbientLoop(&'static str);
pub struct AudioPlugin;
impl Plugin for AudioPlugin { fn build(&self, app: &mut App) { app.add_systems(OnEnter(AppState::Playing), spawn_ambient).add_systems(OnExit(AppState::Playing), despawn_ambient).add_systems(Update, (play_sfx, ambient_mix).run_if(in_state(AppState::Playing))); } }
fn spawn_ambient(mut commands: Commands, gfx: Res<Gfx>) { for n in ["amb_wind", "amb_forest", "amb_night", "amb_cave"] { if let Some(h) = gfx.sounds.get(n) { commands.spawn((AudioPlayer::new(h.clone()), PlaybackSettings { mode: PlaybackMode::Loop, volume: Volume::Linear(0.0), ..default() }, AmbientLoop(match n { "amb_wind" => "amb_wind", "amb_forest" => "amb_forest", "amb_night" => "amb_night", _ => "amb_cave" }))); } } }
fn despawn_ambient(mut commands: Commands, q: Query<Entity, With<AmbientLoop>>) { for e in &q { commands.entity(e).despawn(); } }
fn play_sfx(mut commands: Commands, mut ev: EventReader<SfxEvent>, gfx: Res<Gfx>, g: Res<GameRes>, settings: Res<Settings>) {
    let ear = g.0.player.eye(); let mut n = 0;
    for e in ev.read() { let Some(h) = gfx.sounds.get(&e.name) else { continue }; let d = ear.distance(e.pos); if d > 36.0 || n > 10 { continue; } n += 1;
        let v = (1.0 - d / 36.0).powf(1.5) * e.vol * settings.volume; if v < 0.01 { continue; }
        commands.spawn((AudioPlayer::new(h.clone()), PlaybackSettings { mode: PlaybackMode::Despawn, volume: Volume::Linear(v), ..default() })); }
}
fn ambient_mix(mut q: Query<(&AmbientLoop, &mut AudioSink)>, g: Res<GameRes>, settings: Res<Settings>) {
    let p = &g.0.player; let exposed = g.0.world.sky_exposed(p.pos.x.floor() as i32, p.pos.y.floor() as i32, p.pos.z.floor() as i32, &g.0.c); let day = g.0.daylight(); let deep = !exposed && p.pos.y < 30.0;
    for (a, mut s) in &mut q { let v = match a.0 { "amb_wind" => if exposed { 0.18 + 0.3 * g.0.wind } else { 0.04 }, "amb_forest" => if exposed { 0.35 * day } else { 0.0 }, "amb_night" => if exposed { 0.35 * (1.0 - day) } else { 0.0 }, _ => if deep { 0.45 } else { 0.0 } }; s.set_volume(Volume::Linear(v * settings.volume)); }
}
