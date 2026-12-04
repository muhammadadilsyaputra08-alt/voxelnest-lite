use std::path::PathBuf;
use voxelnest_core::game::Game;
pub fn save_dir() -> PathBuf {
    #[cfg(target_os = "android")] { if let Some(app) = bevy::android::ANDROID_APP.get() { if let Some(p) = app.internal_data_path() { return p; } } PathBuf::from("/data/local/tmp") }
    #[cfg(not(target_os = "android"))] { PathBuf::from("saves") }
}
pub fn save_path() -> PathBuf { save_dir().join("world.vnl") }
pub fn has_save() -> bool { save_path().exists() }
pub fn save_game(g: &Game) { let d = save_dir(); let _ = std::fs::create_dir_all(&d); let tmp = d.join("world.vnl.tmp"); if std::fs::write(&tmp, voxelnest_core::save::serialize(g)).is_ok() { let _ = std::fs::rename(&tmp, save_path()); } }
pub fn load_game(c: std::sync::Arc<voxelnest_core::content::Content>) -> Option<Game> { let d = std::fs::read(save_path()).ok()?; voxelnest_core::save::deserialize(c, &d).ok() }
