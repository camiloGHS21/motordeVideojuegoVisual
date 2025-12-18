use bevy_egui::egui;
use std::fs;

use bevy::prelude::*;

pub fn assets_panel_ui(
    ui: &mut egui::Ui,
    editor_state: &mut super::EditorState,
    prefab_registry: &mut super::prefabs::PrefabRegistry,
    asset_server: &AssetServer,
    scenes: &Assets<Scene>,
) {
    // Reduced top margin as requested
    ui.add_space(2.0);
    ui.heading("Sistema de Archivos");
    ui.separator();

    // Top Bar: Breadcrumbs and Actions
    ui.horizontal(|ui| {
        if ui.button("⬆ Subir").clicked() {
            if let Some(parent) = editor_state.current_assets_path.parent() {
                // Don't go above project assets folder
                let assets_root = editor_state.project_root.join("assets");
                if parent.starts_with(&assets_root) || parent == assets_root {
                    editor_state.current_assets_path = parent.to_path_buf();
                }
            }
        }

        ui.label(format!(
            "Path: {}",
            editor_state.current_assets_path.display()
        ));

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("➕ Nueva Carpeta").clicked() {
                editor_state.show_new_folder_modal = true;
                editor_state.new_folder_name.clear();
            }

            // Search Bar
            ui.add(
                egui::TextEdit::singleline(&mut editor_state.asset_search_query)
                    .hint_text("🔍 Buscar...")
                    .desired_width(150.0),
            );
        });
    });
    ui.separator();

    ui.horizontal(|ui| {
        // Left: Folder Tree (Restored)
        egui::Resize::default()
            .id_source("assets_tree_resize")
            .default_width(150.0)
            .with_stroke(false)
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.set_min_width(100.0);
                    ui.add_space(4.0);

                    // Root
                    let assets_root = editor_state.project_root.join("assets");
                    if ui
                        .selectable_label(
                            editor_state.current_assets_path == assets_root,
                            "📂 assets",
                        )
                        .clicked()
                    {
                        editor_state.current_assets_path = assets_root.clone();
                    }

                    // Quick Access Folders
                    ui.indent("res_indent", |ui| {
                        let scripts_path = assets_root.join("scripts");
                        if ui
                            .selectable_label(
                                editor_state.current_assets_path == scripts_path,
                                "📁 scripts",
                            )
                            .clicked()
                        {
                            editor_state.current_assets_path = scripts_path;
                        }

                        let prefabs_path = assets_root.join("prefabs");
                        if ui
                            .selectable_label(
                                editor_state.current_assets_path == prefabs_path,
                                "📁 prefabs",
                            )
                            .clicked()
                        {
                            editor_state.current_assets_path = prefabs_path;
                        }
                    });
                });
            });

        ui.separator();

        // Right: File Grid
        let available_width = ui.available_width();
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_width(available_width);

                // Wrap in vertical to ensure bottom padding works correctly
                ui.vertical(|ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(16.0, 16.0);

                        let current_path = editor_state.current_assets_path.clone();

                        // Ensure directory exists
                        if !current_path.exists() {
                            let _ = fs::create_dir_all(&current_path);
                        }

                        if let Ok(entries) = fs::read_dir(&current_path) {
                            let mut entries_vec: Vec<_> = entries.flatten().collect();
                            // Sort: Directories first, then files
                            entries_vec.sort_by(|a, b| {
                                let a_is_dir = a.file_type().map(|t| t.is_dir()).unwrap_or(false);
                                let b_is_dir = b.file_type().map(|t| t.is_dir()).unwrap_or(false);
                                if a_is_dir == b_is_dir {
                                    a.file_name().cmp(&b.file_name())
                                } else {
                                    b_is_dir.cmp(&a_is_dir)
                                }
                            });

                            for entry in entries_vec {
                                if let Ok(file_type) = entry.file_type() {
                                    let path = entry.path();
                                    if let Some(name) = path.file_name() {
                                        let file_name = name.to_string_lossy().to_string();

                                        // Search Filter
                                        if !editor_state.asset_search_query.is_empty()
                                            && !file_name.to_lowercase().contains(
                                                &editor_state.asset_search_query.to_lowercase(),
                                            )
                                        {
                                            continue;
                                        }

                                        let is_dir = file_type.is_dir();

                                        // Item Container with fixed width
                                        // Increased height to 140.0 for better visibility
                                        ui.allocate_ui(egui::vec2(80.0, 140.0), |ui| {
                                            ui.vertical_centered(|ui| {
                                                let icon = if is_dir {
                                                    "📁"
                                                } else if file_name.ends_with(".scn")
                                                    || file_name.ends_with(".ron")
                                                {
                                                    "🎬"
                                                } else if file_name.ends_with(".png")
                                                    || file_name.ends_with(".jpg")
                                                {
                                                    "🖼"
                                                } else if file_name.ends_with(".prefab") {
                                                    "📦"
                                                } else {
                                                    "📄"
                                                };

                                                let btn = if file_name.ends_with(".script") {
                                                    let item_id = egui::Id::new(&path);
                                                    let (rect, response) = ui.allocate_at_least(
                                                        egui::vec2(80.0, 80.0),
                                                        egui::Sense::click_and_drag(),
                                                    );

                                                    if ui
                                                        .memory(|mem| mem.is_being_dragged(item_id))
                                                    {
                                                        ui.output_mut(|o| {
                                                            o.cursor_icon =
                                                                egui::CursorIcon::Grabbing
                                                        });
                                                    }

                                                    let response = ui.dnd_drag_source(
                                                        item_id,
                                                        path.clone(),
                                                        |ui| {
                                                            ui.label(
                                                                egui::RichText::new(icon)
                                                                    .size(32.0),
                                                            );
                                                            ui.label(&file_name);
                                                        },
                                                    );

                                                    ui.add(
                                                        egui::Button::new(
                                                            egui::RichText::new(icon).size(32.0),
                                                        )
                                                        .frame(false),
                                                    )
                                                } else {
                                                    ui.add(
                                                        egui::Button::new(
                                                            egui::RichText::new(icon).size(32.0),
                                                        )
                                                        .frame(false),
                                                    )
                                                };

                                                let btn = btn.on_hover_text(&file_name);

                                                // Context Menu
                                                btn.context_menu(|ui| {
                                                    if ui.button("Renombrar").clicked() {
                                                        editor_state.renaming_asset =
                                                            Some(path.clone());
                                                        editor_state.asset_rename_buffer =
                                                            file_name.clone();
                                                        ui.close_menu();
                                                    }
                                                    if ui.button("Eliminar").clicked() {
                                                        if is_dir {
                                                            let _ = fs::remove_dir_all(&path);
                                                        } else {
                                                            let _ = fs::remove_file(&path);
                                                        }
                                                        ui.close_menu();
                                                    }
                                                });

                                                if btn.clicked() {
                                                    if !is_dir {
                                                        editor_state.selected_asset =
                                                            Some(path.clone());
                                                    }

                                                    if is_dir {
                                                        editor_state.current_assets_path =
                                                            path.clone();
                                                        editor_state.asset_search_query.clear();
                                                    } else if file_name.ends_with(".prefab") {
                                                        // Load and spawn prefab
                                                        if let Ok(id) = prefab_registry
                                                            .load_prefab(path.to_str().unwrap())
                                                        {
                                                            editor_state.prefab_spawn_request =
                                                                Some((
                                                                    id,
                                                                    bevy::prelude::Vec3::ZERO,
                                                                ));
                                                        }
                                                    }
                                                }

                                                // Rename Input
                                                if let Some(renaming) = &editor_state.renaming_asset
                                                {
                                                    if renaming == &path {
                                                        let response = ui.text_edit_singleline(
                                                            &mut editor_state.asset_rename_buffer,
                                                        );
                                                        if response.lost_focus()
                                                            && ui.input(|i| {
                                                                i.key_pressed(egui::Key::Enter)
                                                            })
                                                        {
                                                            let new_path =
                                                                path.parent().unwrap().join(
                                                                    &editor_state
                                                                        .asset_rename_buffer,
                                                                );
                                                            let _ = fs::rename(&path, new_path);
                                                            editor_state.renaming_asset = None;
                                                        }
                                                    } else {
                                                        ui.label(
                                                            egui::RichText::new(&file_name)
                                                                .size(12.0),
                                                        );
                                                    }
                                                } else {
                                                    ui.label(
                                                        egui::RichText::new(&file_name).size(12.0),
                                                    );
                                                }
                                            });
                                        });
                                    }
                                }
                            }
                        }
                    });
                    // Add significant bottom padding to scroll area (outside horizontal_wrapped)
                    ui.add_space(60.0);
                });
            });

        if let Some(selected_path) = &editor_state.selected_asset {
            ui.separator();
            egui::SidePanel::right("asset_preview_panel")
                .resizable(true)
                .default_width(250.0)
                .show_inside(ui, |ui| {
                    ui.heading("Vista Previa");
                    ui.separator();

                    let file_name = selected_path.file_name().unwrap().to_string_lossy();
                    ui.label(format!("Archivo: {}", file_name));

                    if file_name.ends_with(".3ds")
                        || file_name.ends_with(".obj")
                        || file_name.ends_with(".glb")
                        || file_name.ends_with(".gltf")
                    {
                        let assets_root = editor_state.project_root.join("assets");
                        if let Ok(relative_path) = selected_path.strip_prefix(&assets_root) {
                            let relative_path_str = relative_path.to_string_lossy().to_string();

                            let should_load = match &editor_state.preview_scene_path {
                                Some(current) => current != &relative_path_str,
                                None => true,
                            };

                            if should_load {
                                let handle = asset_server.load(relative_path_str.clone());
                                editor_state.preview_scene_handle = Some(handle);
                                editor_state.preview_scene_path = Some(relative_path_str);
                            }
                        }

                        if let Some(handle) = &editor_state.preview_scene_handle {
                            if let Some(scene) = scenes.get(handle) {
                                ui.label("Objetos:");
                                egui::ScrollArea::vertical().show(ui, |ui| {
                                    for entity in scene.world.iter_entities() {
                                        if let Some(name) = entity.get::<Name>() {
                                            if ui.button(name.as_str()).clicked() {
                                                if let Ok(rel) =
                                                    selected_path.strip_prefix(&assets_root)
                                                {
                                                    let asset_path = format!(
                                                        "{}#{}",
                                                        rel.to_string_lossy(),
                                                        name.as_str()
                                                    );
                                                    editor_state.prefab_spawn_request =
                                                        Some((asset_path, Vec3::ZERO));
                                                }
                                            }
                                        }
                                    }
                                });
                            } else {
                                ui.spinner();
                                ui.label("Cargando...");
                            }
                        }
                    } else {
                        editor_state.preview_scene_handle = None;
                        editor_state.preview_scene_path = None;
                    }
                });
        }
    });

    // New Folder Modal
    if editor_state.show_new_folder_modal {
        egui::Window::new("Nueva Carpeta")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ui.ctx(), |ui| {
                ui.label("Nombre de la carpeta:");
                ui.text_edit_singleline(&mut editor_state.new_folder_name);
                ui.horizontal(|ui| {
                    if ui.button("Cancelar").clicked() {
                        editor_state.show_new_folder_modal = false;
                    }
                    if ui.button("Crear").clicked() {
                        let new_path = editor_state
                            .current_assets_path
                            .join(&editor_state.new_folder_name);
                        let _ = fs::create_dir_all(new_path);
                        editor_state.show_new_folder_modal = false;
                    }
                });
            });
    }
}
