//! WASM-compatible game runtime
//! This binary is completely standalone and does not depend on the main library.
//! It's designed specifically for web deployment.

// Disable the library dependency entirely
#![allow(unused_imports)]

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

// ============================================================================
// SCENE DATA TYPES (duplicated here to avoid library dependency)
// ============================================================================

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ExportedScene {
    pub name: String,
    pub version: String,
    pub settings: SceneSettings,
    pub entities: Vec<ExportedEntity>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct SceneSettings {
    pub background_color: [f32; 4],
    pub ambient_light: [f32; 4],
    pub gravity: [f32; 3],
    pub physics_enabled: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ExportedEntity {
    pub name: String,
    pub parent: Option<String>,
    pub transform: ExportedTransform,
    pub components: Vec<ExportedComponent>,
    #[serde(default)]
    pub children: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct ExportedTransform {
    pub translation: [f32; 3],
    pub rotation: [f32; 4],
    pub scale: [f32; 3],
}

impl ExportedTransform {
    pub fn to_transform(&self) -> Transform {
        Transform {
            translation: Vec3::from_array(self.translation),
            rotation: Quat::from_array(self.rotation),
            scale: Vec3::from_array(self.scale),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(tag = "type")]
pub enum ExportedComponent {
    Sprite {
        texture_path: String,
        color: [f32; 4],
        #[serde(default)]
        anchor: [f32; 2],
    },
    Camera2D,
    Camera3D {
        fov: f32,
        near: f32,
        far: f32,
    },
    #[serde(other)]
    Unknown,
}

// ============================================================================
// MAIN ENTRY POINT
// ============================================================================

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Game".into(),
                resolution: (1280., 720.).into(),
                canvas: Some("#bevy-canvas".into()),
                prevent_default_event_handling: false,
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, setup_runtime)
        .add_systems(Update, handle_input)
        .run();
}

fn setup_runtime(mut commands: Commands) {
    info!("🎮 WASM Game Runtime started");

    // Spawn default 2D camera
    commands.spawn(Camera2dBundle::default());

    // Create a simple welcome message
    commands.spawn(Text2dBundle {
        text: Text::from_section(
            "Game Loaded!\nPress SPACE to continue",
            TextStyle {
                font_size: 40.0,
                color: Color::WHITE,
                ..default()
            },
        )
        .with_justify(JustifyText::Center),
        transform: Transform::from_xyz(0.0, 0.0, 0.0),
        ..default()
    });

    info!("Runtime initialized successfully");
}

fn handle_input(keyboard: Res<ButtonInput<KeyCode>>, mut query: Query<&mut Text>) {
    if keyboard.just_pressed(KeyCode::Space) {
        for mut text in query.iter_mut() {
            text.sections[0].value = "Game is running!".to_string();
        }
    }
}

// ============================================================================
// WASM BINDINGS
// ============================================================================

#[cfg(target_arch = "wasm32")]
mod wasm {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    pub fn set_panic_hook() {
        console_error_panic_hook::set_once();
    }

    #[wasm_bindgen]
    pub fn get_version() -> String {
        env!("CARGO_PKG_VERSION").to_string()
    }
}
