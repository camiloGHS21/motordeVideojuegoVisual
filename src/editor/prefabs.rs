// Prefab System - Reusable entity templates
// Similar to Unity Prefabs / Godot Packed Scenes

use bevy::prelude::*;
use bevy_egui::egui;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ============================================================================
// PREFAB COMPONENT
// ============================================================================

/// Marks an entity as a prefab instance
#[derive(Component, Clone)]
pub struct PrefabInstance {
    pub prefab_id: String,
    pub is_prefab_root: bool,
}

/// Resource storing all loaded prefabs
#[derive(Resource, Default)]
pub struct PrefabRegistry {
    pub prefabs: HashMap<String, PrefabData>,
}

// ============================================================================
// PREFAB DATA STRUCTURE
// ============================================================================

#[derive(Clone, Serialize, Deserialize)]
pub struct PrefabData {
    pub name: String,
    pub id: String,
    pub description: String,
    pub icon_path: String,
    pub entities: Vec<PrefabEntity>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct PrefabEntity {
    pub name: String,
    pub is_root: bool,
    pub parent_index: Option<usize>,
    pub components: PrefabComponents,
}

#[derive(Clone, Serialize, Deserialize, Default)]
pub struct PrefabComponents {
    // Transform
    pub position: Option<[f32; 3]>,
    pub rotation: Option<[f32; 4]>, // Quaternion
    pub scale: Option<[f32; 3]>,

    // 3D Mesh
    pub mesh_type: Option<MeshType>,
    pub material_color: Option<[f32; 4]>,

    // Sprite (2D)
    pub sprite_color: Option<[f32; 4]>,
    pub sprite_size: Option<[f32; 2]>,

    // Light
    pub point_light: Option<PointLightData>,

    // Physics
    pub rigidbody_3d: Option<RigidBodyType>,
    pub collider_3d: Option<ColliderType>,

    // Script
    pub script_id: Option<usize>,

    // Metadata
    pub tag: Option<String>,
    pub layer: Option<String>,

    // Model Loader
    pub model_loader: Option<super::model_loader::ModelLoader>,

    // Game UI
    pub ui_rect: Option<super::game_ui::UIRect>,
    pub ui_button: Option<super::game_ui::UIButton>,
    pub ui_label: Option<super::game_ui::UILabel>,
    pub ui_panel: Option<super::game_ui::UIPanel>,
    pub ui_progress: Option<super::game_ui::UIProgressBar>,
    pub ui_image: Option<super::game_ui::UIImage>,
    pub ui_slider: Option<super::game_ui::UISlider>,
    pub ui_textfield: Option<super::game_ui::UITextField>,
    pub ui_toggle: Option<super::game_ui::UIToggle>,
    pub ui_dropdown: Option<super::game_ui::UIDropdown>,
}

#[derive(Clone, Serialize, Deserialize)]
pub enum MeshType {
    Cube,
    Sphere,
    Cylinder,
    Plane,
    Capsule,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct PointLightData {
    pub color: [f32; 3],
    pub intensity: f32,
    pub range: f32,
}

#[derive(Clone, Serialize, Deserialize)]
pub enum RigidBodyType {
    Dynamic,
    Static,
    Kinematic,
}

#[derive(Clone, Serialize, Deserialize)]
pub enum ColliderType {
    Box { half_extents: [f32; 3] },
    Sphere { radius: f32 },
    Capsule { radius: f32, height: f32 },
}

// ============================================================================
// PREFAB CREATION
// ============================================================================

impl PrefabRegistry {
    /// Create a prefab from an entity and its children
    pub fn create_prefab_from_entity(
        &mut self,
        name: &str,
        description: &str,
        icon_path: &str,
        root_entity: Entity,
        query: &Query<(
            Entity,
            Option<&Name>,
            Option<&Transform>,
            Option<&Handle<Mesh>>,
            Option<&Handle<StandardMaterial>>,
            Option<&PointLight>,
            Option<&Children>,
            Option<&super::scene_metadata::ObjectTag>,
            Option<&super::scene_metadata::ObjectLayer>,
            Option<&super::model_loader::ModelLoader>,
            (
                Option<&super::game_ui::UIButton>,
                Option<&super::game_ui::UILabel>,
                Option<&super::game_ui::UIPanel>,
                Option<&super::game_ui::UIProgressBar>,
                Option<&super::game_ui::UIImage>,
                Option<&super::game_ui::UISlider>,
                Option<&super::game_ui::UITextField>,
                Option<&super::game_ui::UIToggle>,
                Option<&super::game_ui::UIDropdown>,
                Option<&super::game_ui::UIRect>,
            ),
        )>,
        materials: &Assets<StandardMaterial>,
        project_root: &std::path::Path,
    ) -> String {
        let id = format!("prefab_{}", self.prefabs.len());
        let mut prefab_entities = Vec::new();

        // Recursively collect entities
        self.collect_entity(
            root_entity,
            None,
            &mut prefab_entities,
            query,
            materials,
            true,
        );

        let prefab = PrefabData {
            name: name.to_string(),
            id: id.clone(),
            description: description.to_string(),
            icon_path: icon_path.to_string(),
            entities: prefab_entities,
        };

        self.prefabs.insert(id.clone(), prefab);

        // Save to disk
        let _ = self.save_prefab(&id, project_root);

        id
    }

    fn collect_entity(
        &self,
        entity: Entity,
        parent_index: Option<usize>,
        entities: &mut Vec<PrefabEntity>,
        query: &Query<(
            Entity,
            Option<&Name>,
            Option<&Transform>,
            Option<&Handle<Mesh>>,
            Option<&Handle<StandardMaterial>>,
            Option<&PointLight>,
            Option<&Children>,
            Option<&super::scene_metadata::ObjectTag>,
            Option<&super::scene_metadata::ObjectLayer>,
            Option<&super::model_loader::ModelLoader>,
            (
                Option<&super::game_ui::UIButton>,
                Option<&super::game_ui::UILabel>,
                Option<&super::game_ui::UIPanel>,
                Option<&super::game_ui::UIProgressBar>,
                Option<&super::game_ui::UIImage>,
                Option<&super::game_ui::UISlider>,
                Option<&super::game_ui::UITextField>,
                Option<&super::game_ui::UIToggle>,
                Option<&super::game_ui::UIDropdown>,
                Option<&super::game_ui::UIRect>,
            ),
        )>,
        materials: &Assets<StandardMaterial>,
        is_root: bool,
    ) {
        if let Ok((
            _,
            name,
            transform,
            _mesh,
            mat_handle,
            point_light,
            children,
            tag,
            layer,
            model_loader,
            (
                ui_button,
                ui_label,
                ui_panel,
                ui_progress,
                ui_image,
                ui_slider,
                ui_textfield,
                ui_toggle,
                ui_dropdown,
                ui_rect,
            ),
        )) = query.get(entity)
        {
            let current_index = entities.len();

            let mut components = PrefabComponents::default();

            // Transform
            if let Some(t) = transform {
                components.position = Some([t.translation.x, t.translation.y, t.translation.z]);
                components.rotation =
                    Some([t.rotation.x, t.rotation.y, t.rotation.z, t.rotation.w]);
                components.scale = Some([t.scale.x, t.scale.y, t.scale.z]);
            }

            // Material color
            if let Some(handle) = mat_handle {
                if let Some(material) = materials.get(handle) {
                    let c = material.base_color.to_srgba();
                    components.material_color = Some([c.red, c.green, c.blue, c.alpha]);
                }
            }

            // Light
            if let Some(light) = point_light {
                components.point_light = Some(PointLightData {
                    color: [
                        light.color.to_srgba().red,
                        light.color.to_srgba().green,
                        light.color.to_srgba().blue,
                    ],
                    intensity: light.intensity,
                    range: light.range,
                });
            }

            // Metadata
            if let Some(t) = tag {
                components.tag = Some(t.0.clone());
            }
            if let Some(l) = layer {
                components.layer = Some(l.0.clone());
            }

            // Model Loader
            if let Some(ml) = model_loader {
                components.model_loader = Some(ml.clone());
            }

            // Game UI
            if let Some(c) = ui_rect {
                components.ui_rect = Some(c.clone());
            }
            if let Some(c) = ui_button {
                components.ui_button = Some(c.clone());
            }
            if let Some(c) = ui_label {
                components.ui_label = Some(c.clone());
            }
            if let Some(c) = ui_panel {
                components.ui_panel = Some(c.clone());
            }
            if let Some(c) = ui_progress {
                components.ui_progress = Some(c.clone());
            }
            if let Some(c) = ui_image {
                components.ui_image = Some(c.clone());
            }
            if let Some(c) = ui_slider {
                components.ui_slider = Some(c.clone());
            }
            if let Some(c) = ui_textfield {
                components.ui_textfield = Some(c.clone());
            }
            if let Some(c) = ui_toggle {
                components.ui_toggle = Some(c.clone());
            }
            if let Some(c) = ui_dropdown {
                components.ui_dropdown = Some(c.clone());
            }

            // Game UI
            if let Some(c) = ui_rect {
                components.ui_rect = Some(c.clone());
            }
            if let Some(c) = ui_button {
                components.ui_button = Some(c.clone());
            }
            if let Some(c) = ui_label {
                components.ui_label = Some(c.clone());
            }
            if let Some(c) = ui_panel {
                components.ui_panel = Some(c.clone());
            }
            if let Some(c) = ui_progress {
                components.ui_progress = Some(c.clone());
            }
            if let Some(c) = ui_image {
                components.ui_image = Some(c.clone());
            }
            if let Some(c) = ui_slider {
                components.ui_slider = Some(c.clone());
            }
            if let Some(c) = ui_textfield {
                components.ui_textfield = Some(c.clone());
            }
            if let Some(c) = ui_toggle {
                components.ui_toggle = Some(c.clone());
            }
            if let Some(c) = ui_dropdown {
                components.ui_dropdown = Some(c.clone());
            }

            // Default mesh type (we'd need more info to determine exact type)
            components.mesh_type = Some(MeshType::Cube);

            entities.push(PrefabEntity {
                name: name
                    .map(|n| n.to_string())
                    .unwrap_or_else(|| "Entity".to_string()),
                is_root,
                parent_index,
                components,
            });

            // Process children
            if let Some(children_list) = children {
                for child in children_list.iter() {
                    self.collect_entity(
                        *child,
                        Some(current_index),
                        entities,
                        query,
                        materials,
                        false,
                    );
                }
            }
        }
    }

    /// Save prefab to file
    pub fn save_prefab(
        &self,
        prefab_id: &str,
        project_root: &std::path::Path,
    ) -> Result<(), String> {
        if let Some(prefab) = self.prefabs.get(prefab_id) {
            let prefabs_dir = project_root.join("assets/prefabs");
            let path = prefabs_dir.join(format!("{}.prefab", prefab.name));

            // Create directory if needed
            let _ = std::fs::create_dir_all(&prefabs_dir);

            match serde_json::to_string_pretty(prefab) {
                Ok(json) => match std::fs::write(&path, json) {
                    Ok(_) => Ok(()),
                    Err(e) => Err(format!("Failed to write: {}", e)),
                },
                Err(e) => Err(format!("Failed to serialize: {}", e)),
            }
        } else {
            Err("Prefab not found".to_string())
        }
    }

    /// Load prefab from file
    pub fn load_prefab(&mut self, path: &str) -> Result<String, String> {
        match std::fs::read_to_string(path) {
            Ok(json) => match serde_json::from_str::<PrefabData>(&json) {
                Ok(prefab) => {
                    let id = prefab.id.clone();
                    self.prefabs.insert(id.clone(), prefab);
                    Ok(id)
                }
                Err(e) => Err(format!("Failed to parse: {}", e)),
            },
            Err(e) => Err(format!("Failed to read: {}", e)),
        }
    }
}

// ============================================================================
// PREFAB INSTANTIATION
// ============================================================================

pub fn instantiate_prefab(
    prefab: &PrefabData,
    position: Vec3,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Entity {
    let mut spawned_entities: Vec<Entity> = Vec::new();
    let mut root_entity = Entity::PLACEHOLDER;

    for (i, prefab_entity) in prefab.entities.iter().enumerate() {
        let mut entity_commands = commands.spawn_empty();

        // Add name
        entity_commands.insert(Name::new(prefab_entity.name.clone()));

        // Add transform
        let comp = &prefab_entity.components;
        let mut transform = Transform::default();

        if let Some(pos) = comp.position {
            transform.translation = Vec3::new(pos[0], pos[1], pos[2]);
        }
        if let Some(rot) = comp.rotation {
            transform.rotation = Quat::from_xyzw(rot[0], rot[1], rot[2], rot[3]);
        }
        if let Some(scale) = comp.scale {
            transform.scale = Vec3::new(scale[0], scale[1], scale[2]);
        }

        // Offset root by spawn position
        if prefab_entity.is_root {
            transform.translation += position;
        }

        // Add mesh if present
        if let Some(mesh_type) = &comp.mesh_type {
            let mesh = match mesh_type {
                MeshType::Cube => meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
                MeshType::Sphere => meshes.add(Sphere::new(0.5).mesh().ico(5).unwrap()),
                MeshType::Cylinder => meshes.add(Cylinder::new(0.5, 1.0)),
                MeshType::Plane => meshes.add(Plane3d::new(Vec3::Y, Vec2::splat(5.0))),
                MeshType::Capsule => meshes.add(Capsule3d::new(0.5, 1.0)),
            };

            let color = comp.material_color.unwrap_or([0.8, 0.8, 0.8, 1.0]);
            let material = materials.add(Color::srgba(color[0], color[1], color[2], color[3]));

            entity_commands.insert(PbrBundle {
                mesh,
                material,
                transform,
                ..default()
            });
        } else {
            entity_commands.insert(SpatialBundle::from_transform(transform));
        }

        // Add light if present
        if let Some(light_data) = &comp.point_light {
            entity_commands.insert(PointLight {
                color: Color::srgb(
                    light_data.color[0],
                    light_data.color[1],
                    light_data.color[2],
                ),
                intensity: light_data.intensity,
                range: light_data.range,
                ..default()
            });
        }

        // Add metadata
        if let Some(tag) = &comp.tag {
            entity_commands.insert(super::scene_metadata::ObjectTag(tag.clone()));
        }
        if let Some(layer) = &comp.layer {
            entity_commands.insert(super::scene_metadata::ObjectLayer(layer.clone()));
        }

        // Add model loader
        if let Some(loader) = &comp.model_loader {
            entity_commands.insert(loader.clone());
        }

        // Add Game UI
        if let Some(rect) = &comp.ui_rect {
            entity_commands.insert(rect.clone());
        }
        if let Some(button) = &comp.ui_button {
            entity_commands.insert(button.clone());
        }
        if let Some(label) = &comp.ui_label {
            entity_commands.insert(label.clone());
        }
        if let Some(panel) = &comp.ui_panel {
            entity_commands.insert(panel.clone());
        }
        if let Some(progress) = &comp.ui_progress {
            entity_commands.insert(progress.clone());
        }
        if let Some(image) = &comp.ui_image {
            entity_commands.insert(image.clone());
        }
        if let Some(slider) = &comp.ui_slider {
            entity_commands.insert(slider.clone());
        }
        if let Some(textfield) = &comp.ui_textfield {
            entity_commands.insert(textfield.clone());
        }
        if let Some(toggle) = &comp.ui_toggle {
            entity_commands.insert(toggle.clone());
        }
        if let Some(dropdown) = &comp.ui_dropdown {
            entity_commands.insert(dropdown.clone());
        }

        // Add prefab instance marker
        entity_commands.insert(PrefabInstance {
            prefab_id: prefab.id.clone(),
            is_prefab_root: prefab_entity.is_root,
        });

        let entity = entity_commands.id();
        spawned_entities.push(entity);

        if prefab_entity.is_root {
            root_entity = entity;
        }

        // Set parent if needed
        if let Some(parent_idx) = prefab_entity.parent_index {
            if parent_idx < spawned_entities.len() {
                commands
                    .entity(entity)
                    .set_parent(spawned_entities[parent_idx]);
            }
        }
    }

    root_entity
}

// ============================================================================
// PREFAB BROWSER UI
// ============================================================================

pub fn prefab_browser_ui(
    ui: &mut egui::Ui,
    registry: &PrefabRegistry,
    spawn_request: &mut Option<(String, Vec3)>,
) {
    ui.heading("📦 Prefabs");
    ui.separator();

    if registry.prefabs.is_empty() {
        ui.label("No prefabs created yet.");
        ui.label("Select an entity and click 'Create Prefab'");
    } else {
        for (id, prefab) in &registry.prefabs {
            ui.horizontal(|ui| {
                ui.label("📦");
                if ui.button(&prefab.name).clicked() {
                    *spawn_request = Some((id.clone(), Vec3::ZERO));
                }
            });
        }
    }
}
