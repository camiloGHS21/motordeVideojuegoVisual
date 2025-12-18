use super::EditorState;
use bevy::prelude::*;
use bevy_egui::egui;
use bevy_rapier2d::prelude as rapier2d;
use bevy_rapier3d::prelude::*;

pub fn inspector_ui(
    ui: &mut egui::Ui,
    editor_state: &mut EditorState,
    query: &mut Query<(
        Option<&Name>,
        Option<&mut Transform>,
        Option<&mut PointLight>,
        Option<&Handle<StandardMaterial>>,
        Option<&RigidBody>,
        Option<&Collider>,
        Option<&mut Sprite>,
        Option<&Handle<Image>>,
        Option<&mut super::physics2d::RigidBody2D>,
        Option<&mut super::physics2d::Collider2D>,
        Option<&super::EntityScript>,
        Option<&mut super::terrain::Terrain>,
        Option<&mut super::sprite2d::SpriteRenderer>,
        Option<&mut super::animator::AnimatorController>,
        (
            Option<&mut super::tilemap::Tilemap>,
            Option<&mut super::camera::CameraSettings>,
            Option<&mut crate::game::ui_loader::UILoader>,
            Option<&mut crate::game::RaycastVisualizer>,
            Option<&mut crate::game::CameraFollow2D>,
            Option<&mut crate::game::ParallaxLayer>,
            Option<&mut super::scene_metadata::ObjectTag>,
            Option<&mut super::scene_metadata::ObjectLayer>,
            (
                Option<&mut super::game_ui::UIButton>,
                Option<&mut super::game_ui::UILabel>,
                Option<&mut super::game_ui::UIPanel>,
                Option<&mut super::game_ui::UIProgressBar>,
                Option<&mut super::game_ui::UIImage>,
                Option<&mut super::game_ui::UISlider>,
                Option<&mut super::game_ui::UITextField>,
                Option<&mut super::game_ui::UIToggle>,
                Option<&mut super::game_ui::UIDropdown>,
                Option<&mut super::game_ui::UIRect>,
            ),
        ),
    )>,
    materials: &mut Assets<StandardMaterial>,
    meshes: &mut Assets<Mesh>,
    images: &mut Assets<Image>,
    commands: &mut Commands,
    script_registry: &mut super::ScriptRegistry,
    terrain_tools: &mut super::terrain::TerrainTools,
    hierarchy_query: &Query<(
        Entity,
        Option<&Name>,
        Option<&Children>,
        Option<&Parent>,
        Option<&super::EditorMode3D>,
        Option<&super::EditorMode2D>,
    )>,
    asset_server: &AssetServer,
    spritesheet_animator_query: &mut Query<&mut super::sprite2d::SpritesheetAnimator>,
    spritesheet_loader_state: &mut super::sprite2d::SpritesheetLoaderState,
    animation_player_query: &mut Query<&mut super::animation::AnimationPlayer>,
    player_controller_2d_query: &Query<&crate::game::PlayerController2D>,
    tilemap_state: &mut super::tilemap::TilemapEditorState,
    animator_state: &mut super::animator::AnimatorEditorState,
    sorting_layers: &crate::editor::sorting_layers::SortingLayers,
    particle_emitter_query: &mut Query<&mut super::particles::ParticleEmitter>,
    tag_registry: &super::scene_metadata::TagRegistry,
    layer_registry: &super::scene_metadata::LayerRegistry,
) {
    // Darker input fields
    ui.style_mut().visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(20, 22, 30);

    let selected_entity = match editor_state.selected_entity {
        Some(e) => e,
        None => {
            ui.label("No entity selected");
            return;
        }
    };

    if let Ok((
        name_opt,
        transform_opt,
        point_light_opt,
        material_handle_opt,
        rigidbody_opt,
        collider_opt,
        sprite_opt,
        image_handle_opt,
        rb2d_opt,
        collider2d_opt,
        entity_script_opt,
        terrain_opt,
        sprite_renderer_opt,
        animator_controller_opt,
        (
            tilemap_opt,
            camera_settings_opt,
            ui_loader_opt,
            raycast_visualizer_opt,
            camera_follow_2d_opt,
            parallax_layer_opt,
            tag_opt,
            layer_opt,
            (
                ui_button_opt,
                ui_label_opt,
                ui_panel_opt,
                ui_progress_opt,
                ui_image_opt,
                ui_slider_opt,
                ui_textfield_opt,
                ui_toggle_opt,
                ui_dropdown_opt,
                ui_rect_opt,
            ),
        ),
    )) = query.get_mut(selected_entity)
    {
        ui.add_space(4.0);
        // Top-level Tab Bar
        if terrain_opt.is_some() {
            ui.horizontal(|ui| {
                ui.selectable_value(
                    &mut editor_state.inspector_tab,
                    super::InspectorTab::Inspector,
                    "Inspector",
                );
                ui.selectable_value(
                    &mut editor_state.inspector_tab,
                    super::InspectorTab::Terrain,
                    "Terrain",
                );
            });
            ui.separator();
        } else {
            editor_state.inspector_tab = super::InspectorTab::Inspector;
        }

        match editor_state.inspector_tab {
            super::InspectorTab::Inspector => {
                ui.heading("Inspector");
                ui.separator();
                ui.add_space(4.0);

                if let Some(name) = name_opt {
                    ui.horizontal(|ui| {
                        ui.label("Name:");
                        ui.label(egui::RichText::new(name.as_str()).strong());
                    });
                    ui.add_space(8.0);
                    ui.add_space(8.0);
                }

                // Tag & Layer
                ui.horizontal(|ui| {
                    ui.label("Tag:");
                    if let Some(mut tag) = tag_opt {
                        egui::ComboBox::from_id_source("tag_selector")
                            .selected_text(&tag.0)
                            .show_ui(ui, |ui| {
                                for t in &tag_registry.tags {
                                    ui.selectable_value(&mut tag.0, t.clone(), t);
                                }
                            });
                    } else {
                        if ui.button("Add Tag").clicked() {
                            commands
                                .entity(selected_entity)
                                .insert(super::scene_metadata::ObjectTag("Untagged".to_string()));
                        }
                    }
                });

                ui.horizontal(|ui| {
                    ui.label("Layer:");
                    if let Some(mut layer) = layer_opt {
                        egui::ComboBox::from_id_source("layer_selector")
                            .selected_text(&layer.0)
                            .show_ui(ui, |ui| {
                                for l in &layer_registry.layers {
                                    ui.selectable_value(&mut layer.0, l.clone(), l);
                                }
                            });
                    } else {
                        if ui.button("Add Layer").clicked() {
                            commands
                                .entity(selected_entity)
                                .insert(super::scene_metadata::ObjectLayer("Default".to_string()));
                        }
                    }
                });
                ui.separator();

                ui.separator();

                // Game UI
                if let Some(mut rect) = ui_rect_opt {
                    ui.heading("Game UI");
                    if let Some(mut button) = ui_button_opt {
                        super::game_ui::ui_button_inspector(ui, &mut button, &mut rect);
                    }
                    if let Some(mut label) = ui_label_opt {
                        super::game_ui::ui_label_inspector(ui, &mut label, &mut rect);
                    }
                    if let Some(mut panel) = ui_panel_opt {
                        super::game_ui::ui_panel_inspector(ui, &mut panel, &mut rect);
                    }
                    if let Some(mut progress) = ui_progress_opt {
                        super::game_ui::ui_progress_inspector(ui, &mut progress, &mut rect);
                    }
                    if let Some(mut image) = ui_image_opt {
                        super::game_ui::ui_image_inspector(ui, &mut image, &mut rect);
                    }
                    if let Some(mut slider) = ui_slider_opt {
                        super::game_ui::ui_slider_inspector(ui, &mut slider, &mut rect);
                    }
                    if let Some(mut textfield) = ui_textfield_opt {
                        super::game_ui::ui_textfield_inspector(ui, &mut textfield, &mut rect);
                    }
                    if let Some(mut toggle) = ui_toggle_opt {
                        super::game_ui::ui_toggle_inspector(ui, &mut toggle, &mut rect);
                    }
                    if let Some(mut dropdown) = ui_dropdown_opt {
                        super::game_ui::ui_dropdown_inspector(ui, &mut dropdown, &mut rect);
                    }
                    ui.separator();
                }

                // Script Section
                if let Some(entity_script) = entity_script_opt {
                    ui.collapsing("📜 Script", |ui| {
                        if let Some(script_id) = entity_script.script_id {
                            if let Some(script) = script_registry.get_script_mut(script_id) {
                                ui.horizontal(|ui| {
                                    ui.label("Script:");
                                    ui.label(egui::RichText::new(&script.name).strong());
                                });

                                ui.horizontal(|ui| {
                                    ui.label("File:");
                                    if let Some(path) = &script.file_path {
                                        ui.label(path);
                                    } else {
                                        ui.label("None");
                                    }
                                });

                                ui.horizontal(|ui| {
                                    if ui.button("📂 Load from File").clicked() {
                                        if let Some(path) = rfd::FileDialog::new()
                                            .add_filter("Python Script", &["py"])
                                            .set_directory(&editor_state.project_root)
                                            .pick_file()
                                        {
                                            let path_str = path.to_string_lossy().to_string();
                                            script.file_path = Some(path_str.clone());
                                            if let Ok(content) = std::fs::read_to_string(&path) {
                                                script.python_code = content;
                                            }
                                        }
                                    }
                                    if ui.button("🔄 Reload").clicked() {
                                        if let Some(path_str) = &script.file_path {
                                            if let Ok(content) = std::fs::read_to_string(path_str) {
                                                script.python_code = content;
                                            }
                                        }
                                    }
                                });

                                if ui.button("✏️ Edit Script").clicked() {
                                    editor_state.editing_script_for = Some(selected_entity);
                                    editor_state.active_view = super::EditorView::Script;
                                }
                            } else {
                                ui.label(
                                    egui::RichText::new("Script not found")
                                        .color(egui::Color32::RED),
                                );
                            }
                        } else {
                            ui.label("No script attached (Empty ID)");
                        }

                        if ui.button("🗑️ Remove Script").clicked() {
                            commands
                                .entity(selected_entity)
                                .remove::<super::EntityScript>();
                        }
                    });
                    ui.add_space(8.0);
                }

                if let Some(mut transform) = transform_opt {
                    ui.collapsing("TRANSFORM", |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("Mode: Local")
                                    .strong()
                                    .color(egui::Color32::LIGHT_BLUE),
                            )
                            .on_hover_text("Editing Local Transform relative to parent");

                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    // Paste
                                    if ui
                                        .add_enabled(
                                            editor_state.clipboard_transform.is_some(),
                                            egui::Button::new("📋 Paste"),
                                        )
                                        .clicked()
                                    {
                                        if let Some(clipboard) = editor_state.clipboard_transform {
                                            *transform = clipboard;
                                        }
                                    }

                                    // Copy
                                    if ui.button("📄 Copy").clicked() {
                                        editor_state.clipboard_transform = Some(*transform);
                                    }

                                    // Snap
                                    if ui
                                        .button("⚡ Snap")
                                        .on_hover_text("Snap to integer values")
                                        .clicked()
                                    {
                                        transform.translation = transform.translation.round();
                                        let euler = transform.rotation.to_euler(EulerRot::XYZ);
                                        transform.rotation = Quat::from_euler(
                                            EulerRot::XYZ,
                                            (euler.0 * 10.0).round() / 10.0,
                                            (euler.1 * 10.0).round() / 10.0,
                                            (euler.2 * 10.0).round() / 10.0,
                                        );
                                        transform.scale = (transform.scale * 10.0).round() / 10.0;
                                    }
                                },
                            );
                        });
                        ui.separator();

                        let mut euler = transform.rotation.to_euler(EulerRot::XYZ);
                        let mut changed = false;

                        egui::Grid::new("transform_grid")
                            .num_columns(2)
                            .spacing([40.0, 4.0])
                            .striped(true)
                            .show(ui, |ui| {
                                // Position
                                ui.label("Position");
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 2.0;
                                    let _ = ui.add(
                                        egui::Button::new(
                                            egui::RichText::new("X").color(egui::Color32::WHITE),
                                        )
                                        .fill(egui::Color32::from_rgb(200, 60, 60)),
                                    );
                                    changed |= ui
                                        .add(
                                            egui::DragValue::new(&mut transform.translation.x)
                                                .speed(0.1),
                                        )
                                        .changed();

                                    let _ = ui.add(
                                        egui::Button::new(
                                            egui::RichText::new("Y").color(egui::Color32::WHITE),
                                        )
                                        .fill(egui::Color32::from_rgb(60, 160, 60)),
                                    );
                                    changed |= ui
                                        .add(
                                            egui::DragValue::new(&mut transform.translation.y)
                                                .speed(0.1),
                                        )
                                        .changed();

                                    let _ = ui.add(
                                        egui::Button::new(
                                            egui::RichText::new("Z").color(egui::Color32::WHITE),
                                        )
                                        .fill(egui::Color32::from_rgb(60, 60, 200)),
                                    );
                                    changed |= ui
                                        .add(
                                            egui::DragValue::new(&mut transform.translation.z)
                                                .speed(0.1),
                                        )
                                        .changed();
                                });
                                ui.end_row();

                                // Rotation
                                ui.label("Rotation");
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 2.0;
                                    let _ = ui.add(
                                        egui::Button::new(
                                            egui::RichText::new("X").color(egui::Color32::WHITE),
                                        )
                                        .fill(egui::Color32::from_rgb(200, 60, 60)),
                                    );
                                    changed |= ui
                                        .add(egui::DragValue::new(&mut euler.0).speed(0.01))
                                        .changed();

                                    let _ = ui.add(
                                        egui::Button::new(
                                            egui::RichText::new("Y").color(egui::Color32::WHITE),
                                        )
                                        .fill(egui::Color32::from_rgb(60, 160, 60)),
                                    );
                                    changed |= ui
                                        .add(egui::DragValue::new(&mut euler.1).speed(0.01))
                                        .changed();

                                    let _ = ui.add(
                                        egui::Button::new(
                                            egui::RichText::new("Z").color(egui::Color32::WHITE),
                                        )
                                        .fill(egui::Color32::from_rgb(60, 60, 200)),
                                    );
                                    changed |= ui
                                        .add(egui::DragValue::new(&mut euler.2).speed(0.01))
                                        .changed();
                                });
                                ui.end_row();

                                // Scale
                                ui.label("Scale");
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 2.0;
                                    let _ = ui.add(
                                        egui::Button::new(
                                            egui::RichText::new("X").color(egui::Color32::WHITE),
                                        )
                                        .fill(egui::Color32::from_rgb(200, 60, 60)),
                                    );
                                    changed |= ui
                                        .add(
                                            egui::DragValue::new(&mut transform.scale.x)
                                                .speed(0.01),
                                        )
                                        .changed();

                                    let _ = ui.add(
                                        egui::Button::new(
                                            egui::RichText::new("Y").color(egui::Color32::WHITE),
                                        )
                                        .fill(egui::Color32::from_rgb(60, 160, 60)),
                                    );
                                    changed |= ui
                                        .add(
                                            egui::DragValue::new(&mut transform.scale.y)
                                                .speed(0.01),
                                        )
                                        .changed();

                                    let _ = ui.add(
                                        egui::Button::new(
                                            egui::RichText::new("Z").color(egui::Color32::WHITE),
                                        )
                                        .fill(egui::Color32::from_rgb(60, 60, 200)),
                                    );
                                    changed |= ui
                                        .add(
                                            egui::DragValue::new(&mut transform.scale.z)
                                                .speed(0.01),
                                        )
                                        .changed();
                                });
                                ui.end_row();
                            });

                        if changed {
                            transform.rotation =
                                Quat::from_euler(EulerRot::XYZ, euler.0, euler.1, euler.2);
                        }
                    });
                    ui.add_space(8.0);
                }

                if let Some(mut camera_settings) = camera_settings_opt {
                    ui.collapsing("📷 Camera Settings", |ui| {
                        ui.checkbox(&mut camera_settings.pixel_perfect, "Pixel Perfect");
                        ui.horizontal(|ui| {
                            ui.label("Zoom:");
                            ui.add(
                                egui::DragValue::new(&mut camera_settings.zoom)
                                    .speed(0.1)
                                    .range(0.1..=10.0),
                            );
                        });
                    });
                    ui.add_space(8.0);
                }

                if let Some(mut ui_loader) = ui_loader_opt {
                    ui.collapsing("UI Loader", |ui| {
                        ui.horizontal(|ui| {
                            ui.label("Scene Path:");
                            let response = ui.text_edit_singleline(&mut ui_loader.scene_path);

                            if ui.button("📂").on_hover_text("Select UI Scene").clicked() {
                                let start_dir = editor_state.project_root.join("assets");
                                if let Some(path) = rfd::FileDialog::new()
                                    .set_directory(&start_dir)
                                    .add_filter("UI Scenes", &["ui.json", "json"])
                                    .pick_file()
                                {
                                    if let Ok(relative) =
                                        path.strip_prefix(&editor_state.project_root)
                                    {
                                        ui_loader.scene_path =
                                            relative.to_string_lossy().replace("\\", "/");
                                    } else {
                                        ui_loader.scene_path =
                                            path.to_string_lossy().replace("\\", "/");
                                    }
                                }
                            }

                            // Drag and Drop Logic
                            if response.hovered() {
                                if let Some(dropped_file) =
                                    ui.input(|i| i.raw.dropped_files.first().cloned())
                                {
                                    if let Some(path) = dropped_file.path {
                                        let path_buf = path.clone();
                                        if let Ok(relative) =
                                            path_buf.strip_prefix(&editor_state.project_root)
                                        {
                                            ui_loader.scene_path =
                                                relative.to_string_lossy().replace("\\", "/");
                                        } else {
                                            let path_str = path.to_string_lossy().to_string();
                                            if let Some(idx) = path_str.find("assets") {
                                                ui_loader.scene_path =
                                                    path_str[idx..].to_string().replace("\\", "/");
                                            } else {
                                                ui_loader.scene_path = path_str.replace("\\", "/");
                                            }
                                        }
                                    }
                                }
                            }
                        });
                        ui.label(
                            egui::RichText::new("Drag a UI scene file here")
                                .size(10.0)
                                .color(egui::Color32::GRAY),
                        );
                    });
                    ui.add_space(8.0);
                }

                if let Some(mut point_light) = point_light_opt {
                    ui.collapsing("Point Light", |ui| {
                        ui.add(
                            egui::Slider::new(&mut point_light.intensity, 0.0..=10000.0)
                                .text("Intensity"),
                        );
                        ui.add(
                            egui::Slider::new(&mut point_light.range, 0.0..=100.0).text("Range"),
                        );
                        ui.add(
                            egui::Slider::new(&mut point_light.radius, 0.0..=10.0).text("Radius"),
                        );

                        let mut color_rgba = point_light.color.to_srgba().to_f32_array();
                        if ui
                            .color_edit_button_rgba_unmultiplied(&mut color_rgba)
                            .changed()
                        {
                            point_light.color = Color::Srgba(Srgba::from_f32_array(color_rgba));
                        }
                        ui.label("Color");

                        ui.checkbox(&mut point_light.shadows_enabled, "Shadows");
                    });
                }

                if let Some(handle) = material_handle_opt {
                    if let Some(material) = materials.get_mut(handle) {
                        ui.collapsing("Material", |ui| {
                            egui::Grid::new("material_grid")
                                .num_columns(2)
                                .show(ui, |ui| {
                                    // Base Color
                                    ui.label("Base Color");
                                    let mut base_color =
                                        material.base_color.to_srgba().to_f32_array();
                                    if ui
                                        .color_edit_button_rgba_unmultiplied(&mut base_color)
                                        .changed()
                                    {
                                        material.base_color =
                                            Color::Srgba(Srgba::from_f32_array(base_color));
                                    }
                                    ui.end_row();

                                    // Base Color Texture
                                    ui.label("Texture");
                                    ui.horizontal(|ui| {
                                        let text = if material.base_color_texture.is_some() {
                                            "Has Texture"
                                        } else {
                                            "None"
                                        };
                                        ui.label(text);
                                        if ui.button("📂").on_hover_text("Load Texture").clicked()
                                        {
                                            let start_dir =
                                                editor_state.project_root.join("assets");
                                            if let Some(path) = rfd::FileDialog::new()
                                                .set_directory(&start_dir)
                                                .add_filter(
                                                    "Images",
                                                    &["png", "jpg", "jpeg", "tga", "webp"],
                                                )
                                                .pick_file()
                                            {
                                                if let Ok(relative) =
                                                    path.strip_prefix(&editor_state.project_root)
                                                {
                                                    let asset_path = relative
                                                        .to_string_lossy()
                                                        .replace("\\", "/");
                                                    // Remove "assets/" prefix if present as asset_server assumes it
                                                    let clean_path = asset_path
                                                        .trim_start_matches("assets/")
                                                        .to_string();
                                                    material.base_color_texture =
                                                        Some(asset_server.load(clean_path));
                                                }
                                            }
                                        }
                                        if ui.button("🗑️").on_hover_text("Remove Texture").clicked()
                                        {
                                            material.base_color_texture = None;
                                        }
                                    });
                                    ui.end_row();

                                    // Normal Map Texture
                                    ui.label("Normal Map");
                                    ui.horizontal(|ui| {
                                        let text = if material.normal_map_texture.is_some() {
                                            "Has Texture"
                                        } else {
                                            "None"
                                        };
                                        ui.label(text);
                                        if ui
                                            .button("📂")
                                            .on_hover_text("Load Normal Map")
                                            .clicked()
                                        {
                                            let start_dir =
                                                editor_state.project_root.join("assets");
                                            if let Some(path) = rfd::FileDialog::new()
                                                .set_directory(&start_dir)
                                                .add_filter(
                                                    "Images",
                                                    &["png", "jpg", "jpeg", "tga", "webp"],
                                                )
                                                .pick_file()
                                            {
                                                if let Ok(relative) =
                                                    path.strip_prefix(&editor_state.project_root)
                                                {
                                                    let asset_path = relative
                                                        .to_string_lossy()
                                                        .replace("\\", "/");
                                                    let clean_path = asset_path
                                                        .trim_start_matches("assets/")
                                                        .to_string();
                                                    material.normal_map_texture =
                                                        Some(asset_server.load(clean_path));
                                                }
                                            }
                                        }
                                        if ui.button("🗑️").on_hover_text("Remove Texture").clicked()
                                        {
                                            material.normal_map_texture = None;
                                        }
                                    });
                                    ui.end_row();

                                    // Unlit
                                    ui.label("Unlit");
                                    ui.checkbox(&mut material.unlit, "");
                                    ui.end_row();

                                    // Double Sided
                                    ui.label("Double Sided");
                                    ui.checkbox(&mut material.double_sided, "");
                                    ui.end_row();

                                    // Alpha Mode
                                    ui.label("Alpha Mode");
                                    egui::ComboBox::from_id_source("alpha_mode")
                                        .selected_text(match material.alpha_mode {
                                            AlphaMode::Opaque => "Opaque",
                                            AlphaMode::Mask(_) => "Mask",
                                            AlphaMode::Blend => "Blend",
                                            AlphaMode::Premultiplied => "Premultiplied",
                                            AlphaMode::Add => "Add",
                                            AlphaMode::Multiply => "Multiply",
                                            AlphaMode::AlphaToCoverage => "Alpha To Coverage",
                                        })
                                        .show_ui(ui, |ui| {
                                            ui.selectable_value(
                                                &mut material.alpha_mode,
                                                AlphaMode::Opaque,
                                                "Opaque",
                                            );
                                            ui.selectable_value(
                                                &mut material.alpha_mode,
                                                AlphaMode::Blend,
                                                "Blend",
                                            );
                                            ui.selectable_value(
                                                &mut material.alpha_mode,
                                                AlphaMode::Mask(0.5),
                                                "Mask",
                                            );
                                            ui.selectable_value(
                                                &mut material.alpha_mode,
                                                AlphaMode::Premultiplied,
                                                "Premultiplied",
                                            );
                                            ui.selectable_value(
                                                &mut material.alpha_mode,
                                                AlphaMode::Add,
                                                "Add",
                                            );
                                            ui.selectable_value(
                                                &mut material.alpha_mode,
                                                AlphaMode::Multiply,
                                                "Multiply",
                                            );
                                            ui.selectable_value(
                                                &mut material.alpha_mode,
                                                AlphaMode::AlphaToCoverage,
                                                "Alpha To Coverage",
                                            );
                                        });
                                    ui.end_row();

                                    ui.label("Roughness");
                                    ui.add(egui::Slider::new(
                                        &mut material.perceptual_roughness,
                                        0.0..=1.0,
                                    ));
                                    ui.end_row();

                                    ui.label("Metallic");
                                    ui.add(egui::Slider::new(&mut material.metallic, 0.0..=1.0));
                                    ui.end_row();

                                    ui.label("Reflectance");
                                    ui.add(egui::Slider::new(&mut material.reflectance, 0.0..=1.0));
                                    ui.end_row();

                                    ui.label("Emissive");
                                    let mut emissive =
                                        Color::from(material.emissive).to_srgba().to_f32_array();
                                    if ui
                                        .color_edit_button_rgba_unmultiplied(&mut emissive)
                                        .changed()
                                    {
                                        material.emissive =
                                            Color::Srgba(Srgba::from_f32_array(emissive)).into();
                                    }
                                    ui.end_row();
                                });
                        });
                    }
                }

                // Sprite Renderer (Unity-style)
                if let Some(mut renderer) = sprite_renderer_opt {
                    super::sprite2d::sprite_renderer_inspector(
                        ui,
                        &mut renderer,
                        asset_server,
                        commands,
                        selected_entity,
                        images,
                        None, // AnimationPlayer is now queried separately
                        sorting_layers,
                    );

                    // Spritesheet Animator (for spritesheet animations)
                    if let Ok(mut animator) = spritesheet_animator_query.get_mut(selected_entity) {
                        super::sprite2d::spritesheet_animator_inspector(
                            ui,
                            &mut animator,
                            spritesheet_loader_state,
                            selected_entity,
                            images,
                            commands,
                            &mut renderer,
                        );
                    }
                } else if let Some(mut sprite) = sprite_opt {
                    // Fallback for basic sprites without SpriteRenderer
                    ui.collapsing("Sprite (Basic)", |ui| {
                        ui.label("Consider adding SpriteRenderer component for more features");
                        let mut color_rgba = sprite.color.to_srgba().to_f32_array();
                        if ui
                            .color_edit_button_rgba_unmultiplied(&mut color_rgba)
                            .changed()
                        {
                            sprite.color = Color::Srgba(Srgba::from_f32_array(color_rgba));
                        }
                    });
                }

                // Animator Controller (Unity-style state machine)
                if let Some(mut controller) = animator_controller_opt {
                    super::animator::animator_inspector(
                        ui,
                        &mut controller,
                        animation_player_query
                            .get(selected_entity)
                            .ok()
                            .map(|p| &*p),
                    );
                    if ui.button("🎮 Open Animator Editor").clicked() {
                        animator_state.is_open = true;
                        editor_state.active_view = super::EditorView::Animator;
                    }
                } else {
                    if ui.button("➕ Add Animator Controller").clicked() {
                        commands
                            .entity(selected_entity)
                            .insert(super::animator::AnimatorController::default());
                    }
                }

                // 2D Physics (only show in 2D view)
                if editor_state.active_view == super::EditorView::View2D {
                    if let Some(mut rb2d) = rb2d_opt {
                        super::physics2d::rigidbody2d_inspector(ui, &mut rb2d);
                    } else {
                        ui.add_space(4.0);
                        if ui.button("➕ Add RigidBody 2D").clicked() {
                            commands
                                .entity(selected_entity)
                                .insert(super::physics2d::RigidBody2D::default());
                        }
                    }

                    if let Some(mut col2d) = collider2d_opt {
                        super::physics2d::collider2d_inspector(ui, &mut col2d);
                    } else {
                        if ui.button("➕ Add Collider 2D").clicked() {
                            commands
                                .entity(selected_entity)
                                .insert(super::physics2d::Collider2D::default());
                        }
                    }
                }

                // Animation Player
                if animation_player_query.get(selected_entity).is_ok() {
                    ui.collapsing("🎬 Animation Player", |ui| {
                        ui.label("Animation Player Component");
                        ui.label("Use the Animation tab to edit keyframes");
                        if ui.button("🗑️ Remove").clicked() {
                            commands
                                .entity(selected_entity)
                                .remove::<super::animation::AnimationPlayer>();
                        }
                    });
                }

                // Tilemap
                if let Some(mut tilemap) = tilemap_opt {
                    super::tilemap::tilemap_inspector_ui(ui, &mut tilemap);
                    if ui.button("✏️ Edit Tilemap").clicked() {
                        tilemap_state.editing_tilemap = Some(selected_entity);
                    }
                }

                // Particle Emitter
                if let Ok(mut emitter) = particle_emitter_query.get_mut(selected_entity) {
                    super::particles::particle_inspector_ui(ui, &mut emitter);
                }

                // Player Controller 2D
                if let Ok(controller) = player_controller_2d_query.get(selected_entity) {
                    ui.collapsing("🎮 Player Controller 2D", |ui| {
                        ui.label(format!("Speed: {:.1}", controller.speed));
                        ui.label(format!("Jump Force: {:.1}", controller.jump_force));
                        if ui.button("🗑️ Remove").clicked() {
                            commands
                                .entity(selected_entity)
                                .remove::<crate::game::PlayerController2D>();
                        }
                    });
                }

                // Raycast Visualizer (Debug)
                if let Some(mut visualizer) = raycast_visualizer_opt {
                    ui.collapsing("🔍 Raycast Visualizer", |ui| {
                        ui.checkbox(&mut visualizer.enabled, "Enabled");
                        ui.checkbox(&mut visualizer.is_2d, "2D Mode");
                        ui.checkbox(&mut visualizer.show_hit, "Show Hit Point");

                        ui.horizontal(|ui| {
                            ui.label("Max Distance:");
                            ui.add(
                                egui::DragValue::new(&mut visualizer.max_distance)
                                    .speed(0.1)
                                    .range(0.1..=1000.0),
                            );
                        });

                        ui.label("Origin Offset:");
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::DragValue::new(&mut visualizer.origin_offset.x)
                                    .speed(0.1)
                                    .prefix("X: "),
                            );
                            ui.add(
                                egui::DragValue::new(&mut visualizer.origin_offset.y)
                                    .speed(0.1)
                                    .prefix("Y: "),
                            );
                            ui.add(
                                egui::DragValue::new(&mut visualizer.origin_offset.z)
                                    .speed(0.1)
                                    .prefix("Z: "),
                            );
                        });

                        ui.label("Direction:");
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::DragValue::new(&mut visualizer.direction.x)
                                    .speed(0.1)
                                    .prefix("X: "),
                            );
                            ui.add(
                                egui::DragValue::new(&mut visualizer.direction.y)
                                    .speed(0.1)
                                    .prefix("Y: "),
                            );
                            ui.add(
                                egui::DragValue::new(&mut visualizer.direction.z)
                                    .speed(0.1)
                                    .prefix("Z: "),
                            );
                        });

                        // Color picker
                        let mut color_rgba = visualizer.color.to_srgba().to_f32_array();
                        if ui
                            .color_edit_button_rgba_unmultiplied(&mut color_rgba)
                            .changed()
                        {
                            visualizer.color = Color::Srgba(Srgba::from_f32_array(color_rgba));
                        }
                        ui.label("Ray Color");

                        if ui.button("🗑️ Remove").clicked() {
                            commands
                                .entity(selected_entity)
                                .remove::<crate::game::RaycastVisualizer>();
                        }
                    });
                    ui.add_space(8.0);
                }

                // Camera Follow 2D
                if let Some(mut follow) = camera_follow_2d_opt {
                    ui.collapsing("📷 Camera Follow 2D", |ui| {
                        ui.horizontal(|ui| {
                            ui.label("Smooth Speed:");
                            ui.add(
                                egui::DragValue::new(&mut follow.smooth_speed)
                                    .speed(0.1)
                                    .range(0.1..=20.0),
                            );
                        });

                        ui.label("Offset:");
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::DragValue::new(&mut follow.offset.x)
                                    .speed(0.1)
                                    .prefix("X: "),
                            );
                            ui.add(
                                egui::DragValue::new(&mut follow.offset.y)
                                    .speed(0.1)
                                    .prefix("Y: "),
                            );
                        });

                        ui.label("Deadzone:");
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::DragValue::new(&mut follow.deadzone.x)
                                    .speed(0.1)
                                    .prefix("X: "),
                            );
                            ui.add(
                                egui::DragValue::new(&mut follow.deadzone.y)
                                    .speed(0.1)
                                    .prefix("Y: "),
                            );
                        });

                        // TODO: Entity picker for target
                        ui.label(format!("Target: {:?}", follow.target));

                        if ui.button("🗑️ Remove").clicked() {
                            commands
                                .entity(selected_entity)
                                .remove::<crate::game::CameraFollow2D>();
                        }
                    });
                    ui.add_space(8.0);
                }

                // Parallax Layer
                if let Some(mut parallax) = parallax_layer_opt {
                    ui.collapsing("🌄 Parallax Layer", |ui| {
                        ui.label("Speed Multiplier:");
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::DragValue::new(&mut parallax.speed_multiplier.x)
                                    .speed(0.01)
                                    .prefix("X: ")
                                    .range(0.0..=2.0),
                            );
                            ui.add(
                                egui::DragValue::new(&mut parallax.speed_multiplier.y)
                                    .speed(0.01)
                                    .prefix("Y: ")
                                    .range(0.0..=2.0),
                            );
                        });

                        ui.checkbox(&mut parallax.repeat_x, "Repeat X (Infinite Scroll)");

                        if parallax.repeat_x {
                            ui.horizontal(|ui| {
                                ui.label("Layer Width:");
                                ui.add(
                                    egui::DragValue::new(&mut parallax.layer_width)
                                        .speed(1.0)
                                        .range(1.0..=10000.0),
                                );
                            });
                        }

                        if ui.button("🗑️ Remove").clicked() {
                            commands
                                .entity(selected_entity)
                                .remove::<crate::game::ParallaxLayer>();
                        }
                    });
                    ui.add_space(8.0);
                }

                // Physics 3D: RigidBody (only show in 3D view)
                if editor_state.active_view == super::EditorView::View3D {
                    if let Some(rb) = rigidbody_opt {
                        ui.collapsing("RigidBody (3D)", |ui| {
                            ui.label(format!("Type: {:?}", rb));
                        });
                    } else {
                        ui.add_space(10.0);
                        if ui.button("Add RigidBody 3D (Dynamic)").clicked() {
                            commands.entity(selected_entity).insert(RigidBody::Dynamic);
                        }
                    }

                    // Physics 3D: Collider
                    if let Some(collider) = collider_opt {
                        ui.collapsing("Collider (3D)", |ui| {
                            ui.label("Collider Present");
                        });
                    } else {
                        if ui.button("Add Collider 3D (Cuboid)").clicked() {
                            commands
                                .entity(selected_entity)
                                .insert(Collider::cuboid(0.5, 0.5, 0.5));
                        }
                    }
                }
            }
            super::InspectorTab::Terrain => {
                if let Some(mut terrain) = terrain_opt {
                    // Tab Bar for Terrain Tools
                    ui.horizontal(|ui| {
                        ui.selectable_value(
                            &mut terrain_tools.inspector_tab,
                            super::terrain::TerrainInspectorTab::Settings,
                            "⚙ Settings",
                        );
                        ui.selectable_value(
                            &mut terrain_tools.inspector_tab,
                            super::terrain::TerrainInspectorTab::Sculpt,
                            "🖌 Sculpt",
                        );
                        ui.selectable_value(
                            &mut terrain_tools.inspector_tab,
                            super::terrain::TerrainInspectorTab::Paint,
                            "🎨 Paint",
                        );
                    });
                    ui.separator();

                    match terrain_tools.inspector_tab {
                        super::terrain::TerrainInspectorTab::Settings => {
                            terrain_tools.active = false; // Disable tools in settings mode
                            ui.label("Properties");
                            ui.add(
                                egui::Slider::new(&mut terrain.height_scale, 1.0..=100.0)
                                    .text("Height Scale"),
                            );

                            // Texture
                            ui.separator();
                            ui.label("Texture");
                            ui.horizontal(|ui| {
                                if let Some(texture) = &terrain.diffuse_texture {
                                    ui.label(format!("Texture: {:?}", texture));
                                } else {
                                    ui.label("No Texture");
                                }
                                // Placeholder for texture picking
                                if ui.button("Select...").clicked() {
                                    // TODO: Open asset picker
                                }
                            });

                            // Vegetation
                            ui.separator();
                            ui.label("Vegetation");
                            ui.add(
                                egui::Slider::new(&mut terrain.vegetation_density, 0.0..=1.0)
                                    .text("Density"),
                            );
                            ui.add(
                                egui::Slider::new(&mut terrain.vegetation_spacing, 1.0..=10.0)
                                    .text("Spacing"),
                            );

                            ui.collapsing("Scales", |ui| {
                                ui.add(
                                    egui::Slider::new(&mut terrain.tree_scale, 0.05..=2.0)
                                        .text("Trees"),
                                );
                                ui.add(
                                    egui::Slider::new(&mut terrain.bush_scale, 0.05..=2.0)
                                        .text("Bushes"),
                                );
                                ui.add(
                                    egui::Slider::new(&mut terrain.grass_scale, 0.05..=2.0)
                                        .text("Grass"),
                                );
                                ui.add(
                                    egui::Slider::new(&mut terrain.flowers_scale, 0.05..=2.0)
                                        .text("Flowers"),
                                );
                            });

                            if ui.button("Regenerate Vegetation").clicked() {
                                // Despawn existing vegetation
                                let mut vegetation_entity = None;

                                // Search for vegetation entity in children
                                let mut stack = vec![selected_entity];
                                while let Some(entity) = stack.pop() {
                                    if let Ok((_, name_opt, children_opt, _, _, _)) =
                                        hierarchy_query.get(entity)
                                    {
                                        if let Some(name) = name_opt {
                                            if name.as_str() == "Vegetation" {
                                                vegetation_entity = Some(entity);
                                                break;
                                            }
                                        }
                                        if let Some(children) = children_opt {
                                            for child in children.iter() {
                                                stack.push(*child);
                                            }
                                        }
                                    }
                                }

                                if let Some(entity) = vegetation_entity {
                                    commands.entity(entity).despawn_recursive();
                                }

                                // Respawn
                                super::terrain::spawn_vegetation(
                                    commands,
                                    meshes,
                                    materials,
                                    asset_server,
                                    selected_entity,
                                    terrain.size,
                                    terrain.resolution,
                                    &terrain.heightmap,
                                    terrain.vegetation_density,
                                    terrain.tree_scale,
                                    terrain.bush_scale,
                                    terrain.grass_scale,
                                    terrain.flowers_scale,
                                    terrain.vegetation_spacing,
                                );
                            }

                            // Material Properties
                            ui.separator();
                            ui.label("Material");
                            if let Some(material) = materials.get_mut(&terrain.material_handle) {
                                let mut base_color = material.base_color.to_srgba().to_f32_array();
                                if ui
                                    .color_edit_button_rgba_unmultiplied(&mut base_color)
                                    .changed()
                                {
                                    material.base_color =
                                        Color::Srgba(Srgba::from_f32_array(base_color));
                                }
                                ui.label("Base Color");

                                ui.add(
                                    egui::Slider::new(
                                        &mut material.perceptual_roughness,
                                        0.0..=1.0,
                                    )
                                    .text("Roughness"),
                                );
                                ui.add(
                                    egui::Slider::new(&mut material.metallic, 0.0..=1.0)
                                        .text("Metallic"),
                                );
                            }
                        }

                        super::terrain::TerrainInspectorTab::Sculpt => {
                            terrain_tools.active = true; // Enable tools in sculpt mode
                            ui.label("Sculpting Tools");
                            ui.horizontal(|ui| {
                                ui.selectable_value(
                                    &mut terrain_tools.tool_mode,
                                    super::terrain::TerrainToolMode::Raise,
                                    "⬆ Raise",
                                );
                                ui.selectable_value(
                                    &mut terrain_tools.tool_mode,
                                    super::terrain::TerrainToolMode::Lower,
                                    "⬇ Lower",
                                );
                            });
                            ui.horizontal(|ui| {
                                ui.selectable_value(
                                    &mut terrain_tools.tool_mode,
                                    super::terrain::TerrainToolMode::Flatten,
                                    "▬ Flatten",
                                );
                                ui.selectable_value(
                                    &mut terrain_tools.tool_mode,
                                    super::terrain::TerrainToolMode::Smooth,
                                    "〰 Smooth",
                                );
                            });
                            ui.separator();
                            ui.add(
                                egui::Slider::new(&mut terrain_tools.brush_size, 1.0..=50.0)
                                    .text("Brush Size"),
                            );
                            ui.add(
                                egui::Slider::new(&mut terrain_tools.brush_strength, 0.01..=1.0)
                                    .text("Strength"),
                            );
                        }
                        super::terrain::TerrainInspectorTab::Paint => {
                            terrain_tools.active = false; // Disable tools for now
                            ui.label("Texture Painting (Coming Soon)");
                        }
                    }
                }
            }
        }
    } else {
        ui.label("Entity not found or has no inspectable components");
    }

    ui.add_space(10.0);
    ui.separator();
    ui.add_space(10.0);

    // Add Component Menu
    ui.vertical_centered(|ui| {
        ui.menu_button(egui::RichText::new("➕ Add Component").strong(), |ui| {
            if editor_state.active_view == crate::editor::EditorView::View3D {
                ui.menu_button("Physics 3D", |ui| {
                    if ui.button("RigidBody (Dynamic)").clicked() {
                        if let Some(entity) = editor_state.selected_entity {
                            commands.entity(entity).insert(RigidBody::Dynamic);
                        }
                        ui.close_menu();
                    }
                    if ui.button("RigidBody (Static)").clicked() {
                        if let Some(entity) = editor_state.selected_entity {
                            commands.entity(entity).insert(RigidBody::Fixed);
                        }
                        ui.close_menu();
                    }
                    if ui.button("Collider (Cuboid)").clicked() {
                        if let Some(entity) = editor_state.selected_entity {
                            commands
                                .entity(entity)
                                .insert(Collider::cuboid(0.5, 0.5, 0.5));
                        }
                        ui.close_menu();
                    }
                    if ui.button("Collider (Ball)").clicked() {
                        if let Some(entity) = editor_state.selected_entity {
                            commands.entity(entity).insert(Collider::ball(0.5));
                        }
                        ui.close_menu();
                    }
                });
            }

            if editor_state.active_view == crate::editor::EditorView::View2D {
                ui.menu_button("Physics 2D", |ui| {
                    if ui.button("RigidBody (Dynamic)").clicked() {
                        if let Some(entity) = editor_state.selected_entity {
                            commands.entity(entity).insert(rapier2d::RigidBody::Dynamic);
                        }
                        ui.close_menu();
                    }
                    if ui.button("Collider (Ball)").clicked() {
                        if let Some(entity) = editor_state.selected_entity {
                            commands
                                .entity(entity)
                                .insert(rapier2d::Collider::ball(10.0));
                        }
                        ui.close_menu();
                    }
                });
            }

            ui.menu_button("Player", |ui| {
                if editor_state.active_view == crate::editor::EditorView::View3D {
                    if ui.button("PlayerController 3D").clicked() {
                        if let Some(entity) = editor_state.selected_entity {
                            commands
                                .entity(entity)
                                .insert(crate::game::PlayerController3D {
                                    speed: 5.0,
                                    jump_force: 10.0,
                                });
                        }
                        ui.close_menu();
                    }
                }
                if editor_state.active_view == crate::editor::EditorView::View2D {
                    if ui.button("PlayerController 2D").clicked() {
                        if let Some(entity) = editor_state.selected_entity {
                            commands
                                .entity(entity)
                                .insert(crate::game::PlayerController2D {
                                    speed: 200.0,
                                    jump_force: 300.0,
                                    ..default()
                                });
                            bevy::log::info!("PlayerController 2D added to entity {:?}", entity);
                        }
                    }
                    ui.close_menu();
                }
            });
            ui.menu_button("🎬 Animation", |ui| {
                if ui.button("Animation Player").clicked() {
                    bevy::log::info!(
                        "Animation Player clicked, entity: {:?}",
                        editor_state.selected_entity
                    );
                    if let Some(entity) = editor_state.selected_entity {
                        commands
                            .entity(entity)
                            .insert(super::animation::AnimationPlayer::default());
                        bevy::log::info!("Animation Player added to entity {:?}", entity);
                    }
                    ui.close_menu();
                }
                if ui.button("Animation State Machine").clicked() {
                    if let Some(entity) = editor_state.selected_entity {
                        commands
                            .entity(entity)
                            .insert(crate::game::AnimationStateMachine::default());
                    }
                    ui.close_menu();
                }
            });
            ui.menu_button("📜 Script", |ui| {
                if ui.button("➕ New Visual Script").clicked() {
                    if let Some(entity) = editor_state.selected_entity {
                        // Create a new visual script
                        let script_name = format!("Script_{}", script_registry.next_id);
                        let script_id =
                            script_registry.create_script(&script_name, super::ScriptType::Visual);

                        // Add EntityScript component
                        commands.entity(entity).insert(super::EntityScript {
                            script_id: Some(script_id),
                            enabled: true,
                        });
                        // Set this entity for script editing
                        editor_state.editing_script_for = Some(entity);
                        editor_state.active_view = super::EditorView::Script;
                    }
                    ui.close_menu();
                }
                if ui.button("➕ New Python Script").clicked() {
                    if let Some(entity) = editor_state.selected_entity {
                        // Create a new python script
                        let script_name = format!("PyScript_{}", script_registry.next_id);
                        let script_id =
                            script_registry.create_script(&script_name, super::ScriptType::Python);

                        // Add EntityScript component
                        commands.entity(entity).insert(super::EntityScript {
                            script_id: Some(script_id),
                            enabled: true,
                        });
                        // Set this entity for script editing
                        editor_state.editing_script_for = Some(entity);
                        editor_state.active_view = super::EditorView::Script;
                    }
                    ui.close_menu();
                }
                if ui.button("📋 Attach Existing").clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("Script", &["script"])
                        .set_title("Select Script")
                        .pick_file()
                    {
                        if let Some(file_name) = path.file_name().and_then(|n| n.to_str()) {
                            let script_name = file_name.trim_end_matches(".script");
                            let script_id =
                                if let Some(id) = script_registry.find_by_name(script_name) {
                                    id
                                } else {
                                    script_registry
                                        .create_script(script_name, super::ScriptType::Visual)
                                };

                            if let Some(entity) = editor_state.selected_entity {
                                commands.entity(entity).insert(super::EntityScript {
                                    script_id: Some(script_id),
                                    enabled: true,
                                });
                            }
                        }
                    }
                    ui.close_menu();
                }
            });
            ui.menu_button("UI", |ui| {
                if ui.button("UI Loader").clicked() {
                    if let Some(entity) = editor_state.selected_entity {
                        commands
                            .entity(entity)
                            .insert(crate::game::ui_loader::UILoader::default());
                    }
                    ui.close_menu();
                }
            });
            ui.menu_button("Debug", |ui| {
                if ui.button("Raycast Visualizer").clicked() {
                    if let Some(entity) = editor_state.selected_entity {
                        let is_2d = editor_state.active_view == crate::editor::EditorView::View2D;
                        commands
                            .entity(entity)
                            .insert(crate::game::RaycastVisualizer {
                                is_2d,
                                direction: if is_2d { Vec3::Y } else { Vec3::Z },
                                ..default()
                            });
                    }
                    ui.close_menu();
                }
            });
            ui.menu_button("Camera", |ui| {
                if ui.button("Camera Follow 2D").clicked() {
                    if let Some(entity) = editor_state.selected_entity {
                        commands
                            .entity(entity)
                            .insert(crate::game::CameraFollow2D::default());
                    }
                    ui.close_menu();
                }
                if ui.button("Parallax Layer").clicked() {
                    if let Some(entity) = editor_state.selected_entity {
                        commands
                            .entity(entity)
                            .insert(crate::game::ParallaxLayer::default());
                    }
                    ui.close_menu();
                }
                if ui.button("Camera Shake").clicked() {
                    if let Some(entity) = editor_state.selected_entity {
                        commands
                            .entity(entity)
                            .insert(super::components::CameraShake::default());
                    }
                    ui.close_menu();
                }
                if ui.button("Camera Zoom").clicked() {
                    if let Some(entity) = editor_state.selected_entity {
                        commands
                            .entity(entity)
                            .insert(super::components::CameraZoom::default());
                    }
                    ui.close_menu();
                }
            });
            ui.menu_button("✨ Particles", |ui| {
                if ui.button("Particle Emitter").clicked() {
                    if let Some(entity) = editor_state.selected_entity {
                        commands
                            .entity(entity)
                            .insert(super::particles::ParticleEmitter::default());
                    }
                    ui.close_menu();
                }
            });

            // Physics 2D Colliders (only in 2D view)
            if editor_state.active_view == super::EditorView::View2D {
                ui.menu_button("⚡ Colliders 2D", |ui| {
                    if ui.button("Circle Collider 2D").clicked() {
                        if let Some(entity) = editor_state.selected_entity {
                            commands
                                .entity(entity)
                                .insert(super::components::CircleCollider2D::default());
                        }
                        ui.close_menu();
                    }
                    if ui.button("Polygon Collider 2D").clicked() {
                        if let Some(entity) = editor_state.selected_entity {
                            commands
                                .entity(entity)
                                .insert(super::components::PolygonCollider2D::default());
                        }
                        ui.close_menu();
                    }
                    if ui.button("Edge Collider 2D").clicked() {
                        if let Some(entity) = editor_state.selected_entity {
                            commands
                                .entity(entity)
                                .insert(super::components::EdgeCollider2D::default());
                        }
                        ui.close_menu();
                    }
                });
                ui.menu_button("🔗 Joints 2D", |ui| {
                    if ui.button("Hinge Joint 2D").clicked() {
                        if let Some(entity) = editor_state.selected_entity {
                            commands
                                .entity(entity)
                                .insert(super::components::HingeJoint2D::default());
                        }
                        ui.close_menu();
                    }
                    if ui.button("Spring Joint 2D").clicked() {
                        if let Some(entity) = editor_state.selected_entity {
                            commands
                                .entity(entity)
                                .insert(super::components::SpringJoint2D::default());
                        }
                        ui.close_menu();
                    }
                    if ui.button("Distance Joint 2D").clicked() {
                        if let Some(entity) = editor_state.selected_entity {
                            commands
                                .entity(entity)
                                .insert(super::components::DistanceJoint2D::default());
                        }
                        ui.close_menu();
                    }
                });
                ui.menu_button("💨 Effectors 2D", |ui| {
                    if ui.button("Platform Effector 2D").clicked() {
                        if let Some(entity) = editor_state.selected_entity {
                            commands
                                .entity(entity)
                                .insert(super::components::PlatformEffector2D::default());
                        }
                        ui.close_menu();
                    }
                    if ui.button("Area Effector 2D").clicked() {
                        if let Some(entity) = editor_state.selected_entity {
                            commands
                                .entity(entity)
                                .insert(super::components::AreaEffector2D::default());
                        }
                        ui.close_menu();
                    }
                    if ui.button("Point Effector 2D").clicked() {
                        if let Some(entity) = editor_state.selected_entity {
                            commands
                                .entity(entity)
                                .insert(super::components::PointEffector2D::default());
                        }
                        ui.close_menu();
                    }
                });
                ui.menu_button("✏️ Rendering 2D", |ui| {
                    if ui.button("Trail Renderer 2D").clicked() {
                        if let Some(entity) = editor_state.selected_entity {
                            commands
                                .entity(entity)
                                .insert(super::components::TrailRenderer2D::default());
                        }
                        ui.close_menu();
                    }
                    if ui.button("Line Renderer 2D").clicked() {
                        if let Some(entity) = editor_state.selected_entity {
                            commands
                                .entity(entity)
                                .insert(super::components::LineRenderer2D::default());
                        }
                        ui.close_menu();
                    }
                });
            }

            // Physics 3D Colliders (only in 3D view)
            if editor_state.active_view == super::EditorView::View3D {
                ui.menu_button("⚡ Colliders 3D", |ui| {
                    if ui.button("Sphere Collider").clicked() {
                        if let Some(entity) = editor_state.selected_entity {
                            commands
                                .entity(entity)
                                .insert(super::components::SphereCollider::default());
                        }
                        ui.close_menu();
                    }
                    if ui.button("Capsule Collider").clicked() {
                        if let Some(entity) = editor_state.selected_entity {
                            commands
                                .entity(entity)
                                .insert(super::components::CapsuleCollider::default());
                        }
                        ui.close_menu();
                    }
                    if ui.button("Mesh Collider").clicked() {
                        if let Some(entity) = editor_state.selected_entity {
                            commands
                                .entity(entity)
                                .insert(super::components::MeshCollider::default());
                        }
                        ui.close_menu();
                    }
                });
                ui.menu_button("🎮 Character", |ui| {
                    if ui.button("Character Controller").clicked() {
                        if let Some(entity) = editor_state.selected_entity {
                            commands
                                .entity(entity)
                                .insert(super::components::CharacterController::default());
                        }
                        ui.close_menu();
                    }
                });
                ui.menu_button("🔗 Joints 3D", |ui| {
                    if ui.button("Hinge Joint").clicked() {
                        if let Some(entity) = editor_state.selected_entity {
                            commands
                                .entity(entity)
                                .insert(super::components::HingeJoint::default());
                        }
                        ui.close_menu();
                    }
                    if ui.button("Spring Joint").clicked() {
                        if let Some(entity) = editor_state.selected_entity {
                            commands
                                .entity(entity)
                                .insert(super::components::SpringJoint::default());
                        }
                        ui.close_menu();
                    }
                    if ui.button("Fixed Joint").clicked() {
                        if let Some(entity) = editor_state.selected_entity {
                            commands
                                .entity(entity)
                                .insert(super::components::FixedJoint::default());
                        }
                        ui.close_menu();
                    }
                });
                ui.menu_button("✏️ Rendering 3D", |ui| {
                    if ui.button("Trail Renderer").clicked() {
                        if let Some(entity) = editor_state.selected_entity {
                            commands
                                .entity(entity)
                                .insert(super::components::TrailRenderer::default());
                        }
                        ui.close_menu();
                    }
                    if ui.button("Line Renderer").clicked() {
                        if let Some(entity) = editor_state.selected_entity {
                            commands
                                .entity(entity)
                                .insert(super::components::LineRenderer::default());
                        }
                        ui.close_menu();
                    }
                });
                ui.menu_button("💡 Lights", |ui| {
                    if ui.button("Spot Light").clicked() {
                        if let Some(entity) = editor_state.selected_entity {
                            commands
                                .entity(entity)
                                .insert(super::components::SpotLightComponent::default());
                        }
                        ui.close_menu();
                    }
                    if ui.button("Directional Light").clicked() {
                        if let Some(entity) = editor_state.selected_entity {
                            commands
                                .entity(entity)
                                .insert(super::components::DirectionalLightComponent::default());
                        }
                        ui.close_menu();
                    }
                });
            }

            // Audio (universal)
            ui.menu_button("🔊 Audio", |ui| {
                if ui.button("Audio Source").clicked() {
                    if let Some(entity) = editor_state.selected_entity {
                        commands
                            .entity(entity)
                            .insert(super::components::AudioSourceComponent::default());
                    }
                    ui.close_menu();
                }
                if ui.button("Audio Listener").clicked() {
                    if let Some(entity) = editor_state.selected_entity {
                        commands
                            .entity(entity)
                            .insert(super::components::AudioListener);
                    }
                    ui.close_menu();
                }
            });
        });
    });

    // Drop Zone for Scripts
    ui.add_space(10.0);
    let (response, payload) =
        ui.dnd_drop_zone::<std::path::PathBuf, _>(egui::Frame::default(), |ui| {
            let response = ui.add(
                egui::Label::new(
                    egui::RichText::new("📥 Drop Script Here to Attach")
                        .color(egui::Color32::GRAY)
                        .italics(),
                )
                .sense(egui::Sense::hover()),
            );
            response
        });

    if let Some(dropped_payload) = payload {
        if let Some(file_name) = dropped_payload.file_name().and_then(|n| n.to_str()) {
            if file_name.ends_with(".script") {
                let script_name = file_name.trim_end_matches(".script");
                let script_id = if let Some(id) = script_registry.find_by_name(script_name) {
                    id
                } else {
                    script_registry.create_script(script_name, super::ScriptType::Visual)
                };

                if let Some(entity) = editor_state.selected_entity {
                    commands.entity(entity).insert(super::EntityScript {
                        script_id: Some(script_id),
                        enabled: true,
                    });
                }
            }
        }
    }
}
