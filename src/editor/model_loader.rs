//! 3D Model Loader Module
//! Supports loading GLTF/GLB and OBJ format models

use bevy::prelude::*;

use serde::{Deserialize, Serialize};

/// Component that marks an entity as a 3D model loader
#[derive(Component, Default, Reflect, Clone, Serialize, Deserialize)]
#[reflect(Component)]
pub struct ModelLoader {
    /// Path to the model file (relative to assets folder)
    pub model_path: String,
    /// Scale of the model
    pub scale: f32,
    /// Whether the model has been loaded
    pub loaded: bool,
    /// Flip model on Y axis (some models are upside down)
    pub flip_y: bool,
}

impl ModelLoader {
    pub fn new(path: &str) -> Self {
        Self {
            model_path: path.to_string(),
            scale: 1.0,
            loaded: false,
            flip_y: false,
        }
    }
}

/// Marker component for loaded model scene
#[derive(Component)]
pub struct LoadedModelScene;

/// Plugin for 3D model loading functionality
pub struct ModelLoaderPlugin;

impl Plugin for ModelLoaderPlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<ModelLoader>()
            .add_systems(Update, model_loader_system);
    }
}

/// System that handles loading 3D models
fn model_loader_system(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut query: Query<(Entity, &mut ModelLoader), Changed<ModelLoader>>,
) {
    for (entity, mut loader) in query.iter_mut() {
        if loader.model_path.is_empty() || loader.loaded {
            continue;
        }

        // Clone path to avoid borrow conflict
        let path = loader.model_path.clone();
        let scale = loader.scale;
        let flip_y = loader.flip_y;

        // Determine format based on extension
        if path.ends_with(".gltf") || path.ends_with(".glb") {
            // Load GLTF/GLB model
            let scene_handle: Handle<Scene> = asset_server.load(format!("{}#Scene0", path));

            commands.entity(entity).with_children(|parent| {
                parent.spawn((
                    SceneBundle {
                        scene: scene_handle,
                        transform: Transform::from_scale(Vec3::splat(scale)).with_rotation(
                            if flip_y {
                                Quat::from_rotation_x(std::f32::consts::PI)
                            } else {
                                Quat::IDENTITY
                            },
                        ),
                        ..default()
                    },
                    LoadedModelScene,
                ));
            });

            loader.loaded = true;
            bevy::log::info!("Loaded GLTF model: {}", path);
        } else if path.ends_with(".obj") {
            // Load OBJ model using bevy_obj
            let mesh_handle: Handle<Mesh> = asset_server.load(path.clone());

            commands.entity(entity).with_children(|parent| {
                parent.spawn((
                    PbrBundle {
                        mesh: mesh_handle,
                        transform: Transform::from_scale(Vec3::splat(scale)).with_rotation(
                            if flip_y {
                                Quat::from_rotation_x(std::f32::consts::PI)
                            } else {
                                Quat::IDENTITY
                            },
                        ),
                        material: Handle::default(),
                        ..default()
                    },
                    LoadedModelScene,
                ));
            });

            loader.loaded = true;
            bevy::log::info!("Loaded OBJ model: {}", path);
        } else {
            bevy::log::warn!("Unsupported model format: {}", path);
        }
    }
}

/// Inspector UI for ModelLoader component
pub fn model_loader_inspector(
    ui: &mut bevy_egui::egui::Ui,
    loader: &mut ModelLoader,
    commands: &mut Commands,
    entity: Entity,
) {
    ui.collapsing("🎭 3D Model", |ui| {
        ui.horizontal(|ui| {
            ui.label("Path:");
            ui.text_edit_singleline(&mut loader.model_path);
        });

        ui.horizontal(|ui| {
            ui.label("Scale:");
            ui.add(
                bevy_egui::egui::DragValue::new(&mut loader.scale)
                    .speed(0.1)
                    .range(0.01..=100.0),
            );
        });

        ui.checkbox(&mut loader.flip_y, "Flip Y");

        ui.horizontal(|ui| {
            if ui.button("📂 Browse...").clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("3D Models", &["gltf", "glb", "obj"])
                    .pick_file()
                {
                    // Get relative path to assets folder
                    if let Some(file_name) = path.file_name() {
                        loader.model_path = file_name.to_string_lossy().to_string();
                        loader.loaded = false; // Trigger reload
                    }
                }
            }

            if ui.button("🔄 Reload").clicked() {
                loader.loaded = false;
            }
        });

        if loader.loaded {
            ui.colored_label(bevy_egui::egui::Color32::GREEN, "✓ Model loaded");
        } else if !loader.model_path.is_empty() {
            ui.colored_label(bevy_egui::egui::Color32::YELLOW, "⏳ Loading...");
        }

        if ui.button("🗑️ Remove").clicked() {
            commands.entity(entity).remove::<ModelLoader>();
            // Also remove child scene
            // Note: This is simplified - may need to iterate children
        }
    });
}
