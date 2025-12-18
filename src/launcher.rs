use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};
use std::fs;
use std::path::PathBuf;

use crate::AppState;

pub struct LauncherPlugin;

impl Plugin for LauncherPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LauncherState>()
            .add_systems(Update, launcher_ui.run_if(in_state(AppState::Launcher)));
    }
}

use serde::{Deserialize, Serialize};

#[derive(Resource)]
pub struct LauncherState {
    pub projects: Vec<Project>,
    pub new_project_name: String,
    pub new_project_path: String,
    pub new_project_desc: String,
    pub show_create_modal: bool,
    pub error_message: Option<String>,
    pub search_query: String,
    // Pagination
    pub current_page: usize,
    pub items_per_page: usize,
}

impl Default for LauncherState {
    fn default() -> Self {
        Self {
            projects: load_projects(),
            new_project_name: String::new(),
            new_project_path: "projects".to_string(),
            new_project_desc: String::new(),
            show_create_modal: false,
            error_message: None,
            search_query: String::new(),
            current_page: 0,
            items_per_page: 5,
        }
    }
}

#[derive(Clone)]
pub struct Project {
    pub name: String,
    pub path: PathBuf,
    pub description: String,
    pub icon_path: String,
}

#[derive(Serialize, Deserialize)]
pub struct ProjectMetadata {
    pub name: String,
    pub description: String,
    pub icon_path: String,
}

#[derive(Serialize, Deserialize, Default)]
struct LauncherConfig {
    project_paths: Vec<PathBuf>,
}

fn load_config() -> LauncherConfig {
    if let Ok(content) = fs::read_to_string("launcher_config.json") {
        serde_json::from_str(&content).unwrap_or_default()
    } else {
        LauncherConfig::default()
    }
}

fn save_config(config: &LauncherConfig) {
    if let Ok(json) = serde_json::to_string_pretty(config) {
        let _ = fs::write("launcher_config.json", json);
    }
}

fn load_projects() -> Vec<Project> {
    let mut projects = Vec::new();
    let config = load_config();

    for path in config.project_paths {
        if path.exists() {
            let metadata_path = path.join("project.json");
            let mut description = String::new();
            let mut icon_path = "assets/icons/game_engine_logo.png".to_string();
            let mut name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("Unknown")
                .to_string();

            if let Ok(content) = fs::read_to_string(&metadata_path) {
                if let Ok(metadata) = serde_json::from_str::<ProjectMetadata>(&content) {
                    name = metadata.name;
                    description = metadata.description;
                    icon_path = metadata.icon_path;
                }
            }

            projects.push(Project {
                name,
                path,
                description,
                icon_path,
            });
        }
    }
    projects
}

fn launcher_ui(
    mut contexts: EguiContexts,
    mut state: ResMut<LauncherState>,
    mut next_state: ResMut<NextState<AppState>>,
    mut editor_state: ResMut<crate::editor::EditorState>,
) {
    let Some(ctx) = contexts.try_ctx_mut() else {
        return;
    };

    // --- THEME CONFIGURATION ---
    let bg_color = egui::Color32::from_rgb(10, 10, 12); // Almost black
    let card_bg_color = egui::Color32::from_rgb(18, 20, 24); // Very dark gray
    let border_color = egui::Color32::from_rgb(35, 38, 45);
    let accent_color = egui::Color32::from_rgb(255, 255, 255); // White for some accents
    let text_color = egui::Color32::from_rgb(240, 240, 240);
    let secondary_text_color = egui::Color32::from_rgb(140, 145, 155);
    let button_bg_color = egui::Color32::from_rgb(30, 33, 40);

    // Modal specific colors - Matching launcher theme
    let modal_bg_color = egui::Color32::from_rgb(18, 20, 24); // Solid background
    let modal_border_color = egui::Color32::from_rgb(50, 55, 65);
    let input_bg_color = egui::Color32::from_rgb(28, 32, 38); // Lighter inputs for contrast

    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = bg_color;
    visuals.window_fill = card_bg_color;
    visuals.widgets.noninteractive.bg_fill = card_bg_color;
    visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, text_color);
    visuals.widgets.inactive.bg_fill = card_bg_color;
    ctx.set_visuals(visuals);

    let panel_frame = egui::Frame::default().fill(bg_color);

    egui::CentralPanel::default()
        .frame(panel_frame)
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                let container_width = 900.0;

                ui.allocate_ui_with_layout(
                    egui::vec2(container_width, ui.available_height()),
                    egui::Layout::top_down(egui::Align::Min), // Align everything to the left (start)
                    |ui| {
                        ui.set_width(container_width);
                        ui.add_space(60.0);

                        // --- HEADER ---
                        ui.heading(
                            egui::RichText::new("Projects")
                                .size(42.0)
                                .strong()
                                .color(text_color),
                        );
                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new(
                                "Create a new project or manage your existing ones.",
                            )
                            .size(16.0)
                            .color(secondary_text_color),
                        );

                        ui.add_space(40.0);

                        // --- TOOLBAR (Search + Create) ---
                        ui.horizontal(|ui| {
                            // Search Bar
                            let search_frame = egui::Frame::none()
                                .fill(card_bg_color)
                                .stroke(egui::Stroke::new(1.0, border_color))
                                .rounding(6.0)
                                .inner_margin(10.0);

                            search_frame.show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new("🔍")
                                            .size(16.0)
                                            .color(secondary_text_color),
                                    );
                                    ui.add(
                                        egui::TextEdit::singleline(&mut state.search_query)
                                            .hint_text("Search projects...")
                                            .desired_width(300.0)
                                            .frame(false)
                                            .text_color(text_color),
                                    );
                                });
                            });

                            // Spacer to push Create button to the right
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let create_btn = egui::Button::new(
                                        egui::RichText::new("➕ Create New Project")
                                            .size(14.0)
                                            .strong()
                                            .color(text_color),
                                    )
                                    .fill(egui::Color32::TRANSPARENT)
                                    .frame(false);

                                    if ui.add(create_btn).clicked() {
                                        state.show_create_modal = true;
                                        state.new_project_name.clear();
                                        state.new_project_desc.clear();
                                        state.error_message = None;
                                    }
                                },
                            );
                        });

                        ui.add_space(20.0);
                        ui.separator();
                        ui.add_space(20.0);

                        // --- FILTER & PAGINATION LOGIC ---
                        let projects = state.projects.clone();
                        let filtered_projects: Vec<&Project> = projects
                            .iter()
                            .filter(|p| {
                                state.search_query.is_empty()
                                    || p.name
                                        .to_lowercase()
                                        .contains(&state.search_query.to_lowercase())
                            })
                            .collect();

                        let total_items = filtered_projects.len();
                        let total_pages =
                            (total_items as f32 / state.items_per_page as f32).ceil() as usize;

                        if state.current_page >= total_pages && total_pages > 0 {
                            state.current_page = total_pages - 1;
                        }

                        let start_idx = state.current_page * state.items_per_page;
                        let end_idx = (start_idx + state.items_per_page).min(total_items);

                        let page_projects = if total_items > 0 {
                            &filtered_projects[start_idx..end_idx]
                        } else {
                            &[]
                        };

                        // --- PROJECT LIST ---
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            ui.set_width(container_width);

                            if page_projects.is_empty() {
                                ui.label(
                                    egui::RichText::new("No projects found.")
                                        .color(secondary_text_color),
                                );
                            }

                            for project in page_projects {
                                let card_frame = egui::Frame::none()
                                    .fill(card_bg_color)
                                    .stroke(egui::Stroke::new(1.0, border_color))
                                    .rounding(10.0)
                                    .inner_margin(16.0);

                                card_frame.show(ui, |ui| {
                                    ui.set_width(container_width);
                                    ui.horizontal(|ui| {
                                        // Icon Container
                                        let icon_bg = egui::Color32::from_rgb(25, 28, 34);
                                        egui::Frame::none()
                                            .fill(icon_bg)
                                            .rounding(6.0)
                                            .inner_margin(12.0)
                                            .show(ui, |ui| {
                                                ui.label(
                                                    egui::RichText::new("📁")
                                                        .size(20.0)
                                                        .color(secondary_text_color),
                                                );
                                            });

                                        ui.add_space(15.0);

                                        // Project Info
                                        ui.vertical(|ui| {
                                            ui.label(
                                                egui::RichText::new(&project.name)
                                                    .size(18.0)
                                                    .strong()
                                                    .color(text_color),
                                            );
                                            ui.add_space(4.0);
                                            ui.label(
                                                egui::RichText::new(project.path.to_string_lossy())
                                                    .size(12.0)
                                                    .color(secondary_text_color),
                                            );
                                        });

                                        // Right Side Buttons
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                // Delete Button (Trash Icon)
                                                let delete_btn = egui::Button::new(
                                                    egui::RichText::new("🗑")
                                                        .size(16.0)
                                                        .color(secondary_text_color),
                                                )
                                                .fill(egui::Color32::TRANSPARENT)
                                                .frame(false);

                                                if ui
                                                    .add(delete_btn)
                                                    .on_hover_text("Delete Project")
                                                    .clicked()
                                                {
                                                    if let Err(e) =
                                                        fs::remove_dir_all(&project.path)
                                                    {
                                                        state.error_message = Some(format!(
                                                            "Failed to delete project: {}",
                                                            e
                                                        ));
                                                    } else {
                                                        let mut config = load_config();
                                                        config
                                                            .project_paths
                                                            .retain(|p| p != &project.path);
                                                        save_config(&config);
                                                        state.projects = load_projects();
                                                    }
                                                }

                                                ui.add_space(15.0);

                                                // Open Button (Pill shape)
                                                let open_btn = egui::Button::new(
                                                    egui::RichText::new("▶ Open")
                                                        .size(14.0)
                                                        .strong()
                                                        .color(text_color),
                                                )
                                                .fill(button_bg_color)
                                                .stroke(egui::Stroke::new(1.0, border_color))
                                                .rounding(20.0)
                                                .min_size(egui::vec2(80.0, 36.0));

                                                if ui.add(open_btn).clicked() {
                                                    editor_state.project_root =
                                                        project.path.clone();
                                                    editor_state.current_assets_path =
                                                        project.path.join("assets");
                                                    next_state.set(AppState::Editor);
                                                }
                                            },
                                        );
                                    });
                                });

                                ui.add_space(15.0);
                            }
                        });

                        ui.add_space(30.0);

                        // --- PAGINATION CONTROLS (Centered) ---
                        if total_pages > 1 {
                            ui.vertical_centered(|ui| {
                                // Center the pagination block
                                ui.horizontal(|ui| {
                                    // Prev Button
                                    let prev_btn = egui::Button::new(
                                        egui::RichText::new("<")
                                            .size(14.0)
                                            .color(secondary_text_color),
                                    )
                                    .fill(egui::Color32::TRANSPARENT)
                                    .frame(false);
                                    if ui.add_enabled(state.current_page > 0, prev_btn).clicked() {
                                        state.current_page -= 1;
                                    }

                                    ui.add_space(10.0);

                                    // Page Numbers
                                    for i in 0..total_pages {
                                        let is_current = i == state.current_page;
                                        let text_color = if is_current {
                                            text_color
                                        } else {
                                            secondary_text_color
                                        };
                                        let size = if is_current { 16.0 } else { 14.0 };

                                        let btn = egui::Button::new(
                                            egui::RichText::new(format!("{}", i + 1))
                                                .size(size)
                                                .color(text_color),
                                        )
                                        .fill(egui::Color32::TRANSPARENT)
                                        .frame(false);

                                        if ui.add(btn).clicked() {
                                            state.current_page = i;
                                        }
                                        ui.add_space(5.0);
                                    }

                                    ui.add_space(5.0);

                                    // Next Button
                                    let next_btn = egui::Button::new(
                                        egui::RichText::new(">")
                                            .size(14.0)
                                            .color(secondary_text_color),
                                    )
                                    .fill(egui::Color32::TRANSPARENT)
                                    .frame(false);
                                    if ui
                                        .add_enabled(state.current_page < total_pages - 1, next_btn)
                                        .clicked()
                                    {
                                        state.current_page += 1;
                                    }
                                });
                            });
                        }
                    },
                );
            });
        });

    // --- CREATE PROJECT MODAL ---
    if state.show_create_modal {
        // Overlay background (dimming)
        // Use a high priority layer to ensure it covers the central panel
        // Overlay removed to improve sharpness/focus

        // Override visuals for the modal to ensure visibility
        let mut modal_visuals = egui::Visuals::dark();
        modal_visuals.window_fill = modal_bg_color;
        modal_visuals.widgets.active.bg_fill = input_bg_color;
        modal_visuals.widgets.inactive.bg_fill = input_bg_color;
        modal_visuals.widgets.hovered.bg_fill = input_bg_color;
        ctx.set_visuals(modal_visuals);

        egui::Window::new("Create New Project")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .fixed_size(egui::vec2(500.0, 400.0))
            .frame(
                egui::Frame::none()
                    .fill(modal_bg_color)
                    .rounding(12.0)
                    .stroke(egui::Stroke::new(1.0, modal_border_color)) // Thinner border
                    .shadow(egui::Shadow {
                        offset: egui::vec2(0.0, 8.0),
                        blur: 15.0,
                        spread: 0.0,
                        color: egui::Color32::from_black_alpha(64),
                    }), // Add shadow for depth
            )
            .show(ctx, |ui| {
                ui.set_width(500.0);

                // Header
                ui.allocate_ui(egui::vec2(500.0, 50.0), |ui| {
                    egui::Frame::none()
                        .inner_margin(egui::Margin::symmetric(20.0, 15.0))
                        .show(ui, |ui| {
                            ui.heading(
                                egui::RichText::new("Create New Project")
                                    .size(20.0)
                                    .strong()
                                    .color(text_color),
                            );
                        });
                });

                ui.separator();

                // Body
                egui::Frame::none().inner_margin(20.0).show(ui, |ui| {
                    ui.add_space(10.0);

                    // Helper for styled inputs
                    let styled_input =
                        |ui: &mut egui::Ui, text: &mut String, width: f32, multiline: bool| {
                            let frame = egui::Frame::none()
                                .fill(input_bg_color)
                                .stroke(egui::Stroke::new(1.0, border_color))
                                .rounding(4.0)
                                .inner_margin(8.0);

                            frame.show(ui, |ui| {
                                if multiline {
                                    ui.add(
                                        egui::TextEdit::multiline(text)
                                            .desired_width(width)
                                            .desired_rows(3)
                                            .frame(false)
                                            .text_color(text_color),
                                    );
                                } else {
                                    ui.add(
                                        egui::TextEdit::singleline(text)
                                            .desired_width(width)
                                            .frame(false)
                                            .text_color(text_color),
                                    );
                                }
                            });
                        };

                    // Name Field
                    ui.label(
                        egui::RichText::new("Name")
                            .size(14.0)
                            .strong()
                            .color(secondary_text_color),
                    );
                    ui.add_space(5.0);
                    styled_input(ui, &mut state.new_project_name, 440.0, false);

                    ui.add_space(20.0);

                    // Path Field
                    ui.label(
                        egui::RichText::new("Path")
                            .size(14.0)
                            .strong()
                            .color(secondary_text_color),
                    );
                    ui.add_space(5.0);

                    ui.horizontal(|ui| {
                        styled_input(ui, &mut state.new_project_path, 380.0, false);

                        let browse_btn = egui::Button::new(
                            egui::RichText::new("📂")
                                .size(18.0)
                                .color(secondary_text_color),
                        )
                        .min_size(egui::vec2(40.0, 36.0))
                        .fill(input_bg_color)
                        .stroke(egui::Stroke::new(1.0, border_color))
                        .rounding(4.0);

                        if ui.add(browse_btn).clicked() {
                            if let Some(path) = rfd::FileDialog::new().pick_folder() {
                                state.new_project_path = path.to_string_lossy().to_string();
                            }
                        }
                    });

                    ui.add_space(20.0);

                    // Description Field
                    ui.label(
                        egui::RichText::new("Description")
                            .size(14.0)
                            .strong()
                            .color(secondary_text_color),
                    );
                    ui.add_space(5.0);
                    styled_input(ui, &mut state.new_project_desc, 440.0, true);

                    ui.add_space(20.0);

                    if let Some(err) = &state.error_message {
                        ui.colored_label(egui::Color32::RED, err);
                        ui.add_space(10.0);
                    }
                });

                // Footer
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Max), |ui| {
                    ui.add_space(20.0);
                    ui.horizontal(|ui| {
                        ui.add_space(20.0); // Right margin

                        // Create Button
                        let create_btn = egui::Button::new(
                            egui::RichText::new("Create")
                                .size(14.0)
                                .strong()
                                .color(bg_color),
                        )
                        .fill(text_color)
                        .min_size(egui::vec2(80.0, 36.0))
                        .rounding(6.0);

                        if ui.add(create_btn).clicked() {
                            if state.new_project_name.is_empty() {
                                state.error_message =
                                    Some("Project name cannot be empty".to_string());
                            } else {
                                let project_name = state.new_project_name.clone();
                                let root_path = PathBuf::from(&state.new_project_path);
                                let path = root_path.join(&project_name);

                                if path.exists() {
                                    state.error_message =
                                        Some("Project already exists".to_string());
                                } else {
                                    if let Err(e) = fs::create_dir_all(path.join("assets")) {
                                        state.error_message =
                                            Some(format!("Failed to create assets dir: {}", e));
                                    } else if let Err(e) = fs::create_dir_all(path.join("scripts"))
                                    {
                                        state.error_message =
                                            Some(format!("Failed to create scripts dir: {}", e));
                                    } else if let Err(e) =
                                        fs::create_dir_all(path.join("assets/prefabs"))
                                    {
                                        state.error_message =
                                            Some(format!("Failed to create prefabs dir: {}", e));
                                    } else if let Err(e) =
                                        fs::create_dir_all(path.join("assets/scenes"))
                                    {
                                        state.error_message =
                                            Some(format!("Failed to create scenes dir: {}", e));
                                    } else {
                                        let metadata = ProjectMetadata {
                                            name: project_name.clone(),
                                            description: state.new_project_desc.clone(),
                                            icon_path: "assets/icons/game_engine_logo.png"
                                                .to_string(),
                                        };
                                        if let Ok(json) = serde_json::to_string_pretty(&metadata) {
                                            let _ = fs::write(path.join("project.json"), json);
                                        }
                                        let mut config = load_config();
                                        if !config.project_paths.contains(&path) {
                                            config.project_paths.push(path.clone());
                                            save_config(&config);
                                        }
                                        state.projects = load_projects();
                                        state.show_create_modal = false;
                                    }
                                }
                            }
                        }

                        ui.add_space(10.0);

                        // Cancel Button
                        let cancel_btn = egui::Button::new(
                            egui::RichText::new("Cancel")
                                .size(14.0)
                                .color(secondary_text_color),
                        )
                        .fill(egui::Color32::TRANSPARENT)
                        .frame(false);

                        if ui.add(cancel_btn).clicked() {
                            state.show_create_modal = false;
                        }
                    });
                    ui.separator();
                });
            });
    }
}
