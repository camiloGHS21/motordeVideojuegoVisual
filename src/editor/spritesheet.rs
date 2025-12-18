// Spritesheet System - Import, slice, and animate sprites
// Similar to Unity Sprite Editor / Godot SpriteFrames

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ============================================================================
// SPRITESHEET DATA STRUCTURES
// ============================================================================

/// A region within a spritesheet texture
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct SpriteRegion {
    /// Name of this sprite region
    pub name: String,
    /// Position in pixels (top-left corner)
    pub x: u32,
    pub y: u32,
    /// Size in pixels
    pub width: u32,
    pub height: u32,
    /// Pivot point (0-1 normalized, 0.5 = center)
    pub pivot: Vec2,
    /// Optional border for 9-slice (left, right, top, bottom)
    pub border: Option<[f32; 4]>,
}

impl Default for SpriteRegion {
    fn default() -> Self {
        Self {
            name: "Sprite".to_string(),
            x: 0,
            y: 0,
            width: 32,
            height: 32,
            pivot: Vec2::new(0.5, 0.5),
            border: None,
        }
    }
}

/// A spritesheet containing multiple sprite regions
#[derive(Clone, Serialize, Deserialize, Debug, Asset, TypePath)]
pub struct Spritesheet {
    /// Path to the source texture
    pub texture_path: String,
    /// All defined regions
    pub regions: Vec<SpriteRegion>,
    /// Grid settings for automatic slicing
    pub grid_width: u32,
    pub grid_height: u32,
    /// Texture dimensions (cached)
    pub texture_width: u32,
    pub texture_height: u32,
}

impl Default for Spritesheet {
    fn default() -> Self {
        Self {
            texture_path: String::new(),
            regions: Vec::new(),
            grid_width: 32,
            grid_height: 32,
            texture_width: 0,
            texture_height: 0,
        }
    }
}

impl Spritesheet {
    /// Automatically slice the spritesheet into a grid
    pub fn slice_grid(&mut self) {
        self.regions.clear();

        if self.grid_width == 0 || self.grid_height == 0 {
            return;
        }

        let cols = self.texture_width / self.grid_width;
        let rows = self.texture_height / self.grid_height;

        for row in 0..rows {
            for col in 0..cols {
                let index = row * cols + col;
                self.regions.push(SpriteRegion {
                    name: format!("Sprite_{}", index),
                    x: col * self.grid_width,
                    y: row * self.grid_height,
                    width: self.grid_width,
                    height: self.grid_height,
                    pivot: Vec2::new(0.5, 0.5),
                    border: None,
                });
            }
        }
    }

    /// Get a region by name
    pub fn get_region(&self, name: &str) -> Option<&SpriteRegion> {
        self.regions.iter().find(|r| r.name == name)
    }

    /// Get a region by index
    pub fn get_region_by_index(&self, index: usize) -> Option<&SpriteRegion> {
        self.regions.get(index)
    }
}

// ============================================================================
// SPRITE ANIMATION
// ============================================================================

/// A frame-by-frame sprite animation
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct SpriteAnimation {
    /// Name of this animation
    pub name: String,
    /// Indices of regions in the spritesheet
    pub frame_indices: Vec<usize>,
    /// Duration of each frame in seconds
    pub frame_duration: f32,
    /// Whether to loop
    pub looping: bool,
}

impl Default for SpriteAnimation {
    fn default() -> Self {
        Self {
            name: "Animation".to_string(),
            frame_indices: Vec::new(),
            frame_duration: 0.1,
            looping: true,
        }
    }
}

/// Component that plays sprite animations
#[derive(Component)]
pub struct SpriteAnimator {
    /// Handle to the spritesheet asset
    pub spritesheet: Handle<Spritesheet>,
    /// Handle to the texture
    pub texture: Handle<Image>,
    /// All animations for this sprite
    pub animations: HashMap<String, SpriteAnimation>,
    /// Currently playing animation name
    pub current_animation: Option<String>,
    /// Current frame index within the animation
    pub current_frame: usize,
    /// Time accumulated for current frame
    pub frame_timer: f32,
    /// Is the animation playing?
    pub is_playing: bool,
    /// Playback speed multiplier
    pub speed: f32,
}

impl Default for SpriteAnimator {
    fn default() -> Self {
        Self {
            spritesheet: Handle::default(),
            texture: Handle::default(),
            animations: HashMap::new(),
            current_animation: None,
            current_frame: 0,
            frame_timer: 0.0,
            is_playing: false,
            speed: 1.0,
        }
    }
}

impl SpriteAnimator {
    pub fn new(spritesheet: Handle<Spritesheet>, texture: Handle<Image>) -> Self {
        Self {
            spritesheet,
            texture,
            ..default()
        }
    }

    pub fn add_animation(&mut self, animation: SpriteAnimation) {
        self.animations.insert(animation.name.clone(), animation);
    }

    pub fn play(&mut self, animation_name: &str) {
        if self.current_animation.as_deref() != Some(animation_name) {
            self.current_animation = Some(animation_name.to_string());
            self.current_frame = 0;
            self.frame_timer = 0.0;
        }
        self.is_playing = true;
    }

    pub fn stop(&mut self) {
        self.is_playing = false;
        self.current_frame = 0;
        self.frame_timer = 0.0;
    }

    pub fn pause(&mut self) {
        self.is_playing = false;
    }

    pub fn resume(&mut self) {
        self.is_playing = true;
    }
}

// ============================================================================
// SPRITE ANIMATION SYSTEM
// ============================================================================

/// System that updates sprite animations
pub fn sprite_animation_system(
    time: Res<Time>,
    spritesheets: Res<Assets<Spritesheet>>,
    mut query: Query<(&mut SpriteAnimator, &mut Sprite)>,
    images: Res<Assets<Image>>,
) {
    for (mut animator, mut sprite) in query.iter_mut() {
        if !animator.is_playing {
            continue;
        }

        let Some(anim_name) = &animator.current_animation else {
            continue;
        };

        let Some(animation) = animator.animations.get(anim_name).cloned() else {
            continue;
        };

        if animation.frame_indices.is_empty() {
            continue;
        }

        // Update timer
        animator.frame_timer += time.delta_seconds() * animator.speed;

        // Advance frame if needed
        if animator.frame_timer >= animation.frame_duration {
            animator.frame_timer -= animation.frame_duration;
            animator.current_frame += 1;

            // Handle end of animation
            if animator.current_frame >= animation.frame_indices.len() {
                if animation.looping {
                    animator.current_frame = 0;
                } else {
                    animator.current_frame = animation.frame_indices.len() - 1;
                    animator.is_playing = false;
                }
            }
        }

        // Update sprite rect based on current frame
        let frame_index = animation.frame_indices[animator.current_frame];

        if let Some(spritesheet) = spritesheets.get(&animator.spritesheet) {
            if let Some(region) = spritesheet.get_region_by_index(frame_index) {
                // Get texture size for UV calculation
                if let Some(image) = images.get(&animator.texture) {
                    let tex_width = image.width() as f32;
                    let tex_height = image.height() as f32;

                    // Set the sprite rect
                    sprite.rect = Some(Rect::new(
                        region.x as f32,
                        region.y as f32,
                        (region.x + region.width) as f32,
                        (region.y + region.height) as f32,
                    ));

                    // Update anchor based on pivot
                    sprite.anchor = bevy::sprite::Anchor::Custom(Vec2::new(
                        region.pivot.x - 0.5,
                        0.5 - region.pivot.y,
                    ));
                }
            }
        }
    }
}

// ============================================================================
// SPRITESHEET EDITOR STATE
// ============================================================================

#[derive(Resource, Default)]
pub struct SpritesheetEditorState {
    pub is_open: bool,
    /// Currently edited spritesheet
    pub current_spritesheet: Option<Spritesheet>,
    /// Loaded texture handle
    pub texture_handle: Option<Handle<Image>>,
    /// Selected region index
    pub selected_region: Option<usize>,
    /// Current animation being edited
    pub current_animation: Option<SpriteAnimation>,
    /// Animation preview state
    pub preview_playing: bool,
    pub preview_frame: usize,
    pub preview_timer: f32,
    /// Zoom level for preview
    pub zoom: f32,
    /// Grid slice settings
    pub slice_width: u32,
    pub slice_height: u32,
    /// Mode: Slice or Animate
    pub mode: SpritesheetEditorMode,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum SpritesheetEditorMode {
    #[default]
    Slice,
    Animate,
}

// ============================================================================
// SPRITESHEET EDITOR UI
// ============================================================================

pub fn spritesheet_editor_ui(
    contexts: &mut EguiContexts,
    state: &mut SpritesheetEditorState,
    asset_server: &AssetServer,
    images: &Assets<Image>,
) {
    if !state.is_open {
        return;
    }

    let Some(ctx) = contexts.try_ctx_mut() else {
        return;
    };

    let mut is_open = state.is_open;

    egui::Window::new("🖼️ Spritesheet Editor")
        .open(&mut is_open)
        .default_size(egui::vec2(900.0, 600.0))
        .resizable(true)
        .show(ctx, |ui| {
            // Top toolbar
            ui.horizontal(|ui| {
                if ui.button("📂 Load Image").clicked() {
                    // TODO: Open file dialog
                    info!("Load spritesheet image");
                }

                ui.separator();

                // Mode selector
                ui.selectable_value(&mut state.mode, SpritesheetEditorMode::Slice, "✂️ Slice");
                ui.selectable_value(
                    &mut state.mode,
                    SpritesheetEditorMode::Animate,
                    "🎬 Animate",
                );

                ui.separator();

                if state.current_spritesheet.is_some() {
                    if ui.button("💾 Save").clicked() {
                        info!("Save spritesheet");
                    }
                }
            });

            ui.separator();

            // Main content area
            ui.horizontal(|ui| {
                // Left panel: Texture preview
                ui.vertical(|ui| {
                    ui.set_width(500.0);

                    if let Some(spritesheet) = &state.current_spritesheet {
                        ui.label(format!(
                            "Texture: {}x{}",
                            spritesheet.texture_width, spritesheet.texture_height
                        ));

                        // Zoom control
                        ui.horizontal(|ui| {
                            ui.label("Zoom:");
                            ui.add(egui::Slider::new(&mut state.zoom, 0.5..=4.0));
                        });

                        // Texture preview with grid overlay
                        egui::ScrollArea::both()
                            .id_source("spritesheet_preview")
                            .show(ui, |ui| {
                                let size = egui::vec2(
                                    spritesheet.texture_width as f32 * state.zoom,
                                    spritesheet.texture_height as f32 * state.zoom,
                                );

                                let (response, painter) =
                                    ui.allocate_painter(size, egui::Sense::click());
                                let rect = response.rect;

                                // Draw background
                                painter.rect_filled(rect, 0.0, egui::Color32::from_gray(40));

                                // TODO: Draw actual texture using contexts.add_image()

                                // Draw grid lines
                                if state.mode == SpritesheetEditorMode::Slice {
                                    let grid_w = state.slice_width.max(1) as f32 * state.zoom;
                                    let grid_h = state.slice_height.max(1) as f32 * state.zoom;

                                    let stroke = egui::Stroke::new(
                                        1.0,
                                        egui::Color32::from_rgb(100, 200, 255),
                                    );

                                    // Vertical lines
                                    let mut x = rect.min.x;
                                    while x <= rect.max.x {
                                        painter.line_segment(
                                            [egui::pos2(x, rect.min.y), egui::pos2(x, rect.max.y)],
                                            stroke,
                                        );
                                        x += grid_w;
                                    }

                                    // Horizontal lines
                                    let mut y = rect.min.y;
                                    while y <= rect.max.y {
                                        painter.line_segment(
                                            [egui::pos2(rect.min.x, y), egui::pos2(rect.max.x, y)],
                                            stroke,
                                        );
                                        y += grid_h;
                                    }
                                }

                                // Draw existing regions
                                for (i, region) in spritesheet.regions.iter().enumerate() {
                                    let region_rect = egui::Rect::from_min_size(
                                        egui::pos2(
                                            rect.min.x + region.x as f32 * state.zoom,
                                            rect.min.y + region.y as f32 * state.zoom,
                                        ),
                                        egui::vec2(
                                            region.width as f32 * state.zoom,
                                            region.height as f32 * state.zoom,
                                        ),
                                    );

                                    let is_selected = state.selected_region == Some(i);
                                    let color = if is_selected {
                                        egui::Color32::from_rgb(255, 200, 0)
                                    } else {
                                        egui::Color32::from_rgb(0, 255, 0)
                                    };

                                    painter.rect_stroke(
                                        region_rect,
                                        0.0,
                                        egui::Stroke::new(
                                            if is_selected { 2.0 } else { 1.0 },
                                            color,
                                        ),
                                    );
                                }

                                // Handle clicks to select regions
                                if response.clicked() {
                                    if let Some(pos) = response.interact_pointer_pos() {
                                        let local_pos = pos - rect.min;
                                        let pixel_x = (local_pos.x / state.zoom) as u32;
                                        let pixel_y = (local_pos.y / state.zoom) as u32;

                                        // Find clicked region
                                        for (i, region) in spritesheet.regions.iter().enumerate() {
                                            if pixel_x >= region.x
                                                && pixel_x < region.x + region.width
                                                && pixel_y >= region.y
                                                && pixel_y < region.y + region.height
                                            {
                                                state.selected_region = Some(i);
                                                break;
                                            }
                                        }
                                    }
                                }
                            });
                    } else {
                        ui.centered_and_justified(|ui| {
                            ui.label("No spritesheet loaded.\nClick 'Load Image' to begin.");
                        });
                    }
                });

                ui.separator();

                // Right panel: Controls
                ui.vertical(|ui| {
                    ui.set_width(350.0);

                    match state.mode {
                        SpritesheetEditorMode::Slice => {
                            ui.heading("✂️ Slice Settings");
                            ui.separator();

                            ui.horizontal(|ui| {
                                ui.label("Cell Width:");
                                ui.add(egui::DragValue::new(&mut state.slice_width).range(1..=512));
                            });

                            ui.horizontal(|ui| {
                                ui.label("Cell Height:");
                                ui.add(
                                    egui::DragValue::new(&mut state.slice_height).range(1..=512),
                                );
                            });

                            if ui.button("🔪 Slice Grid").clicked() {
                                if let Some(spritesheet) = &mut state.current_spritesheet {
                                    spritesheet.grid_width = state.slice_width;
                                    spritesheet.grid_height = state.slice_height;
                                    spritesheet.slice_grid();
                                    info!("Sliced into {} regions", spritesheet.regions.len());
                                }
                            }

                            ui.separator();

                            // Region list
                            ui.heading("📋 Regions");
                            egui::ScrollArea::vertical()
                                .max_height(300.0)
                                .id_source("region_list")
                                .show(ui, |ui| {
                                    if let Some(spritesheet) = &state.current_spritesheet {
                                        for (i, region) in spritesheet.regions.iter().enumerate() {
                                            let is_selected = state.selected_region == Some(i);
                                            if ui
                                                .selectable_label(
                                                    is_selected,
                                                    format!(
                                                        "{}: {}x{} @ ({},{})",
                                                        region.name,
                                                        region.width,
                                                        region.height,
                                                        region.x,
                                                        region.y
                                                    ),
                                                )
                                                .clicked()
                                            {
                                                state.selected_region = Some(i);
                                            }
                                        }
                                    }
                                });
                        }

                        SpritesheetEditorMode::Animate => {
                            ui.heading("🎬 Animation");
                            ui.separator();

                            if state.current_animation.is_none() {
                                state.current_animation = Some(SpriteAnimation::default());
                            }

                            if let Some(animation) = &mut state.current_animation {
                                ui.horizontal(|ui| {
                                    ui.label("Name:");
                                    ui.text_edit_singleline(&mut animation.name);
                                });

                                ui.horizontal(|ui| {
                                    ui.label("Frame Duration:");
                                    ui.add(
                                        egui::DragValue::new(&mut animation.frame_duration)
                                            .speed(0.01)
                                            .range(0.01..=2.0),
                                    );
                                    ui.label("s");
                                });

                                ui.checkbox(&mut animation.looping, "Loop");

                                ui.separator();

                                // Frame list
                                ui.label(format!("Frames: {}", animation.frame_indices.len()));

                                ui.horizontal(|ui| {
                                    if ui.button("+ Add Frame").clicked() {
                                        if let Some(selected) = state.selected_region {
                                            animation.frame_indices.push(selected);
                                        }
                                    }
                                    if ui.button("- Remove Last").clicked() {
                                        animation.frame_indices.pop();
                                    }
                                    if ui.button("🗑️ Clear").clicked() {
                                        animation.frame_indices.clear();
                                    }
                                });

                                egui::ScrollArea::horizontal().id_source("frame_list").show(
                                    ui,
                                    |ui| {
                                        ui.horizontal(|ui| {
                                            for (i, frame_idx) in
                                                animation.frame_indices.iter().enumerate()
                                            {
                                                let is_current = state.preview_frame == i;
                                                let label = format!("{}", frame_idx);
                                                let btn =
                                                    egui::Button::new(label).selected(is_current);
                                                ui.add(btn);
                                            }
                                        });
                                    },
                                );

                                ui.separator();

                                // Preview controls
                                ui.horizontal(|ui| {
                                    if ui
                                        .button(if state.preview_playing { "⏸" } else { "▶" })
                                        .clicked()
                                    {
                                        state.preview_playing = !state.preview_playing;
                                    }
                                    if ui.button("⏹").clicked() {
                                        state.preview_playing = false;
                                        state.preview_frame = 0;
                                    }
                                });

                                ui.separator();

                                // Export button
                                ui.heading("📤 Export");
                                if ui
                                    .button("Export to AnimationPlayer")
                                    .on_hover_text("Creates an AnimationClip from this animation")
                                    .clicked()
                                {
                                    info!(
                                        "Export animation to AnimationPlayer: {:?}",
                                        animation.name
                                    );
                                    // Note: The actual export logic requires access to the selected entity's AnimationPlayer,
                                    // which is done through the main editor UI. This logs the action for now.
                                }
                            }
                        }
                    }
                });
            });
        });

    state.is_open = is_open;
}

// ============================================================================
// PLUGIN
// ============================================================================

pub struct SpritesheetPlugin;

impl Plugin for SpritesheetPlugin {
    fn build(&self, app: &mut App) {
        app.init_asset::<Spritesheet>()
            .init_resource::<SpritesheetEditorState>()
            .add_systems(Update, sprite_animation_system);
    }
}
