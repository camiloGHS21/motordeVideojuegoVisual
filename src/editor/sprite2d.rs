// Advanced 2D Sprite Module - Unity-like features
use bevy::prelude::*;
use bevy_egui::egui;

/// Draw mode for sprites
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum SpriteDrawMode {
    #[default]
    Simple, // Draw as-is
    Sliced, // 9-slice for UI elements
    Tiled,  // Tile the sprite
}

/// Advanced Sprite Renderer component with Unity-like features
#[derive(Component, Clone, Debug)]
pub struct SpriteRenderer {
    /// Path to the sprite image
    pub image_path: String,
    /// Loaded image handle
    pub image_handle: Option<Handle<Image>>,
    /// Color tint
    pub color: Color,
    /// Flip X
    pub flip_x: bool,
    /// Flip Y  
    pub flip_y: bool,
    /// Sorting layer ID
    pub sorting_layer: usize,
    /// Order in layer (higher = on top)
    pub order_in_layer: i32,
    /// Draw mode
    pub draw_mode: SpriteDrawMode,
    /// Pixels per unit
    pub pixels_per_unit: f32,
    /// Custom size (None = use image size)
    pub custom_size: Option<Vec2>,
    /// Sprite rect (for clipping from spritesheets)
    pub sprite_rect: Option<Rect>,
    /// Pivot point (0,0 = bottom-left, 1,1 = top-right, 0.5,0.5 = center)
    pub pivot: Vec2,
    /// Is the sprite visible
    pub visible: bool,
    /// Animation clip name (if using SpriteAnimator)
    pub animation_clip: Option<String>,
    /// Frames for the current animation (used by AnimationPlayer with SpriteFrame property)
    pub animation_frames: Vec<Handle<Image>>,
}

impl Default for SpriteRenderer {
    fn default() -> Self {
        Self {
            image_path: String::new(),
            image_handle: None,
            color: Color::WHITE,
            flip_x: false,
            flip_y: false,
            sorting_layer: 0, // Default layer ID
            order_in_layer: 0,
            draw_mode: SpriteDrawMode::Simple,
            pixels_per_unit: 100.0,
            custom_size: Some(Vec2::new(100.0, 100.0)),
            sprite_rect: None,
            pivot: Vec2::new(0.5, 0.5),
            visible: true,
            animation_clip: None,
            animation_frames: Vec::new(),
        }
    }
}

// ============================================================================
// SPRITESHEET ANIMATION COMPONENT
// ============================================================================

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A single animation within a spritesheet
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SpriteAnimation {
    /// Animation name (e.g., "Walk", "Run", "Idle")
    pub name: String,
    /// Frame indices in the spritesheet
    pub frame_indices: Vec<usize>,
    /// Frames per second
    pub fps: f32,
    /// Whether this animation loops
    pub looping: bool,
}

impl Default for SpriteAnimation {
    fn default() -> Self {
        Self {
            name: "Animation".to_string(),
            frame_indices: Vec::new(),
            fps: 10.0,
            looping: true,
        }
    }
}

/// Spritesheet configuration file format (.sprite)
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct SpritesheetConfig {
    /// Path to the spritesheet image
    pub image_path: String,
    /// Frame width in pixels
    pub frame_width: u32,
    /// Frame height in pixels
    pub frame_height: u32,
    /// Total columns in spritesheet
    pub columns: u32,
    /// Total rows in spritesheet
    pub rows: u32,
    /// Named animations
    pub animations: HashMap<String, SpriteAnimation>,
}

/// Component for sprites with spritesheet animations
#[derive(Component, Clone, Debug)]
pub struct SpritesheetAnimator {
    /// Loaded spritesheet configuration
    pub config: Option<SpritesheetConfig>,
    /// Path to the .sprite config file
    pub config_path: String,
    /// Spritesheet image handle
    pub spritesheet_handle: Option<Handle<Image>>,
    /// All frame handles (sliced from spritesheet)
    pub frame_handles: Vec<Handle<Image>>,
    /// Currently selected animation name
    pub current_animation: Option<String>,
    /// Current frame index within the animation
    pub current_frame: usize,
    /// Animation timer
    pub frame_timer: f32,
    /// Is playing
    pub is_playing: bool,
    /// Selected frame for preview (in inspector)
    pub selected_frame: Option<usize>,
}

impl Default for SpritesheetAnimator {
    fn default() -> Self {
        Self {
            config: None,
            config_path: String::new(),
            spritesheet_handle: None,
            frame_handles: Vec::new(),
            current_animation: None,
            current_frame: 0,
            frame_timer: 0.0,
            is_playing: false,
            selected_frame: None,
        }
    }
}

/// State for the spritesheet loader modal
#[derive(Resource, Default)]
pub struct SpritesheetLoaderState {
    /// Is the loader modal open
    pub is_open: bool,
    /// Entity to attach the spritesheet to
    pub target_entity: Option<Entity>,
    /// Animation name being created
    pub animation_name: String,
    /// Loaded image path
    pub image_path: String,
    /// Loaded image data
    pub loaded_image: Option<Handle<Image>>,
    /// Frame dimensions
    pub frame_width: u32,
    pub frame_height: u32,
    /// Detected columns/rows
    pub columns: u32,
    pub rows: u32,
    /// Total frames detected
    pub total_frames: u32,
    /// Selected frames for the animation
    pub selected_frames: Vec<usize>,
    /// Preview frame index
    pub preview_frame: usize,
    /// Config file path
    pub config_path: String,
}

/// Inspector UI for SpriteRenderer
pub fn sprite_renderer_inspector(
    ui: &mut egui::Ui,
    renderer: &mut SpriteRenderer,
    asset_server: &AssetServer,
    commands: &mut Commands,
    entity: Entity,
    images: &mut Assets<Image>,
    mut anim_player_opt: Option<&mut super::animation::AnimationPlayer>,
    sorting_layers: &crate::editor::sorting_layers::SortingLayers,
) {
    ui.collapsing("🖼️ SPRITE RENDERER", |ui| {
        egui::Grid::new("sprite_renderer_grid")
            .num_columns(2)
            .spacing([40.0, 4.0])
            .show(ui, |ui| {
                // Image path with file picker
                ui.label("Image:");
                ui.horizontal(|ui| {
                    // Show path or "None"
                    let path_display = if renderer.image_path.is_empty() {
                        "None".to_string()
                    } else {
                        std::path::Path::new(&renderer.image_path)
                            .file_name()
                            .map(|name| name.to_string_lossy().to_string())
                            .unwrap_or_else(|| renderer.image_path.clone())
                    };
                    ui.label(egui::RichText::new(path_display).size(10.0));

                    if ui.button("📂").on_hover_text("Select Image").clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Images", &["png", "jpg", "jpeg", "bmp"])
                            .pick_file()
                        {
                            // Load image directly from path
                            match image::open(&path) {
                                Ok(img) => {
                                    use bevy::render::render_asset::RenderAssetUsages;
                                    // Convert to Bevy Image using helper
                                    let mut bevy_image = Image::from_dynamic(
                                        img,
                                        true,
                                        RenderAssetUsages::RENDER_WORLD
                                            | RenderAssetUsages::MAIN_WORLD,
                                    );

                                    // Set sampler to nearest for pixel art
                                    bevy_image.sampler =
                                        bevy::render::texture::ImageSampler::nearest();

                                    // Add to assets
                                    let handle = images.add(bevy_image);
                                    bevy::log::info!(
                                        "Successfully loaded image: {:?} (Handle: {:?})",
                                        path,
                                        handle
                                    );

                                    // Update renderer
                                    renderer.image_path = path.display().to_string();
                                    renderer.image_handle = Some(handle.clone());

                                    // Also update the entity's main image handle if it exists
                                    commands.entity(entity).insert(handle);
                                }
                                Err(e) => {
                                    bevy::log::error!("Failed to load image {:?}: {}", path, e);
                                }
                            }
                        }
                    }
                });
                ui.end_row();

                // Color
                ui.label("Color:");
                let mut color_arr = renderer.color.to_linear().to_f32_array();
                if ui
                    .color_edit_button_rgba_unmultiplied(&mut color_arr)
                    .changed()
                {
                    renderer.color = Color::LinearRgba(LinearRgba::from_f32_array(color_arr));
                }
                ui.end_row();

                // Flip options
                ui.label("Flip:");
                ui.horizontal(|ui| {
                    ui.checkbox(&mut renderer.flip_x, "X");
                    ui.checkbox(&mut renderer.flip_y, "Y");
                });
                ui.end_row();

                // Sorting layer
                ui.label("Sorting Layer:");
                let current_layer_name = sorting_layers
                    .layers
                    .iter()
                    .find(|l| l.id == renderer.sorting_layer)
                    .map(|l| l.name.as_str())
                    .unwrap_or("Unknown");

                egui::ComboBox::from_id_source("sorting_layer")
                    .selected_text(current_layer_name)
                    .show_ui(ui, |ui| {
                        for layer in &sorting_layers.layers {
                            let selected = renderer.sorting_layer == layer.id;
                            if ui.selectable_label(selected, &layer.name).clicked() {
                                renderer.sorting_layer = layer.id;
                            }
                        }
                    });
                ui.end_row();

                // Order in layer
                ui.label("Order in Layer:");
                ui.add(egui::DragValue::new(&mut renderer.order_in_layer).speed(1));
                ui.end_row();

                // Draw mode
                ui.label("Draw Mode:");
                egui::ComboBox::from_id_source("draw_mode")
                    .selected_text(match renderer.draw_mode {
                        SpriteDrawMode::Simple => "Simple",
                        SpriteDrawMode::Sliced => "Sliced",
                        SpriteDrawMode::Tiled => "Tiled",
                    })
                    .show_ui(ui, |ui| {
                        if ui
                            .selectable_label(
                                matches!(renderer.draw_mode, SpriteDrawMode::Simple),
                                "Simple",
                            )
                            .clicked()
                        {
                            renderer.draw_mode = SpriteDrawMode::Simple;
                        }
                        if ui
                            .selectable_label(
                                matches!(renderer.draw_mode, SpriteDrawMode::Sliced),
                                "Sliced",
                            )
                            .clicked()
                        {
                            renderer.draw_mode = SpriteDrawMode::Sliced;
                        }
                        if ui
                            .selectable_label(
                                matches!(renderer.draw_mode, SpriteDrawMode::Tiled),
                                "Tiled",
                            )
                            .clicked()
                        {
                            renderer.draw_mode = SpriteDrawMode::Tiled;
                        }
                    });
                ui.end_row();

                // Pixels per unit
                ui.label("Pixels Per Unit:");
                ui.add(
                    egui::DragValue::new(&mut renderer.pixels_per_unit)
                        .speed(1.0)
                        .range(1.0..=1000.0),
                );
                ui.end_row();

                // Custom size
                ui.label("Size & Pivot");
                ui.vertical(|ui| {
                    let mut use_custom = renderer.custom_size.is_some();
                    if ui.checkbox(&mut use_custom, "Override Size").changed() {
                        renderer.custom_size = if use_custom {
                            Some(Vec2::new(100.0, 100.0))
                        } else {
                            None
                        };
                    }

                    if let Some(ref mut size) = renderer.custom_size {
                        ui.horizontal(|ui| {
                            ui.label("W:");
                            ui.add(egui::DragValue::new(&mut size.x).speed(1.0));
                            ui.label("H:");
                            ui.add(egui::DragValue::new(&mut size.y).speed(1.0));
                        });
                    }

                    ui.horizontal(|ui| {
                        ui.label("Pivot:");
                        ui.add(
                            egui::DragValue::new(&mut renderer.pivot.x)
                                .speed(0.1)
                                .range(0.0..=1.0),
                        );
                        ui.add(
                            egui::DragValue::new(&mut renderer.pivot.y)
                                .speed(0.1)
                                .range(0.0..=1.0),
                        );
                    });
                });
                ui.end_row();
            });
    });
}

/// System to sync SpriteRenderer to Bevy Sprite
pub fn sync_sprite_renderer_system(
    mut commands: Commands,
    mut query: Query<
        (
            Entity,
            &SpriteRenderer,
            Option<&mut Sprite>,
            Option<&mut Handle<Image>>,
            Option<&mut Visibility>,
            &mut Transform,
        ),
        Changed<SpriteRenderer>,
    >,
    sorting_layers: Res<crate::editor::sorting_layers::SortingLayers>,
) {
    for (entity, renderer, sprite_opt, image_handle_opt, visibility_opt, mut transform) in
        query.iter_mut()
    {
        // 1. Sync Sprite Component
        if let Some(mut sprite) = sprite_opt {
            sprite.color = renderer.color;
            sprite.flip_x = renderer.flip_x;
            sprite.flip_y = renderer.flip_y;
            sprite.custom_size = renderer.custom_size;
            sprite.rect = renderer.sprite_rect;
            sprite.anchor = bevy::sprite::Anchor::Custom(Vec2::new(
                renderer.pivot.x - 0.5,
                renderer.pivot.y - 0.5,
            ));
        } else {
            let new_sprite = Sprite {
                color: renderer.color,
                flip_x: renderer.flip_x,
                flip_y: renderer.flip_y,
                custom_size: renderer.custom_size,
                rect: renderer.sprite_rect,
                anchor: bevy::sprite::Anchor::Custom(Vec2::new(
                    renderer.pivot.x - 0.5,
                    renderer.pivot.y - 0.5,
                )),
                ..default()
            };
            commands.entity(entity).insert(new_sprite);
        }

        // 2. Sync Image Handle
        if let Some(renderer_handle) = &renderer.image_handle {
            if let Some(mut handle) = image_handle_opt {
                if *handle != *renderer_handle {
                    *handle = renderer_handle.clone();
                }
            } else {
                commands.entity(entity).insert(renderer_handle.clone());
            }
        }

        // 3. Sync Visibility
        if let Some(mut visibility) = visibility_opt {
            *visibility = if renderer.visible {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
        } else {
            commands.entity(entity).insert((
                if renderer.visible {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                },
                InheritedVisibility::default(),
                ViewVisibility::default(),
                GlobalTransform::default(),
            ));
        }

        // 4. Sync Z-Order
        let layer_order = sorting_layers
            .layers
            .iter()
            .find(|l| l.id == renderer.sorting_layer)
            .map(|l| l.order)
            .unwrap_or(0);

        // Layer order * 100 + order in layer * 0.1
        let z = layer_order as f32 * 100.0 + renderer.order_in_layer as f32 * 0.01 + 0.1;
        transform.translation.z = z;
    }
}

fn debug_sprite_system(
    query: Query<
        (
            Entity,
            &Sprite,
            &Handle<Image>,
            &Visibility,
            &GlobalTransform,
        ),
        With<SpriteRenderer>,
    >,
    editor_state: Res<super::EditorState>,
) {
    if let Some(selected) = editor_state.selected_entity {
        if let Ok((entity, sprite, handle, vis, global_transform)) = query.get(selected) {
            bevy::log::info!(
                "DEBUG SPRITE: Entity: {:?} | Vis: {:?} | Pos: {} | Size: {:?} | Handle: {:?}",
                entity,
                vis,
                global_transform.translation(),
                sprite.custom_size,
                handle
            );
        }
    }
}

// ============================================================================
// SPRITESHEET ANIMATOR INSPECTOR
// ============================================================================

/// Inspector UI for SpritesheetAnimator component
pub fn spritesheet_animator_inspector(
    ui: &mut egui::Ui,
    animator: &mut SpritesheetAnimator,
    loader_state: &mut SpritesheetLoaderState,
    entity: Entity,
    images: &mut Assets<Image>,
    commands: &mut Commands,
    renderer: &mut SpriteRenderer,
) {
    ui.collapsing("🎬 SPRITESHEET ANIMATOR", |ui| {
        // Load Spritesheet button
        if animator.config.is_none() {
            if ui.button("📂 Load Spritesheet...").clicked() {
                loader_state.is_open = true;
                loader_state.target_entity = Some(entity);
                loader_state.animation_name = "Walk".to_string();
                loader_state.frame_width = 32;
                loader_state.frame_height = 32;
            }
            ui.label("No spritesheet loaded");
        } else if let Some(ref config) = animator.config {
            // Show loaded spritesheet info
            ui.label(format!("📷 Image: {}", config.image_path));
            ui.label(format!(
                "📐 Frame: {}x{}",
                config.frame_width, config.frame_height
            ));
            ui.label(format!("🎞️ {} animations", config.animations.len()));

            ui.separator();

            // Animation selector
            ui.label("Animations:");
            let anim_names: Vec<String> = config.animations.keys().cloned().collect();
            for name in &anim_names {
                let is_current = animator.current_animation.as_ref() == Some(name);
                if ui
                    .selectable_label(is_current, format!("▶ {}", name))
                    .clicked()
                {
                    animator.current_animation = Some(name.clone());
                    animator.current_frame = 0;
                    animator.frame_timer = 0.0;
                }
            }

            ui.separator();

            // Playback controls
            ui.horizontal(|ui| {
                if ui
                    .button(if animator.is_playing {
                        "⏸ Pause"
                    } else {
                        "▶ Play"
                    })
                    .clicked()
                {
                    animator.is_playing = !animator.is_playing;
                }
                if ui.button("⏹ Stop").clicked() {
                    animator.is_playing = false;
                    animator.current_frame = 0;
                    animator.frame_timer = 0.0;
                }
            });

            // Frame grid
            if !animator.frame_handles.is_empty() {
                ui.separator();
                ui.label("Frames:");
                egui::ScrollArea::horizontal()
                    .id_source("sprite_animator_frames")
                    .max_height(80.0)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            for (i, _handle) in animator.frame_handles.iter().enumerate() {
                                let is_selected = animator.selected_frame == Some(i);
                                let size = egui::vec2(48.0, 48.0);
                                let (response, painter) =
                                    ui.allocate_painter(size, egui::Sense::click());
                                let rect = response.rect;

                                let bg_color = if is_selected {
                                    egui::Color32::from_rgb(80, 150, 220)
                                } else {
                                    egui::Color32::from_rgb(50, 55, 65)
                                };
                                painter.rect_filled(rect, 4.0, bg_color);
                                painter.rect_stroke(
                                    rect,
                                    4.0,
                                    egui::Stroke::new(1.0, egui::Color32::from_rgb(80, 85, 95)),
                                );
                                painter.text(
                                    rect.center(),
                                    egui::Align2::CENTER_CENTER,
                                    format!("{}", i),
                                    egui::FontId::proportional(14.0),
                                    egui::Color32::WHITE,
                                );

                                if response.clicked() {
                                    animator.selected_frame = Some(i);
                                }
                            }
                        });
                    });
            }

            // Add new animation button
            ui.separator();
            if ui.button("➕ Add Animation").clicked() {
                loader_state.is_open = true;
                loader_state.target_entity = Some(entity);
                loader_state.animation_name = format!("Animation{}", config.animations.len());
            }

            // Clear button
            if ui.button("🗑️ Clear Spritesheet").clicked() {
                animator.config = None;
                animator.frame_handles.clear();
                animator.current_animation = None;
                animator.is_playing = false;
            }
        }
    });

    // Update renderer to show selected frame when not playing
    if !animator.is_playing {
        if let Some(frame_idx) = animator.selected_frame {
            if frame_idx < animator.frame_handles.len() {
                renderer.image_handle = Some(animator.frame_handles[frame_idx].clone());
            }
        }
    }
}

/// Modal window for loading spritesheets
pub fn spritesheet_loader_modal(
    ctx: &egui::Context,
    loader_state: &mut SpritesheetLoaderState,
    images: &mut Assets<Image>,
    animator_query: &mut Query<&mut SpritesheetAnimator>,
) {
    if !loader_state.is_open {
        return;
    }

    egui::Window::new("📂 Load Spritesheet")
        .collapsible(false)
        .resizable(true)
        .default_width(400.0)
        .show(ctx, |ui| {
            ui.heading("Create Animation from Spritesheet");
            ui.separator();

            // Animation name
            ui.horizontal(|ui| {
                ui.label("Animation Name:");
                ui.text_edit_singleline(&mut loader_state.animation_name);
            });

            // Image file picker
            ui.horizontal(|ui| {
                ui.label("Spritesheet Image:");
                if loader_state.image_path.is_empty() {
                    ui.label("None");
                } else {
                    ui.label(&loader_state.image_path);
                }
                if ui.button("📂 Browse...").clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("Images", &["png", "jpg", "jpeg"])
                        .pick_file()
                    {
                        loader_state.image_path = path.display().to_string();
                        // Try to load and detect dimensions
                        if let Ok(img) = image::open(&path) {
                            let (w, h) = (img.width(), img.height());
                            if loader_state.frame_width > 0 && loader_state.frame_height > 0 {
                                loader_state.columns = w / loader_state.frame_width;
                                loader_state.rows = h / loader_state.frame_height;
                                loader_state.total_frames =
                                    loader_state.columns * loader_state.rows;
                            }
                        }
                    }
                }
            });

            // Frame dimensions
            ui.horizontal(|ui| {
                ui.label("Frame Width:");
                if ui
                    .add(
                        egui::DragValue::new(&mut loader_state.frame_width)
                            .speed(1)
                            .range(1..=1024),
                    )
                    .changed()
                {
                    if !loader_state.image_path.is_empty() {
                        if let Ok(img) = image::open(&loader_state.image_path) {
                            loader_state.columns = img.width() / loader_state.frame_width.max(1);
                            loader_state.total_frames = loader_state.columns * loader_state.rows;
                        }
                    }
                }
                ui.label("Height:");
                if ui
                    .add(
                        egui::DragValue::new(&mut loader_state.frame_height)
                            .speed(1)
                            .range(1..=1024),
                    )
                    .changed()
                {
                    if !loader_state.image_path.is_empty() {
                        if let Ok(img) = image::open(&loader_state.image_path) {
                            loader_state.rows = img.height() / loader_state.frame_height.max(1);
                            loader_state.total_frames = loader_state.columns * loader_state.rows;
                        }
                    }
                }
            });

            // Show detected info
            if loader_state.total_frames > 0 {
                ui.label(format!(
                    "📊 Detected: {} columns x {} rows = {} frames",
                    loader_state.columns, loader_state.rows, loader_state.total_frames
                ));
            }

            ui.separator();

            // Action buttons
            ui.horizontal(|ui| {
                if ui.button("✅ Save & Load").clicked() {
                    if !loader_state.animation_name.is_empty()
                        && !loader_state.image_path.is_empty()
                    {
                        // Load and slice the spritesheet
                        if let Some(entity) = loader_state.target_entity {
                            if let Ok(mut animator) = animator_query.get_mut(entity) {
                                // Create config
                                let mut config = animator.config.take().unwrap_or_default();
                                config.image_path = loader_state.image_path.clone();
                                config.frame_width = loader_state.frame_width;
                                config.frame_height = loader_state.frame_height;
                                config.columns = loader_state.columns;
                                config.rows = loader_state.rows;

                                // Create animation with all frames
                                let anim = SpriteAnimation {
                                    name: loader_state.animation_name.clone(),
                                    frame_indices: (0..loader_state.total_frames as usize)
                                        .collect(),
                                    fps: 10.0,
                                    looping: true,
                                };
                                config
                                    .animations
                                    .insert(loader_state.animation_name.clone(), anim);

                                // Slice spritesheet into frames
                                if let Ok(source_img) = image::open(&loader_state.image_path) {
                                    use bevy::render::render_asset::RenderAssetUsages;
                                    animator.frame_handles.clear();

                                    for row in 0..loader_state.rows {
                                        for col in 0..loader_state.columns {
                                            let x = col * loader_state.frame_width;
                                            let y = row * loader_state.frame_height;

                                            let frame = source_img.crop_imm(
                                                x,
                                                y,
                                                loader_state.frame_width,
                                                loader_state.frame_height,
                                            );
                                            let mut bevy_img = Image::from_dynamic(
                                                frame.to_rgba8().into(),
                                                true,
                                                RenderAssetUsages::RENDER_WORLD
                                                    | RenderAssetUsages::MAIN_WORLD,
                                            );
                                            bevy_img.sampler =
                                                bevy::render::texture::ImageSampler::nearest();
                                            let handle = images.add(bevy_img);
                                            animator.frame_handles.push(handle);
                                        }
                                    }

                                    bevy::log::info!(
                                        "Sliced spritesheet into {} frames",
                                        animator.frame_handles.len()
                                    );
                                }

                                animator.config = Some(config);
                                animator.current_animation =
                                    Some(loader_state.animation_name.clone());
                            }
                        }

                        // Reset and close
                        *loader_state = SpritesheetLoaderState::default();
                    }
                }

                if ui.button("❌ Cancel").clicked() {
                    *loader_state = SpritesheetLoaderState::default();
                }
            });
        });
}

pub struct Sprite2DPlugin;

impl Plugin for Sprite2DPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SpritesheetLoaderState>().add_systems(
            Update,
            (
                sync_sprite_renderer_system,
                debug_sprite_system,
                spritesheet_animator_system,
            ),
        );
    }
}

/// System to update spritesheet animations
pub fn spritesheet_animator_system(
    time: Res<Time>,
    mut query: Query<(&mut SpritesheetAnimator, &mut SpriteRenderer)>,
) {
    for (mut animator, mut renderer) in query.iter_mut() {
        if !animator.is_playing {
            continue;
        }

        // Extract the data we need before borrowing mutably
        let (frame_indices, fps, looping, frame_handles_len) = {
            let Some(ref anim_name) = animator.current_animation else {
                continue;
            };
            let Some(ref config) = animator.config else {
                continue;
            };
            let Some(anim) = config.animations.get(anim_name) else {
                continue;
            };

            if anim.frame_indices.is_empty() {
                continue;
            }

            (
                anim.frame_indices.clone(),
                anim.fps,
                anim.looping,
                animator.frame_handles.len(),
            )
        };

        // Now we can mutate freely
        animator.frame_timer += time.delta_seconds();
        let frame_duration = 1.0 / fps;

        if animator.frame_timer >= frame_duration {
            animator.frame_timer -= frame_duration;
            animator.current_frame += 1;

            if animator.current_frame >= frame_indices.len() {
                if looping {
                    animator.current_frame = 0;
                } else {
                    animator.current_frame = frame_indices.len() - 1;
                    animator.is_playing = false;
                }
            }
        }

        // Update sprite renderer with current frame
        let frame_idx = frame_indices[animator.current_frame];
        if frame_idx < frame_handles_len {
            renderer.image_handle = Some(animator.frame_handles[frame_idx].clone());
        }
    }
}
