//! Windows Game Runtime
//! Optimized standalone runtime for Windows deployment.

use bevy::prelude::*;
use bevy_rapier2d::prelude as rapier2d;
use bevy_rapier3d::prelude as rapier3d;
use serde::{Deserialize, Serialize};
use std::fs;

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
    Mesh3D {
        mesh_path: String,
        material_path: Option<String>,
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
    RigidBody3D {
        body_type: String,
    },
    Collider3D {
        shape: String,
        size: [f32; 3],
    },
    #[serde(other)]
    Unknown,
}

// ============================================================================
// MAIN
// ============================================================================

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Game".into(),
                resolution: (1280., 720.).into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(rapier3d::RapierPhysicsPlugin::<rapier3d::NoUserData>::default())
        .add_plugins(rapier2d::RapierPhysicsPlugin::<rapier2d::NoUserData>::pixels_per_meter(100.0))
        .add_systems(Startup, setup_game)
        .run();
}

fn setup_game(mut commands: Commands, asset_server: Res<AssetServer>) {
    info!("🎮 Windows Game Runtime started");

    // Try to load scene
    let scene_path = "assets/main.scene";
    match fs::read_to_string(scene_path) {
        Ok(json) => match serde_json::from_str::<ExportedScene>(&json) {
            Ok(scene) => {
                info!("Loading scene: {}", scene.name);
                load_scene(&mut commands, &asset_server, &scene);
            }
            Err(e) => {
                error!("Failed to parse scene: {}", e);
                spawn_default_scene(&mut commands);
            }
        },
        Err(_) => {
            info!("No scene file found, loading default");
            spawn_default_scene(&mut commands);
        }
    }
}

fn spawn_default_scene(commands: &mut Commands) {
    commands.spawn(Camera2dBundle::default());
    commands.spawn(Text2dBundle {
        text: Text::from_section(
            "Game Ready!",
            TextStyle {
                font_size: 48.0,
                color: Color::WHITE,
                ..default()
            },
        )
        .with_justify(JustifyText::Center),
        ..default()
    });
}

fn load_scene(commands: &mut Commands, asset_server: &Res<AssetServer>, scene: &ExportedScene) {
    // Apply settings
    commands.insert_resource(ClearColor(Color::srgba(
        scene.settings.background_color[0],
        scene.settings.background_color[1],
        scene.settings.background_color[2],
        scene.settings.background_color[3],
    )));

    // Spawn entities
    for entity in &scene.entities {
        let mut cmd = commands.spawn((
            entity.transform.to_transform(),
            GlobalTransform::default(),
            Name::new(entity.name.clone()),
        ));

        // Add components
        for component in &entity.components {
            match component {
                ExportedComponent::Camera2D => {
                    cmd.insert(Camera2dBundle::default());
                }
                ExportedComponent::Camera3D { fov, near, far } => {
                    cmd.insert(Camera3dBundle {
                        projection: Projection::Perspective(PerspectiveProjection {
                            fov: *fov,
                            near: *near,
                            far: *far,
                            ..default()
                        }),
                        ..default()
                    });
                }
                ExportedComponent::Sprite {
                    texture_path,
                    color,
                    anchor,
                } => {
                    cmd.insert(SpriteBundle {
                        texture: asset_server.load(texture_path),
                        sprite: Sprite {
                            color: Color::srgba(color[0], color[1], color[2], color[3]),
                            anchor: bevy::sprite::Anchor::Custom(Vec2::from_array(*anchor)),
                            ..default()
                        },
                        ..default()
                    });
                }
                ExportedComponent::RigidBody2D { body_type } => {
                    let rb = match body_type.as_str() {
                        "dynamic" => rapier2d::RigidBody::Dynamic,
                        "kinematic" => rapier2d::RigidBody::KinematicPositionBased,
                        _ => rapier2d::RigidBody::Fixed,
                    };
                    cmd.insert(rb);
                }
                ExportedComponent::Collider2D { shape, size } => {
                    let collider = match shape.as_str() {
                        "circle" => rapier2d::Collider::ball(size[0]),
                        _ => rapier2d::Collider::cuboid(size[0] / 2.0, size[1] / 2.0),
                    };
                    cmd.insert(collider);
                }
                ExportedComponent::RigidBody3D { body_type } => {
                    let rb = match body_type.as_str() {
                        "dynamic" => rapier3d::RigidBody::Dynamic,
                        "kinematic" => rapier3d::RigidBody::KinematicPositionBased,
                        _ => rapier3d::RigidBody::Fixed,
                    };
                    cmd.insert(rb);
                }
                ExportedComponent::Collider3D { shape, size } => {
                    let collider = match shape.as_str() {
                        "sphere" => rapier3d::Collider::ball(size[0]),
                        _ => {
                            rapier3d::Collider::cuboid(size[0] / 2.0, size[1] / 2.0, size[2] / 2.0)
                        }
                    };
                    cmd.insert(collider);
                }
                _ => {}
            }
        }
    }
}
