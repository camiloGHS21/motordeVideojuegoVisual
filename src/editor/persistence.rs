use bevy::prelude::*;
use bevy::scene::serde::{SceneDeserializer, SceneSerializer};
use serde::de::DeserializeSeed;
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;

pub struct PersistencePlugin;

impl Plugin for PersistencePlugin {
    fn build(&self, app: &mut App) {
        app.add_event::<SaveSceneRequest>()
            .add_event::<LoadSceneRequest>()
            .add_event::<NewSceneRequest>()
            .add_systems(
                Update,
                (
                    handle_save_requests,
                    handle_load_requests,
                    handle_new_scene_requests,
                ),
            );
    }
}

#[derive(Event)]
pub struct SaveSceneRequest {
    pub path: PathBuf,
}

#[derive(Event)]
pub struct LoadSceneRequest {
    pub path: PathBuf,
}

#[derive(Event)]
pub struct NewSceneRequest;

// Exclusive system to handle saving (needs World access)
fn handle_save_requests(world: &mut World) {
    let mut save_events = world.resource_mut::<Events<SaveSceneRequest>>();
    let requests: Vec<SaveSceneRequest> = save_events.drain().collect();

    for request in requests {
        let type_registry = world.resource::<AppTypeRegistry>().clone();
        let type_registry = type_registry.read();
        let scene = DynamicScene::from_world(world);

        let serializer = SceneSerializer::new(&scene, &type_registry);
        match ron::ser::to_string_pretty(&serializer, ron::ser::PrettyConfig::default()) {
            Ok(serialized_scene) => {
                if let Ok(mut file) = File::create(&request.path) {
                    if let Err(e) = file.write_all(serialized_scene.as_bytes()) {
                        error!("Failed to write scene file: {:?}", e);
                    } else {
                        info!("Scene saved to {:?}", request.path);
                    }
                } else {
                    error!("Failed to create scene file at {:?}", request.path);
                }
            }
            Err(e) => {
                error!("Failed to serialize scene: {:?}", e);
            }
        }
    }
}

// Exclusive system to handle loading (needs World access)
fn handle_load_requests(world: &mut World) {
    let mut load_events = world.resource_mut::<Events<LoadSceneRequest>>();
    let requests: Vec<LoadSceneRequest> = load_events.drain().collect();

    for request in requests {
        if let Ok(mut file) = File::open(&request.path) {
            let mut contents = String::new();
            if file.read_to_string(&mut contents).is_ok() {
                let scene = {
                    let type_registry = world.resource::<AppTypeRegistry>();
                    let type_registry = type_registry.read();

                    let mut deserializer = ron::de::Deserializer::from_str(&contents).unwrap();
                    let scene_deserializer = SceneDeserializer {
                        type_registry: &type_registry,
                    };

                    scene_deserializer.deserialize(&mut deserializer)
                };

                match scene {
                    Ok(scene) => {
                        let mut scene_entity_map = bevy::ecs::entity::EntityHashMap::default();
                        if let Err(e) = scene.write_to_world(world, &mut scene_entity_map) {
                            error!("Failed to write scene to world: {:?}", e);
                        } else {
                            info!("Scene loaded from {:?}", request.path);
                        }
                    }
                    Err(e) => {
                        error!("Failed to deserialize scene: {:?}", e);
                    }
                }
            } else {
                error!("Failed to read file: {:?}", request.path);
            }
        } else {
            error!("Failed to open file: {:?}", request.path);
        }
    }
}

fn handle_new_scene_requests(world: &mut World) {
    let mut new_scene_events = world.resource_mut::<Events<NewSceneRequest>>();
    let requests: Vec<NewSceneRequest> = new_scene_events.drain().collect();

    if !requests.is_empty() {
        info!("New Scene requested (not fully implemented yet)");
    }
}

use std::io::Read;
