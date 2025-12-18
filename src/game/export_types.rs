use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A serializable entity for export
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct ExportedEntity {
    /// Entity name
    pub name: String,
    /// Parent entity name (if any)
    pub parent: Option<String>,
    /// Transform data
    pub transform: ExportedTransform,
    /// Components attached to this entity
    pub components: Vec<ExportedComponent>,
    /// Children entity names
    pub children: Vec<String>,
}

/// Serializable transform
#[derive(Clone, Serialize, Deserialize, Debug, Default)]
pub struct ExportedTransform {
    pub position: [f32; 3],
    pub rotation: [f32; 4], // Quaternion
    pub scale: [f32; 3],
}

impl From<&Transform> for ExportedTransform {
    fn from(t: &Transform) -> Self {
        Self {
            position: t.translation.to_array(),
            rotation: t.rotation.to_array(),
            scale: t.scale.to_array(),
        }
    }
}

impl ExportedTransform {
    pub fn to_transform(&self) -> Transform {
        Transform {
            translation: Vec3::from_array(self.position),
            rotation: Quat::from_array(self.rotation),
            scale: Vec3::from_array(self.scale),
        }
    }
}

/// Component types that can be exported
#[derive(Clone, Serialize, Deserialize, Debug)]
pub enum ExportedComponent {
    // 3D Components
    Mesh3D {
        mesh_path: String,
        material_path: Option<String>,
    },
    PointLight {
        color: [f32; 4],
        intensity: f32,
        range: f32,
    },
    Camera3D {
        fov: f32,
        near: f32,
        far: f32,
    },
    // 2D Components
    Sprite {
        texture_path: String,
        color: [f32; 4],
        anchor: [f32; 2],
    },
    Camera2D,
    Tilemap {
        tileset_path: String,
        width: u32,
        height: u32,
        tile_size: [f32; 2],
        data: Vec<Option<u32>>,
    },
    // Physics
    RigidBody3D {
        body_type: String, // "dynamic", "static", "kinematic"
    },
    Collider3D {
        shape: String,
        size: [f32; 3],
    },
    RigidBody2D {
        body_type: String,
    },
    Collider2D {
        shape: String,
        size: [f32; 2],
    },
    // Animation
    SpriteAnimator {
        spritesheet_path: String,
        animations: HashMap<String, ExportedSpriteAnimation>,
        default_animation: Option<String>,
    },
    SkeletonInstance {
        skeleton_path: String,
        skin: Option<String>,
        animations: Vec<String>,
    },
    // Audio
    AudioSource {
        audio_path: String,
        volume: f32,
        looping: bool,
        spatial: bool,
    },
    // UI
    UICanvas,
    UIButton {
        text: String,
        on_click_event: Option<String>,
    },
    UILabel {
        text: String,
        font_size: f32,
    },
    // Game Logic
    Script {
        script_path: String,
        properties: HashMap<String, String>,
    },
    // Custom data
    Custom {
        type_name: String,
        data: String, // JSON serialized
    },
}

/// Exported sprite animation data
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct ExportedSpriteAnimation {
    pub name: String,
    pub frame_indices: Vec<usize>,
    pub frame_duration: f32,
    pub looping: bool,
}

/// A complete exported scene
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct ExportedScene {
    /// Scene name
    pub name: String,
    /// Scene version
    pub version: String,
    /// All entities
    pub entities: Vec<ExportedEntity>,
    /// Referenced asset paths
    pub assets: Vec<String>,
    /// Scene settings
    pub settings: SceneSettings,
}

impl Default for ExportedScene {
    fn default() -> Self {
        Self {
            name: "Untitled".to_string(),
            version: "1.0".to_string(),
            entities: Vec::new(),
            assets: Vec::new(),
            settings: SceneSettings::default(),
        }
    }
}

/// Scene-level settings
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct SceneSettings {
    pub background_color: [f32; 4],
    pub ambient_light: [f32; 4],
    pub gravity_2d: [f32; 2],
    pub gravity_3d: [f32; 3],
}

impl Default for SceneSettings {
    fn default() -> Self {
        Self {
            background_color: [0.1, 0.1, 0.1, 1.0],
            ambient_light: [0.3, 0.3, 0.3, 1.0],
            gravity_2d: [0.0, -980.0],
            gravity_3d: [0.0, -9.81, 0.0],
        }
    }
}
