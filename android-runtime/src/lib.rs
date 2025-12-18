//! Android Game Runtime
//! Optimized library for Android deployment.

use bevy::prelude::*;
use bevy::window::WindowMode;
use bevy_rapier2d::prelude as rapier2d;
use serde::{Deserialize, Serialize};

// ============================================================================
// SCENE DATA TYPES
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
    #[serde(default = "default_bg_color")]
    pub background_color: [f32; 4],
    #[serde(default = "default_ambient")]
    pub ambient_light: [f32; 4],
    #[serde(default)]
    pub gravity: [f32; 3],
    #[serde(default)]
    pub physics_enabled: bool,
}

fn default_bg_color() -> [f32; 4] {
    [0.1, 0.1, 0.15, 1.0]
}
fn default_ambient() -> [f32; 4] {
    [1.0, 1.0, 1.0, 0.3]
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ExportedEntity {
    pub name: String,
    pub parent: Option<String>,
    pub transform: ExportedTransform,
    #[serde(default)]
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
        anchor: [f32; 2],
    },
    Camera2D,
    Camera3D {
        fov: f32,
        near: f32,
        far: f32,
    },
    RigidBody2D {
        body_type: String,
    },
    Collider2D {
        shape: String,
        size: [f32; 2],
    },
    #[serde(other)]
    Unknown,
}

// Android entry point using bevy_main macro
#[bevy_main]
fn main() {
    // Initialize Android logging
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("BevyGame"),
    );

    log::info!("🎮 Android Game Runtime starting...");

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Game".into(),
                resizable: false,
                mode: WindowMode::BorderlessFullscreen,
                ..default()
            }),
            ..default()
        }))
        .add_plugins(rapier2d::RapierPhysicsPlugin::<rapier2d::NoUserData>::pixels_per_meter(100.0))
        .add_systems(Startup, setup_game)
        .add_systems(Update, handle_touch)
        .run();
}

fn setup_game(mut commands: Commands) {
    log::info!("Setting up game...");

    // Spawn 2D camera
    commands.spawn(Camera2dBundle::default());

    // Set background
    commands.insert_resource(ClearColor(Color::srgba(0.05, 0.05, 0.1, 1.0)));

    // Welcome text
    commands.spawn(Text2dBundle {
        text: Text::from_section(
            "🎮 Game Ready!\nTap to play",
            TextStyle {
                font_size: 48.0,
                color: Color::WHITE,
                ..default()
            },
        )
        .with_justify(JustifyText::Center),
        ..default()
    });

    log::info!("Game setup complete");
}

fn handle_touch(touches: Res<Touches>, mut query: Query<&mut Text>) {
    for touch in touches.iter_just_pressed() {
        log::info!("Touch at: {:?}", touch.position());
        for mut text in query.iter_mut() {
            text.sections[0].value = "🎮 Playing!".to_string();
            text.sections[0].style.color = Color::srgba(0.3, 1.0, 0.3, 1.0);
        }
    }
}
