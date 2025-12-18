use bevy::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Component, Default, Reflect, Clone, Serialize, Deserialize)]
#[reflect(Component)]
pub struct ObjectTag(pub String);

#[derive(Component, Default, Reflect, Clone, Serialize, Deserialize)]
#[reflect(Component)]
pub struct ObjectLayer(pub String);

#[derive(Resource, Serialize, Deserialize)]
pub struct TagRegistry {
    pub tags: Vec<String>,
}

impl Default for TagRegistry {
    fn default() -> Self {
        Self {
            tags: vec![
                "Untagged".to_string(),
                "Player".to_string(),
                "Enemy".to_string(),
                "MainCamera".to_string(),
                "GameController".to_string(),
            ],
        }
    }
}

#[derive(Resource, Serialize, Deserialize)]
pub struct LayerRegistry {
    pub layers: Vec<String>,
}

impl Default for LayerRegistry {
    fn default() -> Self {
        Self {
            layers: vec![
                "Default".to_string(),
                "TransparentFX".to_string(),
                "Ignore Raycast".to_string(),
                "Water".to_string(),
                "UI".to_string(),
            ],
        }
    }
}

pub struct SceneMetadataPlugin;

impl Plugin for SceneMetadataPlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<ObjectTag>()
            .register_type::<ObjectLayer>()
            .init_resource::<TagRegistry>()
            .init_resource::<LayerRegistry>();
    }
}
