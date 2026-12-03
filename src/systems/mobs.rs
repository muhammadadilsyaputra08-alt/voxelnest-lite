use bevy::prelude::*;
use rand::Rng;
use crate::components::*;
use crate::resources::*;

pub fn spawn_alpha_mobs(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mobs: Res<MobRegistry>,
) {
    let glb_map = [
        ("meadow_deer", "models/mobs/meadow_deer_rigged.glb#Scene0"),
        ("cluckbird", "models/mobs/cluckbird_rigged.glb#Scene0"),
        ("timber_bear", "models/mobs/timber_bear_rigged.glb#Scene0"),
        ("hollow_walker", "models/mobs/hollow_walker_rigged.glb#Scene0"),
        ("thorn_crawler", "models/mobs/thorn_crawler_rigged.glb#Scene0"),
    ];

    let positions = [
        (Vec3::new(8.0, 40.0, 5.0), "meadow_deer"),
        (Vec3::new(-6.0, 40.0, 10.0), "cluckbird"),
        (Vec3::new(15.0, 40.0, -8.0), "timber_bear"),
        (Vec3::new(-12.0, 40.0, -15.0), "hollow_walker"),
        (Vec3::new(4.0, 40.0, 18.0), "thorn_crawler"),
    ];

    let fallback_mesh = meshes.add(Cuboid::new(0.8, 1.0, 1.2));
    let fallback_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.5, 0.4, 0.3),
        ..default()
    });

    for (pos, id) in positions {
        if let Some(def) = mobs.by_id.get(id) {
            let glb_path = glb_map.iter().find(|(k, _)| *k == id).map(|(_, p)| *p);
            let mut entity = commands.spawn((
                SpatialBundle {
                    transform: Transform::from_translation(pos),
                    ..default()
                },
                MobId(mobs.name_to_id[id]),
                MobStats {
                    health: def.health,
                    max_health: def.health,
                    speed: def.speed,
                    detect_range: def.detect_range,
                    attack_range: def.attack_range,
                    damage: def.damage,
                },
                MobAiState {
                    state: AiState::Wander,
                    home: Some(pos),
                    territory_radius: 12.0,
                    ..default()
                },
                Name::new(def.name.clone()),
            ));

            if let Some(path) = glb_path {
                entity.with_children(|parent| {
                    parent.spawn(SceneBundle {
                        scene: asset_server.load(path),
                        transform: Transform::from_scale(Vec3::splat(0.5)),
                        ..default()
                    });
                });
            } else {
                entity.insert(PbrBundle {
                    mesh: fallback_mesh.clone(),
                    material: fallback_mat.clone(),
                    ..default()
                });
            }
        }
    }
}

pub fn mob_ai_system(
    time: Res<Time>,
    player_query: Query<&Transform, With<Player>>,
    mut mob_query: Query<(&mut Transform, &MobStats, &mut MobAiState, &Name), Without<Player>>,
) {
    let Ok(player_tf) = player_query.get_single() else { return };
    let player_pos = player_tf.translation;
    let mut rng = rand::thread_rng();

    for (mut tf, stats, mut ai, name) in mob_query.iter_mut() {
        let dist = tf.translation.distance(player_pos);
        let mut move_dir = Vec3::ZERO;

        match ai.state {
            AiState::Idle | AiState::Wander => {
                if dist < stats.detect_range {
                    if name.as_str().contains("Deer") || name.as_str().contains("Cluck") {
                        ai.state = AiState::Flee;
                        ai.fear_level += 0.2;
                    } else if name.as_str().contains("Bear") && dist < 6.0 {
                        ai.state = AiState::Chase;
                    } else if name.as_str().contains("Hollow") || name.as_str().contains("Thorn") {
                        ai.state = AiState::Chase;
                        ai.last_seen = Some(player_pos);
                    }
                } else if rng.gen_bool(0.02) {
                    move_dir = Vec3::new(rng.gen_range(-1.0..1.0), 0.0, rng.gen_range(-1.0..1.0));
                }
            }
            AiState::Flee => {
                move_dir = (tf.translation - player_pos).normalize_or_zero();
                if dist > stats.detect_range * 1.5 {
                    ai.state = AiState::Wander;
                    ai.fear_level = (ai.fear_level - 0.05).max(0.0);
                }
            }
            AiState::Chase => {
                let target = ai.last_seen.unwrap_or(player_pos);
                move_dir = (target - tf.translation).normalize_or_zero();
                if dist < stats.attack_range {
                    ai.state = AiState::Attack;
                } else if dist > stats.detect_range * 1.8 {
                    ai.state = AiState::Wander;
                    ai.last_seen = None;
                } else {
                    ai.last_seen = Some(player_pos);
                }
            }
            AiState::Attack => {
                if dist > stats.attack_range * 1.3 {
                    ai.state = AiState::Chase;
                }
            }
            _ => {}
        }

        if move_dir.length_squared() > 0.01 {
            let speed = match ai.state {
                AiState::Flee => stats.speed * 1.4,
                AiState::Chase => stats.speed,
                _ => stats.speed * 0.35,
            };
            tf.translation += move_dir.normalize() * speed * time.delta_seconds();
            // Face movement direction (Y rotation)
            let yaw = move_dir.x.atan2(move_dir.z);
            tf.rotation = Quat::from_rotation_y(yaw);
        }

        if tf.translation.y < 30.0 {
            tf.translation.y = 40.0;
        }
    }
}

/// Placeholder: when AnimationPlayer components appear on GLB scenes,
/// map AiState → clip name (idle / walk / run / attack / sleep / death).
pub fn mob_animation_system(
    mob_query: Query<(&MobAiState, &Children)>,
    // In a full integration we would query AnimationPlayer on descendants
) {
    let _ = mob_query;
    // Future:
    // for (ai, children) in mob_query.iter() {
    //   let clip = match ai.state {
    //     AiState::Idle | AiState::Wander => "idle" or "walk",
    //     AiState::Flee | AiState::Chase => "run",
    //     AiState::Attack => "attack",
    //     AiState::Sleep => "sleep",
    //     _ => "idle",
    //   };
    //   play_clip_on_descendants(children, clip);
    // }
}
