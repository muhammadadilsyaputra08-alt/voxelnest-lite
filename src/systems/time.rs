use bevy::prelude::*;
use crate::resources::*;

pub fn update_time_of_day(
    time: Res<Time>,
    mut tod: ResMut<TimeOfDay>,
    mut sun_query: Query<&mut Transform, With<DirectionalLight>>,
    mut ambient: ResMut<AmbientLight>,
) {
    tod.time = (tod.time + time.delta_seconds() / tod.day_length_secs) % 1.0;

    // Sun position
    let angle = tod.time * std::f32::consts::TAU;
    if let Ok(mut sun_tf) = sun_query.get_single_mut() {
        sun_tf.translation = Vec3::new(angle.cos() * 80.0, angle.sin().abs() * 100.0 + 20.0, 30.0);
        sun_tf.look_at(Vec3::ZERO, Vec3::Y);
    }

    // Ambient brightness
    let day_factor = (tod.time - 0.25).abs().min((tod.time - 0.75).abs());
    let brightness = if tod.time > 0.2 && tod.time < 0.7 {
        0.4
    } else {
        0.08
    };
    ambient.brightness = brightness;
}
