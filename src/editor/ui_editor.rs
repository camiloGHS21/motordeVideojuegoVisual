// UI Editor - Simplified version integrated into main editor
// UI elements appear in Hierarchy, properties in Inspector

use bevy::prelude::*;
use bevy_egui::egui;
use serde::{Deserialize, Serialize};

use super::game_ui::*;

// ============================================================================
// UI EDITOR STATE
// ============================================================================

pub use crate::game::ui_loader::{TextAlign, UIBuilderElement, UIBuilderElementType, UISceneFile};

// ============================================================================
// UI EDITOR STATE
// ============================================================================

#[derive(Resource)]
pub struct UIEditorState {
    pub is_open: bool,
    pub selected_element: Option<Entity>,
    pub selected_ui_element: Option<u64>,
    pub canvas_zoom: f32,
    pub snap_to_grid: bool,
    pub grid_size: f32,
    pub show_grid: bool,
    pub current_file: Option<String>,
    pub is_dirty: bool,
    pub elements: Vec<UIBuilderElement>,
    pub next_element_id: u64,
    // Drag/resize state
    pub is_dragging: bool,
    pub is_resizing: bool,
    pub resize_handle: ResizeHandle,
    pub drag_start_pos: [f32; 2],
    pub drag_start_element_pos: [f32; 2],
    pub drag_start_element_size: [f32; 2],
    // Toolbox state
    pub toolbox_containers_open: bool,
    pub toolbox_controls_open: bool,
    pub toolbox_display_open: bool,
    pub toolbox_layout_open: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum ResizeHandle {
    #[default]
    None,
    TopLeft,
    Top,
    TopRight,
    Right,
    BottomRight,
    Bottom,
    BottomLeft,
    Left,
}

// ============================================================================
// UI SCENE DATA (for save/load)
// ============================================================================

// New UI Components
#[derive(Component)]
pub struct UIDropdown {
    pub options: Vec<String>,
    pub selected_index: Option<usize>,
    pub placeholder: String,
    pub is_open: bool,
    pub background_color: Color,
    pub text_color: Color,
}

impl Default for UIDropdown {
    fn default() -> Self {
        Self {
            options: vec![
                "Option 1".to_string(),
                "Option 2".to_string(),
                "Option 3".to_string(),
            ],
            selected_index: None,
            placeholder: "Select...".to_string(),
            is_open: false,
            background_color: Color::srgba(0.15, 0.15, 0.15, 1.0),
            text_color: Color::WHITE,
        }
    }
}

#[derive(Component)]
pub struct UIToggle {
    pub is_on: bool,
    pub label: String,
    pub on_color: Color,
    pub off_color: Color,
    pub size: f32,
}

impl Default for UIToggle {
    fn default() -> Self {
        Self {
            is_on: false,
            label: "Toggle".to_string(),
            on_color: Color::srgba(0.2, 0.8, 0.4, 1.0),
            off_color: Color::srgba(0.4, 0.4, 0.4, 1.0),
            size: 20.0,
        }
    }
}

// ============================================================================
// MINIMAL UI EDITOR WINDOW (info only)
// ============================================================================

impl Default for UIEditorState {
    fn default() -> Self {
        Self {
            is_open: false,
            selected_element: None,
            selected_ui_element: None,
            canvas_zoom: 1.0,
            snap_to_grid: true,
            grid_size: 10.0,
            show_grid: true,
            current_file: None,
            is_dirty: false,
            elements: Vec::new(),
            next_element_id: 1,
            is_dragging: false,
            is_resizing: false,
            resize_handle: ResizeHandle::None,
            drag_start_pos: [0.0, 0.0],
            drag_start_element_pos: [0.0, 0.0],
            drag_start_element_size: [0.0, 0.0],
            toolbox_containers_open: true,
            toolbox_controls_open: true,
            toolbox_display_open: false,
            toolbox_layout_open: false,
        }
    }
}

pub fn ui_editor_window(mut egui_ctx: bevy_egui::EguiContexts, mut state: ResMut<UIEditorState>) {
    // UI Editor integrated into main editor - this is just an info window
    if !state.is_open {
        return;
    }

    let Some(ctx) = egui_ctx.try_ctx_mut() else {
        return;
    };

    let mut open = state.is_open;
    let mut should_close = false;

    egui::Window::new("🎨 UI Editor Info")
        .open(&mut open)
        .default_size([400.0, 250.0])
        .resizable(true)
        .show(ctx, |ui| {
            ui.heading("UI Editing is Integrated");
            ui.separator();
            ui.add_space(8.0);

            ui.label("The UI system is now integrated into the main editor:");
            ui.add_space(8.0);

            ui.group(|ui| {
                ui.label("📋 Add → UI  in the Hierarchy to add UI elements");
                ui.label("🔍 Select a UI element to edit in Inspector");
                ui.label("▶️ Press Play to see UI render in game");
            });

            ui.add_space(16.0);

            ui.label("Available UI Components:");
            ui.horizontal_wrapped(|ui| {
                ui.label("• Canvas");
                ui.label("• Label");
                ui.label("• Button");
                ui.label("• Panel");
                ui.label("• Image");
            });
            ui.horizontal_wrapped(|ui| {
                ui.label("• ProgressBar");
                ui.label("• Slider");
                ui.label("• TextField");
                ui.label("• Checkbox");
            });

            ui.add_space(16.0);
            if ui.button("Close").clicked() {
                should_close = true;
            }
        });

    if should_close {
        open = false;
    }
    state.is_open = open;
}

// ============================================================================
// SAVE/LOAD FUNCTIONS
// ============================================================================

/// Save UI scene to a file
/// Save UI scene to a file
pub fn save_ui_scene(
    state: &UIEditorState,
    filename: &str,
    project_root: &std::path::Path,
) -> Result<(), String> {
    let scene = UISceneFile {
        name: filename.to_string(),
        elements: state.elements.clone(),
    };

    let json =
        serde_json::to_string_pretty(&scene).map_err(|e| format!("Failed to serialize: {}", e))?;

    // Ensure directory exists
    let path = if filename.contains("/") || filename.contains("\\") {
        std::path::PathBuf::from(filename)
    } else {
        project_root.join("assets").join("scenes").join(filename)
    };

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create directory: {}", e))?;
    }

    std::fs::write(path, json).map_err(|e| format!("Failed to write file: {}", e))?;

    Ok(())
}

/// Load UI scene from a file
pub fn load_ui_scene(
    filename: &str,
    project_root: &std::path::Path,
) -> Result<Vec<UIBuilderElement>, String> {
    let path = if filename.contains("/") || filename.contains("\\") {
        std::path::PathBuf::from(filename)
    } else {
        project_root.join("assets").join("scenes").join(filename)
    };

    let content =
        std::fs::read_to_string(path).map_err(|e| format!("Failed to read file: {}", e))?;

    let scene: UISceneFile =
        serde_json::from_str(&content).map_err(|e| format!("Failed to parse: {}", e))?;

    Ok(scene.elements)
}

// ============================================================================
// PLUGIN
// ============================================================================

pub struct UIEditorPlugin;

impl Plugin for UIEditorPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<UIEditorState>()
            .add_systems(Update, ui_editor_window);
    }
}
