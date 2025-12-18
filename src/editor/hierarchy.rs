use super::EditorState;
use bevy::prelude::*;
use bevy_egui::egui;
use bevy_mod_picking::prelude::*;

/// Request to duplicate an entity
#[derive(Event)]
pub struct DuplicateEntityRequest(pub Entity);

pub fn hierarchy_ui(
    ui: &mut egui::Ui,
    editor_state: &mut EditorState,
    query: &Query<(
        Entity,
        Option<&Name>,
        Option<&Children>,
        Option<&Parent>,
        Option<&super::EditorMode3D>,
        Option<&super::EditorMode2D>,
    )>,
    prefab_query: &Query<(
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
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    prefab_registry: &mut super::prefabs::PrefabRegistry,
    script_registry: &mut super::ScriptRegistry,
) {
    let is_3d_mode = editor_state.active_view == super::EditorView::View3D;
    let is_2d_mode = editor_state.active_view == super::EditorView::View2D;

    // Collect all entities that match the current mode
    let mut valid_entities = std::collections::HashSet::new();
    for (e, name, _, _, mode_3d, mode_2d) in query.iter() {
        if name.is_none() {
            continue;
        }
        let mode_matches = match (is_3d_mode, is_2d_mode) {
            (true, _) => mode_3d.is_some() || (mode_3d.is_none() && mode_2d.is_none()),
            (_, true) => mode_2d.is_some() || (mode_3d.is_none() && mode_2d.is_none()),
            _ => true,
        };
        if mode_matches {
            valid_entities.insert(e);
        }
    }

    // Collect roots (entities with no parent or parent not in valid_entities)
    let mut roots: Vec<Entity> = query
        .iter()
        .filter(|(e, _, _, parent, _, _)| {
            valid_entities.contains(e)
                && (parent.is_none() || !valid_entities.contains(&parent.unwrap().get()))
        })
        .map(|(e, _, _, _, _, _)| e)
        .collect();

    // Sort roots by index for stability
    roots.sort_by_key(|e| e.index());

    // Toolbar
    ui.horizontal(|ui| {
        ui.menu_button("➕ Add", |ui| {
            // Only show 3D objects in 3D mode
            if editor_state.active_view == super::EditorView::View3D {
                ui.menu_button("3D Objects", |ui| {
                    if ui.button("🧊 Cube").clicked() {
                        spawn_cube(commands, meshes, materials);
                        ui.close_menu();
                    }
                    if ui.button("⚪ Sphere").clicked() {
                        spawn_sphere(commands, meshes, materials);
                        ui.close_menu();
                    }
                    if ui.button("🔷 Cylinder").clicked() {
                        spawn_cylinder(commands, meshes, materials);
                        ui.close_menu();
                    }
                    if ui.button("📐 Plane").clicked() {
                        spawn_plane(commands, meshes, materials);
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("🎭 3D Model").clicked() {
                        spawn_3d_model(commands);
                        ui.close_menu();
                    }
                });
                ui.menu_button("Lights", |ui| {
                    if ui.button("💡 Point Light").clicked() {
                        spawn_point_light(commands);
                        ui.close_menu();
                    }
                    if ui.button("☀️ Directional Light").clicked() {
                        spawn_directional_light(commands);
                        ui.close_menu();
                    }
                    if ui.button("🔦 Spot Light").clicked() {
                        spawn_spot_light(commands);
                        ui.close_menu();
                    }
                });
                ui.menu_button("UI", |ui| {
                    if ui.button("Button").clicked() {
                        spawn_ui_button(commands);
                        ui.close_menu();
                    }
                    if ui.button("Label").clicked() {
                        spawn_ui_label(commands);
                        ui.close_menu();
                    }
                    if ui.button("Panel").clicked() {
                        spawn_ui_panel(commands);
                        ui.close_menu();
                    }
                    if ui.button("Image").clicked() {
                        spawn_ui_image(commands);
                        ui.close_menu();
                    }
                    if ui.button("Slider").clicked() {
                        spawn_ui_slider(commands);
                        ui.close_menu();
                    }
                    if ui.button("TextField").clicked() {
                        spawn_ui_textfield(commands);
                        ui.close_menu();
                    }
                    if ui.button("Toggle").clicked() {
                        spawn_ui_toggle(commands);
                        ui.close_menu();
                    }
                    if ui.button("Dropdown").clicked() {
                        spawn_ui_dropdown(commands);
                        ui.close_menu();
                    }
                });
            }

            // Only show 2D objects in 2D mode
            if editor_state.active_view == super::EditorView::View2D {
                ui.menu_button("2D Objects", |ui| {
                    if ui.button("🖼️ Sprite").clicked() {
                        spawn_sprite(commands);
                        ui.close_menu();
                    }
                    if ui.button("🗺️ Tilemap").clicked() {
                        spawn_tilemap(commands);
                        ui.close_menu();
                    }
                    if ui.button("✨ Particle 2D").clicked() {
                        spawn_particle_2d(commands);
                        ui.close_menu();
                    }
                    if ui.button("📷 Camera 2D").clicked() {
                        spawn_camera_2d(commands);
                        ui.close_menu();
                    }
                });
            }

            ui.menu_button("Effects", |ui| {
                if ui.button("✨ Particle Emitter").clicked() {
                    spawn_particle_emitter(commands);
                    ui.close_menu();
                }
                if ui.button("🔊 Audio Source").clicked() {
                    spawn_audio_source(commands);
                    ui.close_menu();
                }
            });
            ui.menu_button("UI", |ui| {
                if ui.button("🖥️ Canvas").clicked() {
                    spawn_ui_canvas(commands);
                    ui.close_menu();
                }
                if ui.button("🔘 Button").clicked() {
                    spawn_ui_button(commands);
                    ui.close_menu();
                }
                if ui.button("📝 Label").clicked() {
                    spawn_ui_label(commands);
                    ui.close_menu();
                }
                if ui.button("⬜ Panel").clicked() {
                    spawn_ui_panel(commands);
                    ui.close_menu();
                }
                if ui.button("📊 Progress Bar").clicked() {
                    spawn_ui_progress(commands);
                    ui.close_menu();
                }
                if ui.button("📂 UI Loader").clicked() {
                    spawn_ui_loader(commands);
                    ui.close_menu();
                }
            });
            ui.separator();
            if ui.button("📦 Empty Object").clicked() {
                commands.spawn((SpatialBundle::default(), Name::new("Empty")));
                ui.close_menu();
            }
        });

        // Duplicate button
        if ui
            .add_enabled(
                editor_state.selected_entity.is_some(),
                egui::Button::new("📋"),
            )
            .on_hover_text("Duplicate")
            .clicked()
        {
            if let Some(entity) = editor_state.selected_entity {
                // Simplified duplication for now
                if let Ok((_, name, _, _, _, _)) = query.get(entity) {
                    let name_str = name.map(|n| n.as_str()).unwrap_or("Entity");
                    commands.spawn((
                        SpatialBundle::from_transform(Transform::from_xyz(1.0, 0.0, 0.0)), // Offset slightly
                        Name::new(format!("{} (Copy)", name_str)),
                    ));
                }
            }
        }

        // Delete button
        if ui
            .add_enabled(
                editor_state.selected_entity.is_some(),
                egui::Button::new("🗑️"),
            )
            .on_hover_text("Delete")
            .clicked()
        {
            if let Some(entity) = editor_state.selected_entity.take() {
                commands.entity(entity).despawn_recursive();
            }
        }
    });

    ui.separator();

    // Search filter
    ui.horizontal(|ui| {
        ui.label("🔍");
        // Could add search box here in future
    });

    egui::ScrollArea::vertical().show(ui, |ui| {
        // Drop zone for unparenting (dropping to root)
        let root_rect = ui.available_rect_before_wrap();

        // Recursive drawing
        for root in roots {
            draw_entity_node(ui, root, query, editor_state, commands, &valid_entities);
        }

        // Handle drop to root (empty space)
        let remaining_space = ui.allocate_response(ui.available_size(), egui::Sense::drag());
        if remaining_space.hovered() {
            if let Some(dragged_entity) = editor_state.dragged_entity {
                ui.painter().rect_stroke(
                    remaining_space.rect,
                    0.0,
                    egui::Stroke::new(2.0, egui::Color32::GREEN),
                );
                if ui.input(|i| i.pointer.any_released()) {
                    commands.entity(dragged_entity).remove_parent();
                    editor_state.dragged_entity = None;
                }
            }
        }
    });

    // Cleanup drag state if released and not handled
    if ui.input(|i| i.pointer.any_released()) {
        editor_state.dragged_entity = None;
    }
}

fn draw_entity_node(
    ui: &mut egui::Ui,
    entity: Entity,
    query: &Query<(
        Entity,
        Option<&Name>,
        Option<&Children>,
        Option<&Parent>,
        Option<&super::EditorMode3D>,
        Option<&super::EditorMode2D>,
    )>,
    editor_state: &mut EditorState,
    commands: &mut Commands,
    valid_entities: &std::collections::HashSet<Entity>,
) {
    if let Ok((_, name, children, _, _, _)) = query.get(entity) {
        let name_str = name.map(|n| n.as_str()).unwrap_or("Entity");
        // Filter hidden entities
        if name_str == "Main Camera" || name_str == "Editor Grid 3D" || name_str == "Editor Grid 2D"
        {
            return;
        }

        let icon = get_entity_icon(name_str);
        let label_text = format!("{} {}", icon, name_str);
        let is_selected = Some(entity) == editor_state.selected_entity;

        let id = ui.make_persistent_id(entity);

        // Use CollapsingState for custom header interaction
        let mut state =
            egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, true);

        let mut header_rect = egui::Rect::NAN;

        // Draw the header manually to keep ownership of state
        let mut header_rect = egui::Rect::NAN;

        ui.horizontal(|ui| {
            // Toggle Button
            let icon = if state.is_open() { "▼" } else { "▶" };
            if ui
                .add(egui::Button::new(icon).frame(false).small())
                .clicked()
            {
                state.toggle(ui);
            }

            // Renaming Logic
            if editor_state.renaming_entity == Some(entity) {
                let _ = name_str; // unused in this branch
                let response = ui.add(egui::TextEdit::singleline(&mut editor_state.rename_buffer));

                if response.lost_focus() || ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    if !editor_state.rename_buffer.is_empty() {
                        commands
                            .entity(entity)
                            .insert(Name::new(editor_state.rename_buffer.clone()));
                    }
                    editor_state.renaming_entity = None;
                }
                response.request_focus();
            } else {
                // Custom label that handles drag and click using Button
                let response = ui.add(
                    egui::Button::new(label_text)
                        .selected(is_selected)
                        .frame(false)
                        .sense(egui::Sense::click_and_drag()),
                );
                header_rect = response.rect;

                // Handle selection
                if response.clicked() {
                    editor_state.selected_entity = Some(entity);
                }
                if response.double_clicked() {
                    editor_state.focus_request = Some(entity);
                }

                // Handle drag
                if response.dragged() {
                    ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::Grabbing);
                }
                if response.drag_started() {
                    editor_state.dragged_entity = Some(entity);
                }

                // Context Menu on label
                response.context_menu(|ui| {
                    if ui.button("✏️ Rename").clicked() {
                        editor_state.renaming_entity = Some(entity);
                        editor_state.rename_buffer = name_str.to_string();
                        ui.close_menu();
                    }
                    if ui.button("📋 Duplicate").clicked() {
                        ui.close_menu();
                    }
                    if ui.button("🗑️ Delete").clicked() {
                        commands.entity(entity).despawn_recursive();
                        if editor_state.selected_entity == Some(entity) {
                            editor_state.selected_entity = None;
                        }
                        ui.close_menu();
                    }
                });
            }
        });

        // Drop Target Logic (on the label rect)
        if let Some(dragged_entity) = editor_state.dragged_entity {
            if dragged_entity != entity {
                // Check if hovering the label rect
                // Note: header_rect is updated in the closure above
                if header_rect.contains(ui.input(|i| i.pointer.hover_pos().unwrap_or_default())) {
                    ui.painter().rect_stroke(
                        header_rect,
                        0.0,
                        egui::Stroke::new(2.0, egui::Color32::YELLOW),
                    );

                    if ui.input(|i| i.pointer.any_released()) {
                        commands.entity(dragged_entity).set_parent(entity);
                        editor_state.dragged_entity = None;
                    }
                }
            }
        }

        if state.is_open() {
            ui.indent(id, |ui| {
                if let Some(children) = children {
                    for child in children {
                        if valid_entities.contains(child) {
                            draw_entity_node(
                                ui,
                                *child,
                                query,
                                editor_state,
                                commands,
                                valid_entities,
                            );
                        }
                    }
                }
            });
        }
        state.store(ui.ctx());
    }
}

fn get_entity_icon(name: &str) -> &'static str {
    if name.contains("Cubo") || name.contains("Cube") {
        "🧊"
    } else if name.contains("Esfera") || name.contains("Sphere") {
        "⚪"
    } else if name.contains("Luz") || name.contains("Point Light") {
        "💡"
    } else if name.contains("Luz") || name.contains("Directional Light") {
        "☀️"
    } else if name.contains("Luz") || name.contains("Spot Light") {
        "🔦"
    } else if name.contains("Camera") || name.contains("Camara") {
        "📷"
    } else if name.contains("Plano") || name.contains("Plane") {
        "📐"
    } else if name.contains("Cylinder") {
        "🔷"
    } else if name.contains("Sprite") {
        "🖼️"
    } else if name.contains("Tilemap") {
        "🗺️"
    } else if name.contains("Particle") {
        "✨"
    } else if name.contains("Canvas") {
        "🖥️"
    } else if name.contains("Button") {
        "🔘"
    } else if name.contains("Label") {
        "📝"
    } else if name.contains("Panel") {
        "⬜"
    } else if name.contains("Progress") {
        "📊"
    } else if name.contains("Audio") {
        "🔊"
    } else if name.contains("3D Model") || name.contains("Model") {
        "🎭"
    } else {
        "📦"
    }
}

fn spawn_cube(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    commands.spawn((
        PbrBundle {
            mesh: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
            material: materials.add(Color::srgb(0.8, 0.7, 0.6)),
            transform: Transform::from_xyz(0.0, 0.5, 0.0),
            ..default()
        },
        Pickable::default(),
        Interaction::default(),
        PickSelection::default(),
        // bevy_transform_gizmo::GizmoTransformable,
        Name::new("Cube"),
        super::EditorMode3D,
    ));
}

fn spawn_sphere(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    commands.spawn((
        PbrBundle {
            mesh: meshes.add(Sphere::new(0.5).mesh().ico(5).unwrap()),
            material: materials.add(Color::srgb(0.8, 0.7, 0.6)),
            transform: Transform::from_xyz(0.0, 0.5, 0.0),
            ..default()
        },
        Pickable::default(),
        Interaction::default(),
        PickSelection::default(),
        // bevy_transform_gizmo::GizmoTransformable,
        Name::new("Sphere"),
        super::EditorMode3D,
    ));
}

fn spawn_cylinder(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    commands.spawn((
        PbrBundle {
            mesh: meshes.add(Cylinder::new(0.5, 1.0)),
            material: materials.add(Color::srgb(0.8, 0.7, 0.6)),
            transform: Transform::from_xyz(0.0, 0.5, 0.0),
            ..default()
        },
        Pickable::default(),
        Interaction::default(),
        PickSelection::default(),
        // bevy_transform_gizmo::GizmoTransformable,
        Name::new("Cylinder"),
        super::EditorMode3D,
    ));
}

fn spawn_plane(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    commands.spawn((
        PbrBundle {
            mesh: meshes.add(Plane3d::default().mesh().size(10.0, 10.0)),
            material: materials.add(Color::srgb(0.3, 0.5, 0.3)),
            ..default()
        },
        Pickable::default(),
        Interaction::default(),
        PickSelection::default(),
        Name::new("Plane"),
        super::EditorMode3D,
    ));
}

/// Spawns a 3D model entity with ModelLoader component
fn spawn_3d_model(commands: &mut Commands) {
    commands.spawn((
        SpatialBundle::from_transform(Transform::from_xyz(0.0, 0.0, 0.0)),
        super::model_loader::ModelLoader::default(),
        Pickable::default(),
        Interaction::default(),
        PickSelection::default(),
        Name::new("3D Model"),
        super::EditorMode3D,
    ));
}

fn spawn_point_light(commands: &mut Commands) {
    commands.spawn((
        PointLightBundle {
            point_light: PointLight {
                intensity: 1500.0,
                shadows_enabled: true,
                ..default()
            },
            transform: Transform::from_xyz(0.0, 4.0, 0.0),
            ..default()
        },
        Name::new("Point Light"),
    ));
}

fn spawn_directional_light(commands: &mut Commands) {
    commands.spawn((
        DirectionalLightBundle {
            directional_light: DirectionalLight {
                illuminance: 10000.0,
                shadows_enabled: true,
                ..default()
            },
            transform: Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.5, 0.5, 0.0)),
            ..default()
        },
        Name::new("Directional Light"),
    ));
}

fn spawn_spot_light(commands: &mut Commands) {
    commands.spawn((
        SpotLightBundle {
            spot_light: SpotLight {
                intensity: 1500.0,
                shadows_enabled: true,
                ..default()
            },
            transform: Transform::from_xyz(0.0, 4.0, 0.0).looking_at(Vec3::ZERO, Vec3::Y),
            ..default()
        },
        Name::new("Spot Light"),
    ));
}

fn spawn_sprite(commands: &mut Commands) {
    commands.spawn((
        SpriteBundle {
            sprite: Sprite {
                color: Color::srgb(1.0, 1.0, 1.0),
                custom_size: Some(Vec2::new(100.0, 100.0)),
                ..default()
            },
            ..default()
        },
        super::sprite2d::SpriteRenderer::default(),
        super::sprite2d::SpritesheetAnimator::default(),
        Name::new("Sprite"),
        super::EditorMode2D,
    ));
}

fn spawn_particle_emitter(commands: &mut Commands) {
    commands.spawn((
        SpatialBundle::from_transform(Transform::from_xyz(0.0, 1.0, 0.0)),
        super::particles::ParticleEmitter::default(),
        Name::new("Particle Emitter"),
    ));
}

fn spawn_audio_source(commands: &mut Commands) {
    commands.spawn((
        SpatialBundle::from_transform(Transform::from_xyz(0.0, 1.0, 0.0)),
        super::audio::AudioSource::default(),
        Name::new("Audio Source"),
    ));
}

fn spawn_ui_canvas(commands: &mut Commands) {
    commands.spawn((super::game_ui::UICanvas::default(), Name::new("UI Canvas")));
}

fn spawn_ui_button(commands: &mut Commands) {
    commands.spawn((
        super::game_ui::UIButton::default(),
        super::game_ui::UIRect::default(),
        Pickable::default(),
        Interaction::default(),
        PickSelection::default(),
        Name::new("UI Button"),
    ));
}

fn spawn_ui_label(commands: &mut Commands) {
    commands.spawn((
        super::game_ui::UILabel::default(),
        super::game_ui::UIRect::default(),
        Pickable::default(),
        Interaction::default(),
        PickSelection::default(),
        Name::new("UI Label"),
    ));
}

fn spawn_ui_panel(commands: &mut Commands) {
    commands.spawn((
        super::game_ui::UIPanel::default(),
        super::game_ui::UIRect {
            size: bevy::math::Vec2::new(200.0, 150.0),
            ..Default::default()
        },
        Pickable::default(),
        Interaction::default(),
        PickSelection::default(),
        Name::new("UI Panel"),
    ));
}

fn spawn_ui_progress(commands: &mut Commands) {
    commands.spawn((
        super::game_ui::UIProgressBar::default(),
        super::game_ui::UIRect {
            size: bevy::math::Vec2::new(200.0, 20.0),
            ..Default::default()
        },
        Pickable::default(),
        Interaction::default(),
        PickSelection::default(),
        Name::new("UI Progress Bar"),
    ));
}

fn spawn_ui_image(commands: &mut Commands) {
    commands.spawn((
        super::game_ui::UIImage::default(),
        super::game_ui::UIRect::default(),
        Pickable::default(),
        Interaction::default(),
        PickSelection::default(),
        Name::new("UI Image"),
    ));
}

fn spawn_ui_slider(commands: &mut Commands) {
    commands.spawn((
        super::game_ui::UISlider::default(),
        super::game_ui::UIRect::default(),
        Pickable::default(),
        Interaction::default(),
        PickSelection::default(),
        Name::new("UI Slider"),
    ));
}

fn spawn_ui_textfield(commands: &mut Commands) {
    commands.spawn((
        super::game_ui::UITextField::default(),
        super::game_ui::UIRect::default(),
        Pickable::default(),
        Interaction::default(),
        PickSelection::default(),
        Name::new("UI TextField"),
    ));
}

fn spawn_ui_toggle(commands: &mut Commands) {
    commands.spawn((
        super::game_ui::UIToggle::default(),
        super::game_ui::UIRect::default(),
        Pickable::default(),
        Interaction::default(),
        PickSelection::default(),
        Name::new("UI Toggle"),
    ));
}

fn spawn_ui_dropdown(commands: &mut Commands) {
    commands.spawn((
        super::game_ui::UIDropdown::default(),
        super::game_ui::UIRect::default(),
        Pickable::default(),
        Interaction::default(),
        PickSelection::default(),
        Name::new("UI Dropdown"),
    ));
}

fn spawn_tilemap(commands: &mut Commands) {
    commands.spawn((
        SpatialBundle::from_transform(Transform::from_xyz(0.0, 0.0, 0.0)),
        super::tilemap::Tilemap::new(20, 15, bevy::math::Vec2::new(16.0, 16.0)),
        Name::new("Tilemap"),
        super::EditorMode2D,
    ));
}

fn spawn_particle_2d(commands: &mut Commands) {
    commands.spawn((
        SpatialBundle::from_transform(Transform::from_xyz(0.0, 0.0, 0.0)),
        super::particles::ParticleEmitter::default(),
        Name::new("Particle Emitter 2D"),
        super::EditorMode2D,
    ));
}

fn spawn_camera_2d(commands: &mut Commands) {
    commands.spawn((
        Camera2dBundle {
            transform: Transform::from_xyz(0.0, 0.0, 10.0),
            ..default()
        },
        Name::new("Camera 2D"),
        super::EditorMode2D,
    ));
}

fn spawn_ui_loader(commands: &mut Commands) {
    commands.spawn((
        crate::game::ui_loader::UILoader::default(),
        SpatialBundle::default(),
        Name::new("UI Loader"),
    ));
}
