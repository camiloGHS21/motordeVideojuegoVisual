//! WASM Game Runtime
//! Standalone runtime for web deployment of games created with the Visual Game Engine.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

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

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ExportedTransform {
    #[serde(default = "default_translation")]
    pub translation: [f32; 3],
    #[serde(default = "default_rotation")]
    pub rotation: [f32; 4],
    #[serde(default = "default_scale")]
    pub scale: [f32; 3],
}

fn default_translation() -> [f32; 3] {
    [0.0, 0.0, 0.0]
}
fn default_rotation() -> [f32; 4] {
    [0.0, 0.0, 0.0, 1.0]
}
fn default_scale() -> [f32; 3] {
    [1.0, 1.0, 1.0]
}

impl Default for ExportedTransform {
    fn default() -> Self {
        Self {
            translation: default_translation(),
            rotation: default_rotation(),
            scale: default_scale(),
        }
    }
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
        #[serde(default = "default_color")]
        color: [f32; 4],
        #[serde(default)]
        anchor: [f32; 2],
    },
    Camera2D,
    Camera3D {
        #[serde(default = "default_fov")]
        fov: f32,
        #[serde(default = "default_near")]
        near: f32,
        #[serde(default = "default_far")]
        far: f32,
    },
    #[serde(other)]
    Unknown,
}

fn default_color() -> [f32; 4] {
    [1.0, 1.0, 1.0, 1.0]
}
fn default_fov() -> f32 {
    0.785
}
fn default_near() -> f32 {
    0.1
}
fn default_far() -> f32 {
    1000.0
}

// ============================================================================
// GAME STATE
// ============================================================================

#[derive(Resource, Default)]
struct GameState {
    scene_loaded: bool,
    scene_name: String,
}

// ============================================================================
// MAIN ENTRY POINT
// ============================================================================

fn main() {
    // Set panic hook for better error messages in browser console
    console_error_panic_hook::set_once();

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Game".into(),
                resolution: (1280., 720.).into(),
                canvas: Some("#bevy-canvas".into()),
                prevent_default_event_handling: false,
                fit_canvas_to_parent: true,
                ..default()
            }),
            ..default()
        }))
        .init_resource::<GameState>()
        .add_systems(Startup, setup_game)
        .add_systems(Update, (handle_input, update_ui))
        .run();
}

fn setup_game(mut commands: Commands, mut game_state: ResMut<GameState>) {
    info!("🎮 WASM Game Runtime v{}", env!("CARGO_PKG_VERSION"));

    // Spawn 2D camera
    commands.spawn(Camera2dBundle::default());

    // Set background color
    commands.insert_resource(ClearColor(Color::srgba(0.05, 0.05, 0.1, 1.0)));

    // Welcome text
    commands.spawn((
        Text2dBundle {
            text: Text::from_section(
                "🎮 Game Ready\nPress SPACE to start",
                TextStyle {
                    font_size: 48.0,
                    color: Color::WHITE,
                    ..default()
                },
            )
            .with_justify(JustifyText::Center),
            transform: Transform::from_xyz(0.0, 50.0, 0.0),
            ..default()
        },
        MainText,
    ));

    // Version info
    commands.spawn(Text2dBundle {
        text: Text::from_section(
            format!("Runtime v{}", env!("CARGO_PKG_VERSION")),
            TextStyle {
                font_size: 16.0,
                color: Color::srgba(0.5, 0.5, 0.5, 0.8),
                ..default()
            },
        )
        .with_justify(JustifyText::Center),
        transform: Transform::from_xyz(0.0, -200.0, 0.0),
        ..default()
    });

    game_state.scene_name = "Default Scene".to_string();

    info!("Game initialized successfully");
}

#[derive(Component)]
struct MainText;

fn handle_input(keyboard: Res<ButtonInput<KeyCode>>, mut game_state: ResMut<GameState>) {
    if keyboard.just_pressed(KeyCode::Space) {
        game_state.scene_loaded = true;
        info!("Scene activated!");
    }

    if keyboard.just_pressed(KeyCode::Escape) {
        info!("Escape pressed");
    }
}

fn update_ui(game_state: Res<GameState>, mut query: Query<&mut Text, With<MainText>>) {
    if game_state.is_changed() && game_state.scene_loaded {
        for mut text in query.iter_mut() {
            text.sections[0].value = "🎮 Game Running!\nEnjoy playing".to_string();
            text.sections[0].style.color = Color::srgba(0.3, 1.0, 0.3, 1.0);
        }
    }
}

// ============================================================================
// WASM BINDINGS - Called from JavaScript
// ============================================================================

/// Set panic hook for better error messages
#[wasm_bindgen]
pub fn set_panic_hook() {
    console_error_panic_hook::set_once();
}

/// Get runtime version
#[wasm_bindgen]
pub fn get_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// Log a message to the browser console
#[wasm_bindgen]
pub fn log_message(msg: &str) {
    web_sys::console::log_1(&msg.into());
}
