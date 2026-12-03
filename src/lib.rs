//! VoxelNest Lite — 3D Voxel Sandbox (Survival / Creative)
//! Target: Android (landscape, offline, touch)
//! Engine: Bevy ECS
//!
//! Alpha scope follows PRD v0.2.0 Asset-Aligned + asset pack v03 alpha_core flags.
//! Version: 0.5.0

use bevy::prelude::*;
use bevy::window::{WindowMode, WindowResolution};

mod components;
mod resources;
mod systems;
mod ui;
mod world;
mod data;

use components::*;
use resources::*;
use systems::*;
use ui::*;
use world::*;
use data::*;

#[bevy_main]
pub fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "VoxelNest Lite".into(),
                        resolution: WindowResolution::new(1280., 720.),
                        resizable: true,
                        mode: WindowMode::Windowed,
                        ..default()
                    }),
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
        )
        .init_state::<GameState>()
        .insert_resource(ClearColor(Color::srgb(0.45, 0.65, 0.95)))
        .insert_resource(AmbientLight {
            color: Color::WHITE,
            brightness: 0.35,
        })
        // Resources
        .init_resource::<BlockRegistry>()
        .init_resource::<ItemRegistry>()
        .init_resource::<MobRegistry>()
        .init_resource::<PlayerStats>()
        .init_resource::<Inventory>()
        .init_resource::<GameSettings>()
        .init_resource::<WorldSeed>()
        .init_resource::<TimeOfDay>()
        .init_resource::<TouchInputState>()
        .init_resource::<VoxelWorld>()
        .insert_resource(RecipeBook::load_default())
        // Start in Playing for Alpha
        .insert_state(GameState::Playing)
        // Startup
        .add_systems(
            Startup,
            (
                load_registries,
                setup_lighting,
                setup_ui,
                generate_initial_world,
                spawn_player,
                spawn_alpha_mobs,
            )
                .chain(),
        )
        // Update
        .add_systems(
            Update,
            (
                update_time_of_day,
                handle_touch_input,
                (
                    player_movement,
                    player_look_touch,
                    block_interaction,
                    remesh_dirty_chunks,
                    update_hunger,
                    inventory_hotbar_input,
                    crafting_input,
                    save_world,
                    load_world_hotkey,
                    mob_ai_system,
                    mob_animation_system,
                    update_hud,
                )
                    .run_if(in_state(GameState::Playing)),
                ui_button_system,
            ),
        )
        .run();
}

#[derive(States, Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    #[default]
    MainMenu,
    Playing,
    Paused,
    InventoryScreen,
    CraftingScreen,
}
