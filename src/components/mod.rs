use bevy::prelude::*;
use serde::{Deserialize, Serialize};

// ---------- Player ----------
#[derive(Component)]
pub struct Player;

#[derive(Component, Debug, Clone)]
pub struct Health {
    pub current: f32,
    pub max: f32,
}

#[derive(Component, Debug, Clone)]
pub struct Hunger {
    pub current: f32,
    pub max: f32,
}

#[derive(Component)]
pub struct PlayerCamera;

// ---------- World / Blocks ----------
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct BlockId(pub u16);

#[derive(Component)]
pub struct Chunk {
    pub coord: IVec3,
}

#[derive(Component)]
pub struct ChunkMeshNeedsUpdate;

// ---------- Items ----------
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ItemId(pub u16);

#[derive(Component, Debug, Clone)]
pub struct Stack {
    pub item: ItemId,
    pub count: u32,
}

// ---------- Mobs ----------
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MobId(pub u16);

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum MobCategory {
    Passive,
    Neutral,
    Hostile,
}

#[derive(Component, Debug, Clone)]
pub struct MobStats {
    pub health: f32,
    pub max_health: f32,
    pub speed: f32,
    pub detect_range: f32,
    pub attack_range: f32,
    pub damage: f32,
}

#[derive(Component, Debug, Clone, Default)]
pub struct MobAiState {
    pub state: AiState,
    pub target: Option<Entity>,
    pub home: Option<Vec3>,
    pub last_seen: Option<Vec3>,
    pub fear_level: f32,
    pub territory_radius: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AiState {
    #[default]
    Idle,
    Wander,
    Flee,
    Chase,
    Attack,
    Eat,
    Sleep,
}

// ---------- Interaction ----------
#[derive(Component)]
pub struct Interactable;

#[derive(Component)]
pub struct BreakProgress {
    pub progress: f32,
    pub target_hardness: f32,
}

// ---------- UI markers ----------
#[derive(Component)]
pub struct HudRoot;

#[derive(Component)]
pub struct HealthBar;

#[derive(Component)]
pub struct HungerBar;

#[derive(Component)]
pub struct HotbarSlot(pub usize);

#[derive(Component)]
pub struct Crosshair;
