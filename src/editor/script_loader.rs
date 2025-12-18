use super::ScriptRegistry;
use bevy::prelude::*;
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

pub struct ScriptLoaderPlugin;

impl Plugin for ScriptLoaderPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ScriptFileWatcher>()
            .add_systems(Update, script_loader_system);
    }
}

#[derive(Resource)]
pub struct ScriptFileWatcher {
    pub watched_files: HashMap<String, SystemTime>,
    pub timer: Timer,
}

impl Default for ScriptFileWatcher {
    fn default() -> Self {
        Self {
            watched_files: HashMap::new(),
            timer: Timer::from_seconds(1.0, TimerMode::Repeating),
        }
    }
}

fn script_loader_system(
    mut script_registry: ResMut<ScriptRegistry>,
    mut watcher: ResMut<ScriptFileWatcher>,
    time: Res<Time>,
) {
    watcher.timer.tick(time.delta());
    if !watcher.timer.finished() {
        return;
    }

    // Iterate over all scripts in registry
    for script in script_registry.scripts.iter_mut() {
        if let Some(path_str) = &script.file_path {
            let path = PathBuf::from(path_str);
            if path.exists() {
                if let Ok(metadata) = std::fs::metadata(&path) {
                    if let Ok(modified) = metadata.modified() {
                        // Check if file is new or modified
                        let should_reload = match watcher.watched_files.get(path_str) {
                            Some(last_modified) => modified > *last_modified,
                            None => true,
                        };

                        if should_reload {
                            // Load content
                            if let Ok(content) = std::fs::read_to_string(&path) {
                                script.python_code = content;
                                watcher.watched_files.insert(path_str.clone(), modified);
                                info!("Reloaded script: {}", path_str);
                            } else {
                                error!("Failed to read script file: {}", path_str);
                            }
                        }
                    }
                }
            }
        }
    }
}
