use bevy::prelude::*;
use bevy_rapier2d::prelude as rapier2d;
use bevy_rapier3d::prelude as rapier3d;
use motordeVideojuegoVisual::game;
use motordeVideojuegoVisual::game::export_types::*;
use std::fs;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Game Runtime".into(),
                resolution: (1280., 720.).into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(bevy_obj::ObjPlugin)
        // 3D Physics
        .add_plugins(rapier3d::RapierPhysicsPlugin::<rapier3d::NoUserData>::default())
        // 2D Physics
        .add_plugins(rapier2d::RapierPhysicsPlugin::<rapier2d::NoUserData>::pixels_per_meter(100.0))
        .add_plugins(game::GamePlugin)
        .add_systems(Startup, setup_runtime)
        .run();
}

fn setup_runtime(mut commands: Commands, asset_server: Res<AssetServer>) {
    info!("Runtime started. Loading main scene...");

    let scene_path = "assets/main.scene";
    let scene_json = match fs::read_to_string(scene_path) {
        Ok(json) => json,
        Err(e) => {
            error!("Failed to read scene file {}: {}", scene_path, e);
            return;
        }
    };

    let scene: ExportedScene = match serde_json::from_str(&scene_json) {
        Ok(s) => s,
        Err(e) => {
            error!("Failed to deserialize scene: {}", e);
            return;
        }
    };

    info!("Loading scene: {} (v{})", scene.name, scene.version);

    // Apply scene settings
    commands.insert_resource(ClearColor(Color::srgba(
        scene.settings.background_color[0],
        scene.settings.background_color[1],
        scene.settings.background_color[2],
        scene.settings.background_color[3],
    )));
    commands.insert_resource(AmbientLight {
        color: Color::srgba(
            scene.settings.ambient_light[0],
            scene.settings.ambient_light[1],
            scene.settings.ambient_light[2],
            scene.settings.ambient_light[3],
        ),
        brightness: 1.0,
    });

    // Reconstruct entities
    let mut entity_map = std::collections::HashMap::new();

    // First pass: spawn all entities with transforms
    for exported_entity in &scene.entities {
        let entity = commands
            .spawn((
                exported_entity.transform.to_transform(),
                GlobalTransform::default(),
                Name::new(exported_entity.name.clone()),
            ))
            .id();

        entity_map.insert(exported_entity.name.clone(), entity);
    }

    // Second pass: set up hierarchy and components
    for exported_entity in &scene.entities {
        let entity = *entity_map.get(&exported_entity.name).unwrap();

        // Parent/Child
        if let Some(parent_name) = &exported_entity.parent {
            if let Some(parent_entity) = entity_map.get(parent_name) {
                commands.entity(entity).set_parent(*parent_entity);
            }
        }

        // Components
        for component in &exported_entity.components {
            match component {
                ExportedComponent::Sprite {
                    texture_path,
                    color,
                    anchor,
                } => {
                    commands.entity(entity).insert(SpriteBundle {
                        texture: asset_server.load(texture_path),
                        sprite: Sprite {
                            color: Color::srgba(color[0], color[1], color[2], color[3]),
                            anchor: bevy::sprite::Anchor::Custom(Vec2::from_array(*anchor)),
                            ..default()
                        },
                        ..default()
                    });
                }
                ExportedComponent::Mesh3D {
                    mesh_path,
                    material_path: _,
                } => {
                    commands.entity(entity).insert(PbrBundle {
                        mesh: asset_server.load(mesh_path),
                        ..default()
                    });
                }
                ExportedComponent::Camera3D { fov, near, far } => {
                    commands.entity(entity).insert(Camera3dBundle {
                        projection: Projection::Perspective(PerspectiveProjection {
                            fov: *fov,
                            near: *near,
                            far: *far,
                            ..default()
                        }),
                        ..default()
                    });
                }
                ExportedComponent::Camera2D => {
                    commands.entity(entity).insert(Camera2dBundle::default());
                }
                ExportedComponent::RigidBody2D { body_type } => {
                    let rb_type = match body_type.as_str() {
                        "dynamic" => rapier2d::RigidBody::Dynamic,
                        "kinematic" => rapier2d::RigidBody::KinematicPositionBased,
                        _ => rapier2d::RigidBody::Fixed,
                    };
                    commands.entity(entity).insert(rb_type);
                }
                ExportedComponent::Collider2D { shape, size } => {
                    let collider = match shape.as_str() {
                        "circle" => rapier2d::Collider::ball(size[0]),
                        _ => rapier2d::Collider::cuboid(size[0] / 2.0, size[1] / 2.0),
                    };
                    commands.entity(entity).insert(collider);
                }
                ExportedComponent::RigidBody3D { body_type } => {
                    let rb_type = match body_type.as_str() {
                        "dynamic" => rapier3d::RigidBody::Dynamic,
                        "kinematic" => rapier3d::RigidBody::KinematicPositionBased,
                        _ => rapier3d::RigidBody::Fixed,
                    };
                    commands.entity(entity).insert(rb_type);
                }
                ExportedComponent::Collider3D { shape, size } => {
                    let collider = match shape.as_str() {
                        "sphere" => rapier3d::Collider::ball(size[0]),
                        _ => {
                            rapier3d::Collider::cuboid(size[0] / 2.0, size[1] / 2.0, size[2] / 2.0)
                        }
                    };
                    commands.entity(entity).insert(collider);
                }
                _ => {
                    warn!(
                        "Component reconstruction not yet implemented for {:?}",
                        component
                    );
                }
            }
        }
    }
}
