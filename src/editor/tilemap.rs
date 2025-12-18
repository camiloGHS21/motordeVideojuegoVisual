// Tilemap System - 2D tile-based level editing
// Similar to Unity Tilemap / Godot TileMap

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ============================================================================
// TILESET
// ============================================================================

/// Resource containing tileset definitions
#[derive(Resource, Default)]
pub struct TilesetRegistry {
    pub tilesets: HashMap<String, Tileset>,
}

/// A collection of tiles from a texture atlas
#[derive(Clone, Serialize, Deserialize)]
pub struct Tileset {
    pub name: String,
    pub texture_path: String,
    #[serde(skip)]
    pub texture_handle: Handle<Image>,
    pub tile_size: UVec2,
    pub columns: u32,
    pub rows: u32,
    pub tile_count: u32,
    pub tiles: Vec<TileDefinition>,
}

impl Default for Tileset {
    fn default() -> Self {
        Self {
            name: "New Tileset".to_string(),
            texture_path: String::new(),
            texture_handle: Handle::default(),
            tile_size: UVec2::new(16, 16),
            columns: 8,
            rows: 8,
            tile_count: 64,
            tiles: Vec::new(),
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct TileDefinition {
    pub id: u32,
    pub name: String,
    pub collision: TileCollision,
    pub properties: HashMap<String, String>,
}

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Default)]
pub enum TileCollision {
    #[default]
    None,
    Solid,
    Platform, // One-way platform
    Slope {
        left_height: f32,
        right_height: f32,
    },
}

// ============================================================================
// TILEMAP COMPONENT
// ============================================================================

/// A grid-based map of tiles
#[derive(Component)]
pub struct Tilemap {
    pub tileset_name: String,
    pub width: u32,
    pub height: u32,
    pub tile_size: Vec2,
    pub layers: Vec<TilemapLayer>,
    pub origin: TilemapOrigin,
}

impl Default for Tilemap {
    fn default() -> Self {
        Self {
            tileset_name: String::new(),
            width: 20,
            height: 15,
            tile_size: Vec2::new(16.0, 16.0),
            layers: vec![TilemapLayer::default()],
            origin: TilemapOrigin::BottomLeft,
        }
    }
}

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Default)]
pub enum TilemapOrigin {
    #[default]
    BottomLeft,
    Center,
    TopLeft,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct TilemapLayer {
    pub name: String,
    pub visible: bool,
    pub z_order: i32,
    pub tiles: Vec<Option<TileInstance>>,
}

impl Default for TilemapLayer {
    fn default() -> Self {
        Self {
            name: "Layer 0".to_string(),
            visible: true,
            z_order: 0,
            tiles: Vec::new(),
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct TileInstance {
    pub tile_id: u32,
    pub flip_x: bool,
    pub flip_y: bool,
    pub rotation: TileRotation,
}

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Default)]
pub enum TileRotation {
    #[default]
    None,
    Clockwise90,
    Clockwise180,
    Clockwise270,
}

// ============================================================================
// TILEMAP HELPERS
// ============================================================================

impl Tilemap {
    pub fn new(width: u32, height: u32, tile_size: Vec2) -> Self {
        let total_tiles = (width * height) as usize;
        Self {
            width,
            height,
            tile_size,
            layers: vec![TilemapLayer {
                name: "Layer 0".to_string(),
                visible: true,
                z_order: 0,
                tiles: vec![None; total_tiles],
            }],
            ..default()
        }
    }

    pub fn get_tile(&self, layer: usize, x: u32, y: u32) -> Option<&TileInstance> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let index = (y * self.width + x) as usize;
        self.layers.get(layer)?.tiles.get(index)?.as_ref()
    }

    pub fn set_tile(&mut self, layer: usize, x: u32, y: u32, tile: Option<TileInstance>) {
        if x >= self.width || y >= self.height {
            return;
        }
        let index = (y * self.width + x) as usize;
        if let Some(layer) = self.layers.get_mut(layer) {
            // Ensure tiles vector is long enough
            while layer.tiles.len() <= index {
                layer.tiles.push(None);
            }
            layer.tiles[index] = tile;
        }
    }

    pub fn add_layer(&mut self, name: &str) {
        let z_order = self.layers.len() as i32;
        let total_tiles = (self.width * self.height) as usize;
        self.layers.push(TilemapLayer {
            name: name.to_string(),
            visible: true,
            z_order,
            tiles: vec![None; total_tiles],
        });
    }

    pub fn world_to_tile(&self, world_pos: Vec2, tilemap_pos: Vec2) -> Option<(u32, u32)> {
        let local_pos = world_pos - tilemap_pos;
        let tx = (local_pos.x / self.tile_size.x).floor() as i32;
        let ty = (local_pos.y / self.tile_size.y).floor() as i32;

        if tx >= 0 && ty >= 0 && (tx as u32) < self.width && (ty as u32) < self.height {
            Some((tx as u32, ty as u32))
        } else {
            None
        }
    }

    pub fn tile_to_world(&self, tx: u32, ty: u32, tilemap_pos: Vec2) -> Vec2 {
        Vec2::new(
            tilemap_pos.x + tx as f32 * self.tile_size.x + self.tile_size.x / 2.0,
            tilemap_pos.y + ty as f32 * self.tile_size.y + self.tile_size.y / 2.0,
        )
    }
}

// ============================================================================
// TILEMAP EDITOR STATE
// ============================================================================

#[derive(Resource, Default)]
pub struct TilemapEditorState {
    pub selected_tileset: Option<String>,
    pub selected_tile: Option<u32>,
    pub selected_layer: usize,
    pub brush_size: u32,
    pub current_tool: TilemapTool,
    pub show_grid: bool,
    pub editing_tilemap: Option<Entity>,
}

#[derive(Clone, Copy, PartialEq, Default)]
pub enum TilemapTool {
    #[default]
    Paint,
    Erase,
    Fill,
    Rectangle,
    Eyedropper,
}

pub fn tilemap_interaction_system(
    mut tilemap_query: Query<(Entity, &mut Tilemap, &GlobalTransform)>,
    editor_state: Res<TilemapEditorState>,
    buttons: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    camera_query: Query<(&Camera, &GlobalTransform)>,
    mut contexts: EguiContexts,
) {
    // 1. Check if we are in a valid state to edit
    if editor_state.editing_tilemap.is_none() {
        return;
    }

    // Check if mouse is over UI
    if let Some(ctx) = contexts.try_ctx_mut() {
        if ctx.is_pointer_over_area() {
            return;
        }
    }

    let (camera, camera_transform) = if let Ok(c) = camera_query.get_single() {
        c
    } else {
        return;
    };

    let window = if let Ok(w) = windows.get_single() {
        w
    } else {
        return;
    };

    // 2. Get mouse position in world coordinates
    if let Some(viewport_position) = window.cursor_position() {
        let world_position = camera
            .viewport_to_world_2d(camera_transform, viewport_position)
            .unwrap_or(Vec2::ZERO);

        // 3. Find the tilemap we are editing
        if let Ok((_, mut tilemap, tilemap_transform)) =
            tilemap_query.get_mut(editor_state.editing_tilemap.unwrap())
        {
            let tilemap_pos = tilemap_transform.translation().truncate();

            // 4. Convert to tile coordinates
            if let Some((tx, ty)) = tilemap.world_to_tile(world_position, tilemap_pos) {
                // 5. Apply tool
                if buttons.pressed(MouseButton::Left) {
                    match editor_state.current_tool {
                        TilemapTool::Paint => {
                            if let Some(tile_id) = editor_state.selected_tile {
                                let tile = Some(TileInstance {
                                    tile_id,
                                    flip_x: false,
                                    flip_y: false,
                                    rotation: TileRotation::None,
                                });
                                tilemap.set_tile(editor_state.selected_layer, tx, ty, tile);
                            }
                        }
                        TilemapTool::Erase => {
                            tilemap.set_tile(editor_state.selected_layer, tx, ty, None);
                        }
                        _ => {} // TODO: Implement other tools
                    }
                } else if buttons.pressed(MouseButton::Right) {
                    // Right click acts as eraser in Paint mode
                    if editor_state.current_tool == TilemapTool::Paint {
                        tilemap.set_tile(editor_state.selected_layer, tx, ty, None);
                    }
                }
            }
        }
    }
}

// ============================================================================
// TILEMAP RENDERING (using gizmos for grid visualization)
// ============================================================================

pub fn tilemap_render_gizmos(
    query: Query<(&Tilemap, &GlobalTransform)>,
    editor_state: Res<TilemapEditorState>,
    mut gizmos: Gizmos,
) {
    if !editor_state.show_grid {
        return;
    }

    for (tilemap, transform) in query.iter() {
        let pos = transform.translation().truncate();
        let grid_color = Color::srgba(0.5, 0.5, 0.5, 0.3);

        // Draw vertical lines
        for x in 0..=tilemap.width {
            let start = Vec2::new(pos.x + x as f32 * tilemap.tile_size.x, pos.y);
            let end = Vec2::new(start.x, pos.y + tilemap.height as f32 * tilemap.tile_size.y);
            gizmos.line_2d(start, end, grid_color);
        }

        // Draw horizontal lines
        for y in 0..=tilemap.height {
            let start = Vec2::new(pos.x, pos.y + y as f32 * tilemap.tile_size.y);
            let end = Vec2::new(pos.x + tilemap.width as f32 * tilemap.tile_size.x, start.y);
            gizmos.line_2d(start, end, grid_color);
        }

        // Draw outline
        let outline_color = Color::srgba(1.0, 1.0, 0.0, 0.8);
        let width = tilemap.width as f32 * tilemap.tile_size.x;
        let height = tilemap.height as f32 * tilemap.tile_size.y;
        gizmos.rect_2d(
            pos + Vec2::new(width / 2.0, height / 2.0),
            0.0,
            Vec2::new(width, height),
            outline_color,
        );
    }
}

// ============================================================================
// TILEMAP EDITOR UI
// ============================================================================

pub fn tilemap_editor_ui(
    ui: &mut egui::Ui,
    tilemap: &mut Tilemap,
    state: &mut TilemapEditorState,
    tileset_registry: &TilesetRegistry,
    _images: &Assets<Image>, // TODO: Use for texture preview if needed
) {
    ui.heading("🗺️ Tilemap Editor");
    ui.separator();

    // Tools
    ui.horizontal(|ui| {
        if ui
            .selectable_label(state.current_tool == TilemapTool::Paint, "🖌️ Paint")
            .clicked()
        {
            state.current_tool = TilemapTool::Paint;
        }
        if ui
            .selectable_label(state.current_tool == TilemapTool::Erase, "🧹 Erase")
            .clicked()
        {
            state.current_tool = TilemapTool::Erase;
        }
        if ui
            .selectable_label(state.current_tool == TilemapTool::Fill, "🪣 Fill")
            .clicked()
        {
            state.current_tool = TilemapTool::Fill;
        }
        if ui
            .selectable_label(state.current_tool == TilemapTool::Rectangle, "⬜ Rect")
            .clicked()
        {
            state.current_tool = TilemapTool::Rectangle;
        }
    });

    ui.separator();

    // Map settings
    ui.collapsing("Map Settings", |ui| {
        ui.horizontal(|ui| {
            ui.label("Width:");
            ui.add(
                egui::DragValue::new(&mut tilemap.width)
                    .speed(1)
                    .range(1..=500),
            );
        });
        ui.horizontal(|ui| {
            ui.label("Height:");
            ui.add(
                egui::DragValue::new(&mut tilemap.height)
                    .speed(1)
                    .range(1..=500),
            );
        });
        ui.horizontal(|ui| {
            ui.label("Tile Size:");
            ui.add(
                egui::DragValue::new(&mut tilemap.tile_size.x)
                    .speed(1.0)
                    .prefix("W:"),
            );
            ui.add(
                egui::DragValue::new(&mut tilemap.tile_size.y)
                    .speed(1.0)
                    .prefix("H:"),
            );
        });
        ui.checkbox(&mut state.show_grid, "Show Grid");
    });

    ui.separator();

    // Layers
    ui.collapsing("Layers", |ui| {
        for (i, layer) in tilemap.layers.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                ui.checkbox(&mut layer.visible, "");
                if ui
                    .selectable_label(state.selected_layer == i, &layer.name)
                    .clicked()
                {
                    state.selected_layer = i;
                }
            });
        }
        if ui.button("➕ Add Layer").clicked() {
            let new_name = format!("Layer {}", tilemap.layers.len());
            tilemap.add_layer(&new_name);
        }
    });

    ui.separator();

    // Tile palette
    ui.label("Tile Palette:");

    // Tileset selector
    egui::ComboBox::from_label("Tileset")
        .selected_text(state.selected_tileset.as_deref().unwrap_or("None"))
        .show_ui(ui, |ui| {
            for name in tileset_registry.tilesets.keys() {
                if ui
                    .selectable_label(state.selected_tileset.as_ref() == Some(name), name)
                    .clicked()
                {
                    state.selected_tileset = Some(name.clone());
                    // Update tilemap tileset name
                    tilemap.tileset_name = name.clone();
                }
            }
        });

    if let Some(tileset_name) = &state.selected_tileset {
        if let Some(tileset) = tileset_registry.tilesets.get(tileset_name) {
            // Visual Palette
            egui::ScrollArea::vertical()
                .max_height(200.0)
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        for tile_id in 0..tileset.tile_count {
                            let selected = state.selected_tile == Some(tile_id);

                            // Calculate UVs or just use a button with ID for now if texture not loaded
                            // For Phase 2 MVP, we'll stick to ID buttons but styled better
                            // In Phase 3 we can add actual texture rendering in the palette

                            let btn = egui::Button::new(format!("{}", tile_id))
                                .min_size(egui::vec2(32.0, 32.0))
                                .selected(selected);

                            if ui.add(btn).clicked() {
                                state.selected_tile = Some(tile_id);
                            }
                        }
                    });
                });
        }
    } else {
        ui.label("Select a Tileset to view tiles");
    }

    ui.separator();

    // Brush settings
    ui.horizontal(|ui| {
        ui.label("Brush Size:");
        ui.add(egui::Slider::new(&mut state.brush_size, 1..=10));
    });
}

pub fn tilemap_inspector_ui(ui: &mut egui::Ui, tilemap: &mut Tilemap) {
    ui.collapsing("🗺️ Tilemap", |ui| {
        ui.horizontal(|ui| {
            ui.label("Tileset:");
            ui.text_edit_singleline(&mut tilemap.tileset_name);
        });
        ui.horizontal(|ui| {
            ui.label("Size:");
            ui.label(format!("{}x{}", tilemap.width, tilemap.height));
        });
        ui.horizontal(|ui| {
            ui.label("Tile Size:");
            ui.label(format!(
                "{:.0}x{:.0}",
                tilemap.tile_size.x, tilemap.tile_size.y
            ));
        });
        ui.horizontal(|ui| {
            ui.label("Layers:");
            ui.label(format!("{}", tilemap.layers.len()));
        });
    });
}

// ============================================================================
// TILEMAP PLUGIN
// ============================================================================

pub struct TilemapPlugin;

impl Plugin for TilemapPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TilesetRegistry>()
            .init_resource::<TilemapEditorState>()
            .add_systems(Update, (tilemap_render_gizmos, tilemap_interaction_system));
    }
}
