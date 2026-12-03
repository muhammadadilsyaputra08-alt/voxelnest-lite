use bevy::prelude::*;
use crate::components::*;
use crate::resources::*;

pub fn spawn_player(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Player root
    let player = commands
        .spawn((
            SpatialBundle {
                transform: Transform::from_xyz(0.0, 42.0, 0.0),
                ..default()
            },
            Player,
            Health { current: 20.0, max: 20.0 },
            Hunger { current: 20.0, max: 20.0 },
            Name::new("Player"),
        ))
        .id();

    // Try load GLB; also keep a simple capsule for FP visibility if needed
    commands.entity(player).with_children(|parent| {
        parent.spawn(SceneBundle {
            scene: asset_server.load("models/player/player_rigged.glb#Scene0"),
            transform: Transform::from_scale(Vec3::splat(0.45)),
            ..default()
        });
    });

    // First-person camera
    commands.spawn((
        Camera3dBundle {
            transform: Transform::from_xyz(0.0, 43.6, 0.0).looking_to(Vec3::NEG_Z, Vec3::Y),
            ..default()
        },
        PlayerCamera,
        Name::new("PlayerCamera"),
    ));
}

pub fn player_movement(
    time: Res<Time>,
    settings: Res<GameSettings>,
    touch: Res<TouchInputState>,
    keyboard: Res<ButtonInput<KeyCode>>,
    voxel_world: Res<crate::world::VoxelWorld>,
    blocks: Res<BlockRegistry>,
    mut query: Query<&mut Transform, With<Player>>,
    mut cam_query: Query<&mut Transform, (With<PlayerCamera>, Without<Player>)>,
) {
    let Ok(mut transform) = query.get_single_mut() else { return };
    let Ok(mut cam_tf) = cam_query.get_single_mut() else { return };

    let mut direction = Vec3::ZERO;

    if keyboard.pressed(KeyCode::KeyW) || keyboard.pressed(KeyCode::ArrowUp) {
        direction.z -= 1.0;
    }
    if keyboard.pressed(KeyCode::KeyS) || keyboard.pressed(KeyCode::ArrowDown) {
        direction.z += 1.0;
    }
    if keyboard.pressed(KeyCode::KeyA) || keyboard.pressed(KeyCode::ArrowLeft) {
        direction.x -= 1.0;
    }
    if keyboard.pressed(KeyCode::KeyD) || keyboard.pressed(KeyCode::ArrowRight) {
        direction.x += 1.0;
    }

    if touch.left_stick.length() > 0.1 {
        direction.x += touch.left_stick.x;
        direction.z -= touch.left_stick.y;
    }

    if direction.length_squared() > 0.0 {
        direction = direction.normalize();
        let yaw = cam_tf.rotation.to_euler(EulerRot::YXZ).0;
        let forward = Vec3::new(-yaw.sin(), 0.0, -yaw.cos());
        let right = Vec3::new(forward.z, 0.0, -forward.x);
        let move_dir = (forward * -direction.z + right * direction.x).normalize_or_zero();
        let speed = if keyboard.pressed(KeyCode::ShiftLeft) { 8.0 } else { 4.5 };
        transform.translation += move_dir * speed * time.delta_seconds();
    }

    // Gravity + ground
    let feet = transform.translation;
    let below = IVec3::new(
        feet.x.floor() as i32,
        (feet.y - 0.1).floor() as i32,
        feet.z.floor() as i32,
    );
    let on_ground = {
        let id = voxel_world.get_block(below);
        id != 0
            && blocks
                .id_to_name
                .get(&id)
                .and_then(|n| blocks.by_id.get(n))
                .map(|d| d.solid)
                .unwrap_or(false)
    };

    if !on_ground {
        transform.translation.y -= 12.0 * time.delta_seconds();
    } else {
        let ground_y = below.y as f32 + 1.0;
        if transform.translation.y < ground_y {
            transform.translation.y = ground_y;
        }
    }

    if (keyboard.just_pressed(KeyCode::Space) || touch.jump) && on_ground {
        transform.translation.y += 1.1;
    }

    cam_tf.translation = transform.translation + Vec3::new(0.0, 1.6, 0.0);
}

pub fn player_look_touch(
    touch: Res<TouchInputState>,
    settings: Res<GameSettings>,
    mut cam_query: Query<&mut Transform, With<PlayerCamera>>,
) {
    let Ok(mut cam_tf) = cam_query.get_single_mut() else { return };

    if touch.look_delta.length_squared() > 0.0 {
        let (mut yaw, mut pitch, _) = cam_tf.rotation.to_euler(EulerRot::YXZ);
        yaw -= touch.look_delta.x * settings.touch_look_sensitivity;
        pitch -= touch.look_delta.y * settings.touch_look_sensitivity;
        pitch = pitch.clamp(-1.4, 1.4);
        cam_tf.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.0);
    }
}

pub fn update_hunger(
    time: Res<Time>,
    settings: Res<GameSettings>,
    mut stats: ResMut<PlayerStats>,
    mut query: Query<&mut Hunger, With<Player>>,
) {
    if settings.mode != GameMode::Survival {
        return;
    }
    let Ok(mut hunger) = query.get_single_mut() else { return };
    hunger.current = (hunger.current - time.delta_seconds() * 0.02).max(0.0);
    stats.hunger = hunger.current;
    if hunger.current <= 0.0 {
        stats.health = (stats.health - time.delta_seconds() * 0.5).max(0.0);
    }
}
