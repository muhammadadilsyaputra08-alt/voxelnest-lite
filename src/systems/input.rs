use bevy::prelude::*;
use bevy::input::touch::TouchPhase;
use crate::resources::*;

/// Touch mapping optimized for landscape Android:
/// - Left zone (~35%): virtual joystick
/// - Right zone bottom: DIG / PLACE / JUMP / INV buttons
/// - Right zone upper: look drag
pub fn handle_touch_input(
    mut touch_events: EventReader<TouchInput>,
    mut state: ResMut<TouchInputState>,
    windows: Query<&Window>,
) {
    let Ok(window) = windows.get_single() else { return };
    let width = window.width();
    let height = window.height();
    let left_zone = width * 0.35;
    let btn_zone_left = width * 0.72;
    let btn_h = 70.0;

    state.primary_action = false;
    state.secondary_action = false;
    state.jump = false;
    state.inventory_toggle = false;
    state.look_delta = Vec2::ZERO;

    for event in touch_events.read() {
        let pos = event.position;
        // Bevy touch Y is from top; convert if needed — use as-is relative
        let from_bottom = height - pos.y;

        match event.phase {
            TouchPhase::Started | TouchPhase::Moved => {
                if pos.x < left_zone {
                    let center = Vec2::new(left_zone * 0.5, height * 0.72);
                    let delta = (pos - center) / (left_zone * 0.4);
                    state.left_stick = delta.clamp_length_max(1.0);
                } else if pos.x > btn_zone_left && from_bottom < btn_h * 4.5 {
                    // Action button column (bottom-right)
                    let idx = (from_bottom / btn_h).floor() as i32;
                    match idx {
                        0 => state.primary_action = true,   // DIG
                        1 => state.secondary_action = true, // PLACE
                        2 => state.jump = true,
                        3 => state.inventory_toggle = true,
                        _ => {}
                    }
                } else {
                    // Look
                    state.look_delta = Vec2::new(
                        (pos.x - width * 0.65) * 0.008,
                        (pos.y - height * 0.4) * 0.008,
                    );
                }
            }
            TouchPhase::Ended | TouchPhase::Canceled => {
                if pos.x < left_zone {
                    state.left_stick = Vec2::ZERO;
                }
            }
            _ => {}
        }
    }
}

pub fn inventory_hotbar_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut stats: ResMut<PlayerStats>,
) {
    for (i, key) in [
        KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3,
        KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6,
        KeyCode::Digit7, KeyCode::Digit8, KeyCode::Digit9,
    ]
    .iter()
    .enumerate()
    {
        if keyboard.just_pressed(*key) {
            stats.selected_slot = i;
        }
    }
}
