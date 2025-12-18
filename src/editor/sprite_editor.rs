use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};

#[derive(PartialEq, Eq, Clone, Copy, Debug, Default)]
pub enum SpriteTool {
    #[default]
    Pencil,
    Eraser,
    Bucket,
    Eyedropper,
}

/// Editor mode - Pixel art or Skeleton
#[derive(PartialEq, Eq, Clone, Copy, Debug, Default)]
pub enum SpriteEditorMode {
    #[default]
    Draw, // Pixel art drawing
    Skeleton, // Bone editing
    Animate,  // Timeline animation
}

/// A bone in the sprite skeleton
#[derive(Clone, Debug)]
pub struct SpriteBone {
    pub name: String,
    pub parent: Option<usize>, // Parent bone index
    pub x: f32,                // Position relative to sprite (pixels)
    pub y: f32,
    pub rotation: f32,  // Degrees
    pub length: f32,    // Bone length in pixels
    pub color: [u8; 3], // Visual color for editing
}

impl Default for SpriteBone {
    fn default() -> Self {
        Self {
            name: "bone".to_string(),
            parent: None,
            x: 16.0,
            y: 16.0,
            rotation: 0.0,
            length: 10.0,
            color: [255, 200, 0],
        }
    }
}

/// Bone keyframe for skeletal animation
#[derive(Clone, Debug)]
pub struct BoneKeyframe {
    pub frame_index: usize,
    pub x: f32,
    pub y: f32,
    pub rotation: f32,
}

#[derive(Resource)]
pub struct SpriteEditorState {
    pub is_open: bool,
    pub current_tool: SpriteTool,
    pub editor_mode: SpriteEditorMode,
    pub primary_color: Color,
    pub secondary_color: Color,
    pub canvas_width: u32,
    pub canvas_height: u32,
    pub target_width: u32,
    pub target_height: u32,
    pub pixel_data: Vec<u8>, // RGBA
    pub zoom_level: f32,
    pub texture_handle: Option<Handle<Image>>,
    // Animation data (like Aseprite)
    pub frames: Vec<AnimationFrame>,
    pub current_frame_index: usize,
    pub frame_duration_ms: u32,
    pub is_playing: bool,
    pub playback_timer: f32,
    pub loop_animation: bool,
    pub onion_skin_enabled: bool,
    pub onion_skin_frames: u8,
    // Skeleton data
    pub bones: Vec<SpriteBone>,
    pub selected_bone: Option<usize>,
    pub bone_keyframes: Vec<BoneKeyframe>,
    pub show_bones: bool,
    pub is_dragging_bone: bool,
    pub bone_drag_offset: (f32, f32),
}

/// A single animation frame
#[derive(Clone)]
pub struct AnimationFrame {
    pub pixel_data: Vec<u8>,
    pub duration_ms: u32,
}

impl Default for SpriteEditorState {
    fn default() -> Self {
        let width = 32;
        let height = 32;
        let initial_data = vec![0; (width * height * 4) as usize];
        Self {
            is_open: false,
            current_tool: SpriteTool::Pencil,
            editor_mode: SpriteEditorMode::Draw,
            primary_color: Color::WHITE,
            secondary_color: Color::BLACK,
            canvas_width: width,
            canvas_height: height,
            target_width: width,
            target_height: height,
            pixel_data: initial_data.clone(),
            zoom_level: 10.0,
            texture_handle: None,
            // Animation defaults
            frames: vec![AnimationFrame {
                pixel_data: initial_data,
                duration_ms: 100,
            }],
            current_frame_index: 0,
            frame_duration_ms: 100,
            is_playing: false,
            playback_timer: 0.0,
            loop_animation: true,
            onion_skin_enabled: false,
            onion_skin_frames: 1,
            // Skeleton defaults
            bones: Vec::new(),
            selected_bone: None,
            bone_keyframes: Vec::new(),
            show_bones: true,
            is_dragging_bone: false,
            bone_drag_offset: (0.0, 0.0),
        }
    }
}

pub fn sprite_editor_ui(
    contexts: &mut EguiContexts,
    state: &mut SpriteEditorState,
    _commands: &mut Commands,
    _images: &mut Assets<Image>,
) {
    if !state.is_open {
        return;
    }

    let Some(ctx) = contexts.try_ctx_mut() else {
        return;
    };

    egui::Window::new("Pixel Art Studio Final")
        .open(&mut state.is_open)
        .resizable(true)
        .default_width(800.0)
        .default_height(800.0)
        .min_width(250.0)
        .min_height(250.0)
        .vscroll(false) // Disable window scrolling to let internal scroll areas handle it
        .hscroll(false)
        .show(ctx, |ui| {
            // Simple top-down layout without height reservations
            // Status Bar at top
            // 1. Status Bar
            ui.horizontal(|ui| {
                ui.label(format!(
                    "Size: {}x{}",
                    state.canvas_width, state.canvas_height
                ));
                ui.label(format!("Zoom: {:.1}x", state.zoom_level));
                ui.separator();
                ui.label(format!(
                    "Frame: {}/{}",
                    state.current_frame_index + 1,
                    state.frames.len()
                ));
            });
            ui.separator();

            // 2. Animation Timeline Panel (like Aseprite)
            ui.horizontal(|ui| {
                ui.set_height(80.0);

                // Playback controls
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        // Play/Pause button
                        let play_text = if state.is_playing { "⏸" } else { "▶" };
                        if ui.button(play_text).on_hover_text("Play/Pause").clicked() {
                            state.is_playing = !state.is_playing;
                        }

                        // Stop button
                        if ui.button("⏹").on_hover_text("Stop").clicked() {
                            state.is_playing = false;
                            state.current_frame_index = 0;
                            state.playback_timer = 0.0;
                        }

                        // Previous frame
                        if ui.button("⏮").on_hover_text("Previous Frame").clicked() {
                            if state.current_frame_index > 0 {
                                state.current_frame_index -= 1;
                                // Load frame data
                                if let Some(frame) = state.frames.get(state.current_frame_index) {
                                    state.pixel_data = frame.pixel_data.clone();
                                }
                            }
                        }

                        // Next frame
                        if ui.button("⏭").on_hover_text("Next Frame").clicked() {
                            if state.current_frame_index < state.frames.len() - 1 {
                                state.current_frame_index += 1;
                                if let Some(frame) = state.frames.get(state.current_frame_index) {
                                    state.pixel_data = frame.pixel_data.clone();
                                }
                            }
                        }
                    });

                    ui.horizontal(|ui| {
                        ui.checkbox(&mut state.loop_animation, "🔁");
                        ui.label("ms:");
                        ui.add(
                            egui::DragValue::new(&mut state.frame_duration_ms)
                                .range(10..=2000)
                                .speed(10),
                        );
                    });
                });

                ui.separator();

                // Frame thumbnails
                let mut clicked_frame: Option<usize> = None;
                let mut add_frame = false;
                let mut duplicate_frame = false;
                let mut delete_frame = false;
                let num_frames = state.frames.len();

                egui::ScrollArea::horizontal()
                    .id_source("animation_frames")
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let frame_size = 50.0;

                            for i in 0..num_frames {
                                let is_selected = i == state.current_frame_index;

                                let (rect, response) = ui.allocate_exact_size(
                                    egui::vec2(frame_size, frame_size),
                                    egui::Sense::click(),
                                );

                                // Frame background
                                let bg_color = if is_selected {
                                    egui::Color32::from_rgb(80, 120, 200)
                                } else {
                                    egui::Color32::from_gray(50)
                                };
                                ui.painter().rect_filled(rect, 4.0, bg_color);

                                // Frame number
                                ui.painter().text(
                                    rect.center(),
                                    egui::Align2::CENTER_CENTER,
                                    format!("{}", i + 1),
                                    egui::FontId::default(),
                                    egui::Color32::WHITE,
                                );

                                // Selection border
                                if is_selected {
                                    ui.painter().rect_stroke(
                                        rect,
                                        4.0,
                                        egui::Stroke::new(2.0, egui::Color32::YELLOW),
                                    );
                                }

                                if response.clicked() {
                                    clicked_frame = Some(i);
                                }
                            }

                            // Add frame button
                            if ui.button("➕").on_hover_text("Add Frame").clicked() {
                                add_frame = true;
                            }

                            // Duplicate frame button
                            if ui.button("📋").on_hover_text("Duplicate Frame").clicked() {
                                duplicate_frame = true;
                            }

                            // Delete frame button
                            if num_frames > 1
                                && ui.button("🗑").on_hover_text("Delete Frame").clicked()
                            {
                                delete_frame = true;
                            }
                        });
                    });

                // Handle frame selection (after iteration)
                if let Some(new_idx) = clicked_frame {
                    if let Some(current_frame) = state.frames.get_mut(state.current_frame_index) {
                        current_frame.pixel_data = state.pixel_data.clone();
                    }
                    state.current_frame_index = new_idx;
                    if let Some(frame) = state.frames.get(new_idx) {
                        state.pixel_data = frame.pixel_data.clone();
                    }
                }

                // Handle add frame
                if add_frame {
                    if let Some(current_frame) = state.frames.get_mut(state.current_frame_index) {
                        current_frame.pixel_data = state.pixel_data.clone();
                    }
                    let new_frame = AnimationFrame {
                        pixel_data: vec![
                            0;
                            (state.canvas_width * state.canvas_height * 4) as usize
                        ],
                        duration_ms: state.frame_duration_ms,
                    };
                    state.frames.push(new_frame);
                    state.current_frame_index = state.frames.len() - 1;
                    state.pixel_data =
                        vec![0; (state.canvas_width * state.canvas_height * 4) as usize];
                }

                // Handle duplicate frame
                if duplicate_frame {
                    if let Some(current_frame) = state.frames.get_mut(state.current_frame_index) {
                        current_frame.pixel_data = state.pixel_data.clone();
                    }
                    let duplicate = AnimationFrame {
                        pixel_data: state.pixel_data.clone(),
                        duration_ms: state.frame_duration_ms,
                    };
                    state
                        .frames
                        .insert(state.current_frame_index + 1, duplicate);
                    state.current_frame_index += 1;
                }

                // Handle delete frame
                if delete_frame && state.frames.len() > 1 {
                    state.frames.remove(state.current_frame_index);
                    if state.current_frame_index >= state.frames.len() {
                        state.current_frame_index = state.frames.len() - 1;
                    }
                    if let Some(frame) = state.frames.get(state.current_frame_index) {
                        state.pixel_data = frame.pixel_data.clone();
                    }
                }
            });
            ui.separator();

            // 2. Main Content (fills remaining space from top down)
            ui.with_layout(egui::Layout::top_down(egui::Align::LEFT), |ui| {
                // Top Menu Bar
                ui.horizontal(|ui| {
                    ui.menu_button("File", |ui| {
                        if ui.button("📄 New").clicked() {
                            // Reset canvas to blank
                            state.pixel_data =
                                vec![0; (state.canvas_width * state.canvas_height * 4) as usize];
                            state.frames = vec![AnimationFrame {
                                pixel_data: state.pixel_data.clone(),
                                duration_ms: state.frame_duration_ms,
                            }];
                            state.current_frame_index = 0;
                            ui.close_menu();
                        }

                        if ui.button("📂 Import Image").clicked() {
                            if let Some(path) = rfd::FileDialog::new()
                                .add_filter("Images", &["png", "jpg", "jpeg", "bmp", "gif"])
                                .pick_file()
                            {
                                // Import image inline
                                use image::GenericImageView;
                                match image::open(&path) {
                                    Ok(img) => {
                                        let (width, height) = img.dimensions();
                                        let rgba_img = img.into_rgba8();
                                        let pixel_data: Vec<u8> = rgba_img.into_raw();
                                        
                                        state.canvas_width = width;
                                        state.canvas_height = height;
                                        state.target_width = width;
                                        state.target_height = height;
                                        state.pixel_data = pixel_data.clone();
                                        state.frames = vec![AnimationFrame {
                                            pixel_data,
                                            duration_ms: state.frame_duration_ms,
                                        }];
                                        state.current_frame_index = 0;
                                    }
                                    Err(e) => {
                                        bevy::log::error!("Failed to import image: {}", e);
                                    }
                                }
                            }
                            ui.close_menu();
                        }

                        ui.separator();

                        if ui.button("💾 Export PNG").clicked() {
                            if let Some(path) = rfd::FileDialog::new()
                                .add_filter("PNG Image", &["png"])
                                .set_file_name("sprite.png")
                                .save_file()
                            {
                                // Export PNG inline
                                use image::{RgbaImage, ImageBuffer};
                                let img_result: Option<RgbaImage> = ImageBuffer::from_raw(
                                    state.canvas_width,
                                    state.canvas_height,
                                    state.pixel_data.clone(),
                                );
                                if let Some(img) = img_result {
                                    if let Err(e) = img.save(&path) {
                                        bevy::log::error!("Failed to save PNG: {}", e);
                                    }
                                }
                            }
                            ui.close_menu();
                        }

                        if ui.button("🎞️ Export Spritesheet").clicked() {
                            if let Some(path) = rfd::FileDialog::new()
                                .add_filter("PNG Image", &["png"])
                                .set_file_name("spritesheet.png")
                                .save_file()
                            {
                                // Export spritesheet inline
                                use image::{RgbaImage, ImageBuffer};
                                let frame_count = state.frames.len() as u32;
                                if frame_count > 0 {
                                    let sheet_width = state.canvas_width * frame_count;
                                    let sheet_height = state.canvas_height;
                                    let mut sheet_data = vec![0u8; (sheet_width * sheet_height * 4) as usize];
                                    
                                    for (frame_idx, frame) in state.frames.iter().enumerate() {
                                        let x_offset = frame_idx as u32 * state.canvas_width;
                                        for y in 0..state.canvas_height {
                                            for x in 0..state.canvas_width {
                                                let src_idx = ((y * state.canvas_width + x) * 4) as usize;
                                                let dst_idx = ((y * sheet_width + x + x_offset) * 4) as usize;
                                                if src_idx + 3 < frame.pixel_data.len() && dst_idx + 3 < sheet_data.len() {
                                                    sheet_data[dst_idx] = frame.pixel_data[src_idx];
                                                    sheet_data[dst_idx + 1] = frame.pixel_data[src_idx + 1];
                                                    sheet_data[dst_idx + 2] = frame.pixel_data[src_idx + 2];
                                                    sheet_data[dst_idx + 3] = frame.pixel_data[src_idx + 3];
                                                }
                                            }
                                        }
                                    }
                                    
                                    let img_result: Option<RgbaImage> = ImageBuffer::from_raw(sheet_width, sheet_height, sheet_data);
                                    if let Some(img) = img_result {
                                        if let Err(e) = img.save(&path) {
                                            bevy::log::error!("Failed to save spritesheet: {}", e);
                                        }
                                        
                                        // Save metadata
                                        let meta_path = path.with_extension("sprite");
                                        let metadata = format!(
                                            r#"{{"frame_width":{},"frame_height":{},"frame_count":{},"frame_duration_ms":{},"loop":{}}}"#,
                                            state.canvas_width, state.canvas_height, frame_count, state.frame_duration_ms, state.loop_animation
                                        );
                                        let _ = std::fs::write(&meta_path, metadata);
                                    }
                                }
                            }
                            ui.close_menu();
                        }
                    });
                    ui.menu_button("Edit", |ui| {
                        if ui.button("Clear").clicked() {
                            state.pixel_data.fill(0);
                            ui.close_menu();
                        }
                    });

                    ui.separator();

                    // Mode tabs (like Aseprite modes)
                    ui.label("Mode:");
                    if ui
                        .selectable_label(state.editor_mode == SpriteEditorMode::Draw, "🎨 Draw")
                        .clicked()
                    {
                        state.editor_mode = SpriteEditorMode::Draw;
                    }
                    if ui
                        .selectable_label(
                            state.editor_mode == SpriteEditorMode::Skeleton,
                            "🦴 Skeleton",
                        )
                        .clicked()
                    {
                        state.editor_mode = SpriteEditorMode::Skeleton;
                    }
                    if ui
                        .selectable_label(
                            state.editor_mode == SpriteEditorMode::Animate,
                            "🎬 Animate",
                        )
                        .clicked()
                    {
                        state.editor_mode = SpriteEditorMode::Animate;
                    }

                    ui.separator();
                    ui.label("Canvas Size:");

                    ui.horizontal(|ui| {
                        ui.label("Width: ");
                        ui.add(
                            egui::DragValue::new(&mut state.target_width)
                                .range(1..=512)
                                .speed(1),
                        );
                        ui.label("px");
                    });

                    ui.horizontal(|ui| {
                        ui.label("Height:");
                        ui.add(
                            egui::DragValue::new(&mut state.target_height)
                                .range(1..=512)
                                .speed(1),
                        );
                        ui.label("px");
                    });

                    if ui.button("Apply Resize").clicked() {
                        if state.target_width != state.canvas_width
                            || state.target_height != state.canvas_height
                        {
                            // Create new pixel data, preserving existing pixels where possible
                            let mut new_data =
                                vec![0u8; (state.target_width * state.target_height * 4) as usize];

                            // Copy existing pixels
                            for y in 0..state.canvas_height.min(state.target_height) {
                                for x in 0..state.canvas_width.min(state.target_width) {
                                    let old_idx = ((y * state.canvas_width + x) * 4) as usize;
                                    let new_idx = ((y * state.target_width + x) * 4) as usize;
                                    new_data[new_idx] = state.pixel_data[old_idx];
                                    new_data[new_idx + 1] = state.pixel_data[old_idx + 1];
                                    new_data[new_idx + 2] = state.pixel_data[old_idx + 2];
                                    new_data[new_idx + 3] = state.pixel_data[old_idx + 3];
                                }
                            }

                            state.canvas_width = state.target_width;
                            state.canvas_height = state.target_height;
                            state.pixel_data = new_data;
                        }
                    }

                    ui.separator();
                    ui.label("Zoom:");
                    ui.add(
                        egui::DragValue::new(&mut state.zoom_level)
                            .range(1.0..=50.0)
                            .speed(0.5),
                    );
                });
                ui.separator();

                // Main Columns (Tools | Canvas | Palette)
                // We use available_height() which now correctly reflects the space *above* the status bar
                let available_height = ui.available_height();

                ui.horizontal(|ui| {
                    // LEFT PANEL: Tools
                    ui.vertical(|ui| {
                        ui.set_width(80.0);
                        ui.set_height(available_height);
                        egui::ScrollArea::vertical()
                            .id_source("left_panel_tools_scroll")
                            .show(ui, |ui| {
                                match state.editor_mode {
                                    SpriteEditorMode::Draw => {
                                        ui.label("🎨 Tools");
                                        ui.separator();

                                        let tools = [
                                            (SpriteTool::Pencil, "✏️ Pencil"),
                                            (SpriteTool::Eraser, "🧽 Eraser"),
                                            (SpriteTool::Bucket, "🪣 Bucket"),
                                            (SpriteTool::Eyedropper, "🖊️ Pick"),
                                        ];

                                        for (tool, label) in tools {
                                            let is_selected = state.current_tool == tool;
                                            if ui.selectable_label(is_selected, label).clicked() {
                                                state.current_tool = tool;
                                            }
                                        }
                                    }
                                    SpriteEditorMode::Skeleton => {
                                        ui.label("🦴 Bones");
                                        ui.separator();

                                        // Add bone button
                                        if ui.button("➕ Add Bone").clicked() {
                                            let bone_count = state.bones.len();
                                            state.bones.push(SpriteBone {
                                                name: format!("bone_{}", bone_count),
                                                parent: if state.selected_bone.is_some() {
                                                    state.selected_bone
                                                } else {
                                                    None
                                                },
                                                x: (state.canvas_width as f32) / 2.0,
                                                y: (state.canvas_height as f32) / 2.0,
                                                rotation: 0.0,
                                                length: 15.0,
                                                color: [255, 200, 0],
                                            });
                                            state.selected_bone = Some(state.bones.len() - 1);
                                        }

                                        // Delete bone button
                                        if state.selected_bone.is_some() {
                                            if ui.button("🗑 Delete").clicked() {
                                                if let Some(idx) = state.selected_bone {
                                                    state.bones.remove(idx);
                                                    state.selected_bone = None;
                                                }
                                            }
                                        }

                                        ui.separator();
                                        ui.checkbox(&mut state.show_bones, "👁 Show");

                                        ui.separator();
                                        ui.label("Bone List:");

                                        // Bone list
                                        let bone_count = state.bones.len();
                                        for i in 0..bone_count {
                                            let is_selected = state.selected_bone == Some(i);
                                            let name = state.bones[i].name.clone();
                                            if ui
                                                .selectable_label(
                                                    is_selected,
                                                    format!("🦴 {}", name),
                                                )
                                                .clicked()
                                            {
                                                state.selected_bone = Some(i);
                                            }
                                        }

                                        // Selected bone properties
                                        if let Some(idx) = state.selected_bone {
                                            if idx < state.bones.len() {
                                                ui.separator();
                                                ui.label("Properties:");

                                                let bone = &mut state.bones[idx];
                                                ui.horizontal(|ui| {
                                                    ui.label("X:");
                                                    ui.add(
                                                        egui::DragValue::new(&mut bone.x)
                                                            .speed(0.5),
                                                    );
                                                });
                                                ui.horizontal(|ui| {
                                                    ui.label("Y:");
                                                    ui.add(
                                                        egui::DragValue::new(&mut bone.y)
                                                            .speed(0.5),
                                                    );
                                                });
                                                ui.horizontal(|ui| {
                                                    ui.label("Rot:");
                                                    ui.add(
                                                        egui::DragValue::new(&mut bone.rotation)
                                                            .speed(1.0),
                                                    );
                                                });
                                                ui.horizontal(|ui| {
                                                    ui.label("Len:");
                                                    ui.add(
                                                        egui::DragValue::new(&mut bone.length)
                                                            .speed(0.5)
                                                            .range(1.0..=100.0),
                                                    );
                                                });
                                            }
                                        }
                                    }
                                    SpriteEditorMode::Animate => {
                                        ui.label("🎬 Animate");
                                        ui.separator();
                                        ui.label("Frame animation");
                                        ui.label("+ Bone keyframes");
                                        ui.separator();

                                        if ui
                                            .button("🔑 Add Key")
                                            .on_hover_text("Add bone keyframe")
                                            .clicked()
                                        {
                                            if let Some(bone_idx) = state.selected_bone {
                                                if bone_idx < state.bones.len() {
                                                    let bone = &state.bones[bone_idx];
                                                    state.bone_keyframes.push(BoneKeyframe {
                                                        frame_index: state.current_frame_index,
                                                        x: bone.x,
                                                        y: bone.y,
                                                        rotation: bone.rotation,
                                                    });
                                                }
                                            }
                                        }

                                        ui.checkbox(&mut state.show_bones, "👁 Bones");
                                    }
                                }
                            });
                    });

                    ui.separator();

                    // Calculate available width for Center Panel
                    let right_panel_width = 200.0;
                    let center_width = ui.available_width() - right_panel_width - 20.0;

                    // CENTER PANEL: Canvas
                    ui.vertical(|ui| {
                        ui.set_width(center_width);
                        ui.set_height(available_height);
                        egui::ScrollArea::both()
                            .id_source("center_canvas_scroll")
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                ui.vertical_centered(|ui| {
                                    ui.label("Canvas");

                                    // Canvas Frame
                                    let canvas_size = egui::vec2(
                                        state.canvas_width as f32 * state.zoom_level,
                                        state.canvas_height as f32 * state.zoom_level,
                                    );

                                    let (response, painter) =
                                        ui.allocate_painter(canvas_size, egui::Sense::drag());

                                    // Draw Background (Checkerboard)
                                    let rect = response.rect;
                                    painter.rect_filled(rect, 0.0, egui::Color32::from_gray(50));

                                    // Draw Pixels
                                    for y in 0..state.canvas_height {
                                        for x in 0..state.canvas_width {
                                            let idx = ((y * state.canvas_width + x) * 4) as usize;
                                            let r = state.pixel_data[idx];
                                            let g = state.pixel_data[idx + 1];
                                            let b = state.pixel_data[idx + 2];
                                            let a = state.pixel_data[idx + 3];

                                            if a > 0 {
                                                let color = egui::Color32::from_rgba_premultiplied(
                                                    r, g, b, a,
                                                );
                                                let min = rect.min
                                                    + egui::vec2(
                                                        x as f32 * state.zoom_level,
                                                        y as f32 * state.zoom_level,
                                                    );
                                                let max = min
                                                    + egui::vec2(
                                                        state.zoom_level,
                                                        state.zoom_level,
                                                    );
                                                painter.rect_filled(
                                                    egui::Rect::from_min_max(min, max),
                                                    0.0,
                                                    color,
                                                );
                                            }
                                        }
                                    }

                                    // Draw Grid Lines
                                    let stroke = egui::Stroke::new(
                                        1.0,
                                        egui::Color32::from_gray(70).linear_multiply(0.3),
                                    );
                                    for x in 0..=state.canvas_width {
                                        let x_pos = rect.min.x + x as f32 * state.zoom_level;
                                        painter.line_segment(
                                            [
                                                egui::pos2(x_pos, rect.min.y),
                                                egui::pos2(x_pos, rect.max.y),
                                            ],
                                            stroke,
                                        );
                                    }
                                    for y in 0..=state.canvas_height {
                                        let y_pos = rect.min.y + y as f32 * state.zoom_level;
                                        painter.line_segment(
                                            [
                                                egui::pos2(rect.min.x, y_pos),
                                                egui::pos2(rect.max.x, y_pos),
                                            ],
                                            stroke,
                                        );
                                    }

                                    // Draw Bones (if show_bones enabled)
                                    if state.show_bones && !state.bones.is_empty() {
                                        let bone_count = state.bones.len();
                                        for i in 0..bone_count {
                                            let bone = &state.bones[i];
                                            let is_selected = state.selected_bone == Some(i);

                                            // Calculate bone start position in screen coordinates
                                            let start_x = rect.min.x + bone.x * state.zoom_level;
                                            let start_y = rect.min.y + bone.y * state.zoom_level;

                                            // Calculate bone end position
                                            let angle_rad = bone.rotation.to_radians();
                                            let end_x = start_x
                                                + bone.length * state.zoom_level * angle_rad.cos();
                                            let end_y = start_y
                                                + bone.length * state.zoom_level * angle_rad.sin();

                                            // Bone color
                                            let bone_color = if is_selected {
                                                egui::Color32::YELLOW
                                            } else {
                                                egui::Color32::from_rgb(
                                                    bone.color[0],
                                                    bone.color[1],
                                                    bone.color[2],
                                                )
                                            };

                                            // Draw bone line
                                            painter.line_segment(
                                                [
                                                    egui::pos2(start_x, start_y),
                                                    egui::pos2(end_x, end_y),
                                                ],
                                                egui::Stroke::new(3.0, bone_color),
                                            );

                                            // Draw joint circle at start
                                            painter.circle_filled(
                                                egui::pos2(start_x, start_y),
                                                6.0,
                                                bone_color,
                                            );

                                            // Draw smaller circle at end
                                            painter.circle_filled(
                                                egui::pos2(end_x, end_y),
                                                4.0,
                                                bone_color,
                                            );

                                            // Draw bone name if selected
                                            if is_selected {
                                                painter.text(
                                                    egui::pos2(start_x + 10.0, start_y - 10.0),
                                                    egui::Align2::LEFT_BOTTOM,
                                                    &bone.name,
                                                    egui::FontId::default(),
                                                    egui::Color32::WHITE,
                                                );
                                            }
                                        }
                                    }

                                    if response.dragged() || response.clicked() {
                                        if let Some(pointer_pos) = response.interact_pointer_pos() {
                                            let local_pos = pointer_pos - rect.min;
                                            let grid_x =
                                                (local_pos.x / state.zoom_level).floor() as i32;
                                            let grid_y =
                                                (local_pos.y / state.zoom_level).floor() as i32;

                                            if grid_x >= 0
                                                && grid_x < state.canvas_width as i32
                                                && grid_y >= 0
                                                && grid_y < state.canvas_height as i32
                                            {
                                                let idx = ((grid_y as u32 * state.canvas_width
                                                    + grid_x as u32)
                                                    * 4)
                                                    as usize;

                                                match state.current_tool {
                                                    SpriteTool::Pencil => {
                                                        let [r, g, b, a] =
                                                            LinearRgba::from(state.primary_color)
                                                                .to_f32_array();
                                                        state.pixel_data[idx] = (r * 255.0) as u8;
                                                        state.pixel_data[idx + 1] =
                                                            (g * 255.0) as u8;
                                                        state.pixel_data[idx + 2] =
                                                            (b * 255.0) as u8;
                                                        state.pixel_data[idx + 3] =
                                                            (a * 255.0) as u8;
                                                    }
                                                    SpriteTool::Eraser => {
                                                        state.pixel_data[idx] = 0;
                                                        state.pixel_data[idx + 1] = 0;
                                                        state.pixel_data[idx + 2] = 0;
                                                        state.pixel_data[idx + 3] = 0;
                                                    }
                                                    SpriteTool::Bucket => {
                                                        let [r, g, b, a] =
                                                            LinearRgba::from(state.primary_color)
                                                                .to_f32_array();
                                                        state.pixel_data[idx] = (r * 255.0) as u8;
                                                        state.pixel_data[idx + 1] =
                                                            (g * 255.0) as u8;
                                                        state.pixel_data[idx + 2] =
                                                            (b * 255.0) as u8;
                                                        state.pixel_data[idx + 3] =
                                                            (a * 255.0) as u8;
                                                    }
                                                    SpriteTool::Eyedropper => {
                                                        let r = state.pixel_data[idx];
                                                        let g = state.pixel_data[idx + 1];
                                                        let b = state.pixel_data[idx + 2];
                                                        let a = state.pixel_data[idx + 3];
                                                        state.primary_color =
                                                            Color::srgba_u8(r, g, b, a);
                                                    }
                                                }
                                            }
                                        }
                                    }
                                });
                            });
                    });

                    ui.separator();

                    // RIGHT PANEL: Palette & Layers
                    ui.vertical(|ui| {
                        ui.set_width(right_panel_width);
                        ui.set_height(available_height);
                        egui::ScrollArea::vertical()
                            .id_source("right_panel_palette_scroll")
                            .show(ui, |ui| {
                                ui.label("Palette");
                                ui.separator();

                                let colors = [
                                    Color::WHITE,
                                    Color::BLACK,
                                    Color::srgb(0.5, 0.5, 0.5),
                                    Color::srgb(1.0, 0.0, 0.0),
                                    Color::srgb(0.0, 1.0, 0.0),
                                    Color::srgb(0.0, 0.0, 1.0),
                                    Color::srgb(1.0, 1.0, 0.0),
                                    Color::srgb(0.0, 1.0, 1.0),
                                    Color::srgb(1.0, 0.0, 1.0),
                                ];

                                ui.horizontal_wrapped(|ui| {
                                    for color in colors {
                                        let [r, g, b, _] = LinearRgba::from(color).to_f32_array();
                                        let egui_color = egui::Color32::from_rgb(
                                            (r * 255.0) as u8,
                                            (g * 255.0) as u8,
                                            (b * 255.0) as u8,
                                        );

                                        let size = egui::vec2(20.0, 20.0);
                                        let (rect, response) =
                                            ui.allocate_exact_size(size, egui::Sense::click());

                                        ui.painter().rect_filled(rect, 2.0, egui_color);

                                        if response.clicked() {
                                            state.primary_color = color;
                                        }
                                    }
                                });

                                ui.separator();
                                ui.label("Selected Color");
                                let [r, g, b, _] =
                                    LinearRgba::from(state.primary_color).to_f32_array();
                                let egui_color = egui::Color32::from_rgb(
                                    (r * 255.0) as u8,
                                    (g * 255.0) as u8,
                                    (b * 255.0) as u8,
                                );

                                // Use a fixed size instead of trying to fill available space in a ScrollArea
                                let size = egui::vec2(ui.available_width(), 100.0);
                                let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());

                                ui.painter().rect_filled(rect, 0.0, egui_color);
                            });
                    });
                });
            });
        });
}

/// System that updates sprite editor animation playback
pub fn sprite_editor_animation_system(time: Res<Time>, mut state: ResMut<SpriteEditorState>) {
    if !state.is_open || !state.is_playing {
        return;
    }

    let dt = time.delta_seconds();
    state.playback_timer += dt * 1000.0; // Convert to milliseconds

    let frame_duration = state.frame_duration_ms as f32;

    if state.playback_timer >= frame_duration {
        state.playback_timer -= frame_duration;

        // Advance to next frame
        let next_frame = state.current_frame_index + 1;

        if next_frame >= state.frames.len() {
            if state.loop_animation {
                state.current_frame_index = 0;
            } else {
                state.is_playing = false;
                return;
            }
        } else {
            state.current_frame_index = next_frame;
        }

        // Load frame pixel data
        if let Some(frame) = state.frames.get(state.current_frame_index) {
            state.pixel_data = frame.pixel_data.clone();
        }
    }
}

/// Import an image file into the sprite editor
pub fn import_image_to_sprite_editor(
    state: &mut SpriteEditorState,
    path: &std::path::Path,
) -> Result<(), String> {
    use image::GenericImageView;

    let img = image::open(path).map_err(|e| format!("Failed to open image: {}", e))?;
    let (width, height) = img.dimensions();

    // Convert to RGBA
    let rgba_img = img.into_rgba8();
    let pixel_data: Vec<u8> = rgba_img.into_raw();

    // Update sprite editor state
    state.canvas_width = width;
    state.canvas_height = height;
    state.target_width = width;
    state.target_height = height;
    state.pixel_data = pixel_data.clone();

    // Create a new frame with this image
    state.frames = vec![AnimationFrame {
        pixel_data,
        duration_ms: state.frame_duration_ms,
    }];
    state.current_frame_index = 0;

    Ok(())
}

/// Export the current sprite to a PNG file
pub fn export_sprite_to_png(
    state: &SpriteEditorState,
    path: &std::path::Path,
) -> Result<(), String> {
    use image::{ImageBuffer, RgbaImage};

    let img: RgbaImage = ImageBuffer::from_raw(
        state.canvas_width,
        state.canvas_height,
        state.pixel_data.clone(),
    )
    .ok_or("Failed to create image buffer")?;

    img.save(path)
        .map_err(|e| format!("Failed to save PNG: {}", e))?;

    Ok(())
}

/// Export sprite as a spritesheet (all frames in one image)
pub fn export_spritesheet(state: &SpriteEditorState, path: &std::path::Path) -> Result<(), String> {
    use image::{ImageBuffer, RgbaImage};

    let frame_count = state.frames.len() as u32;
    if frame_count == 0 {
        return Err("No frames to export".to_string());
    }

    // Create horizontal spritesheet
    let sheet_width = state.canvas_width * frame_count;
    let sheet_height = state.canvas_height;

    let mut sheet_data = vec![0u8; (sheet_width * sheet_height * 4) as usize];

    for (frame_idx, frame) in state.frames.iter().enumerate() {
        let x_offset = frame_idx as u32 * state.canvas_width;

        for y in 0..state.canvas_height {
            for x in 0..state.canvas_width {
                let src_idx = ((y * state.canvas_width + x) * 4) as usize;
                let dst_idx = ((y * sheet_width + x + x_offset) * 4) as usize;

                if src_idx + 3 < frame.pixel_data.len() && dst_idx + 3 < sheet_data.len() {
                    sheet_data[dst_idx] = frame.pixel_data[src_idx];
                    sheet_data[dst_idx + 1] = frame.pixel_data[src_idx + 1];
                    sheet_data[dst_idx + 2] = frame.pixel_data[src_idx + 2];
                    sheet_data[dst_idx + 3] = frame.pixel_data[src_idx + 3];
                }
            }
        }
    }

    let img: RgbaImage = ImageBuffer::from_raw(sheet_width, sheet_height, sheet_data)
        .ok_or("Failed to create spritesheet buffer")?;

    img.save(path)
        .map_err(|e| format!("Failed to save spritesheet: {}", e))?;

    // Also save a .sprite metadata file
    let meta_path = path.with_extension("sprite");
    let metadata = format!(
        r#"{{
    "frame_width": {},
    "frame_height": {},
    "frame_count": {},
    "frame_duration_ms": {},
    "loop": {}
}}"#,
        state.canvas_width,
        state.canvas_height,
        frame_count,
        state.frame_duration_ms,
        state.loop_animation
    );

    std::fs::write(&meta_path, metadata)
        .map_err(|e| format!("Failed to save sprite metadata: {}", e))?;

    Ok(())
}
