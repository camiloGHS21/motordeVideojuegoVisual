use bevy::input::mouse::{MouseMotion, MouseWheel};
use bevy::prelude::*;
use bevy::render::camera::RenderTarget;
use bevy::render::render_resource::{
    Extent3d, TextureDescriptor, TextureDimension, TextureFormat, TextureUsages,
};
use bevy::render::view::RenderLayers;
use bevy_egui::{egui, EguiContexts};
use bevy_mod_picking::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize)]
struct VoxelData {
    voxels: Vec<((i32, i32, i32), [f32; 4])>,
}

#[derive(Resource)]
pub struct VoxelEditorState {
    pub is_open: bool,
    pub voxels: HashMap<IVec3, (Entity, Color)>,
    pub selected_color: Color,
    pub tool: VoxelTool,
    pub brush_size: i32,
    pub texture_handle: Option<Handle<Image>>,
    pub camera_entity: Option<Entity>,
    pub viewport_rect: Option<egui::Rect>,
    // MagicaVoxel-style UI fields
    pub palette: Vec<Color>,
    pub selected_palette_index: usize,
    pub camera_view: CameraView,
    pub grid_size: i32,
    pub cursor_pos: IVec3,
    pub show_grid: bool,
    pub grid_entity: Option<Entity>,
    pub grid_box_entity: Option<Entity>,
    pub axis_entities: Vec<Entity>,
    // Camera orbit state
    pub camera_yaw: f32,
    pub camera_pitch: f32,
    pub camera_distance: f32,
    pub camera_focus: Vec3,
    pub viewport_hovered: bool,
    // New features
    pub mirror_x: bool,
    pub mirror_y: bool,
    pub mirror_z: bool,
    pub box_start: Option<IVec3>,
    pub undo_stack: Vec<HashMap<IVec3, Color>>,
    pub last_placed_pos: Option<IVec3>,
}

impl Default for VoxelEditorState {
    fn default() -> Self {
        Self {
            is_open: false,
            voxels: HashMap::new(),
            selected_color: Color::srgb(1.0, 0.5, 0.2), // Orange default
            tool: VoxelTool::default(),
            brush_size: 1,
            texture_handle: None,
            camera_entity: None,
            viewport_rect: None,
            palette: generate_palette(),
            selected_palette_index: 16, // First color after grayscale
            camera_view: CameraView::Free,
            grid_size: 16,
            cursor_pos: IVec3::ZERO,
            show_grid: true,
            grid_entity: None,
            grid_box_entity: None,
            axis_entities: Vec::new(),
            camera_yaw: std::f32::consts::FRAC_PI_4,
            camera_pitch: 0.5,
            camera_distance: 20.0,
            camera_focus: Vec3::new(8.0, 0.0, 8.0),
            viewport_hovered: false,
            mirror_x: false,
            mirror_y: false,
            mirror_z: false,
            box_start: None,
            undo_stack: Vec::new(),
            last_placed_pos: None,
        }
    }
}

#[derive(Default, PartialEq, Eq, Clone, Copy, Debug)]
pub enum VoxelTool {
    #[default]
    Place,
    Box,
    Line,
    Fill,
    Paint,
    Attach,
    Erase,
    PickColor,
}

#[derive(Default, PartialEq, Eq, Clone, Copy, Debug)]
pub enum CameraView {
    #[default]
    Free,
    Top,
    Front,
    Left,
}

#[derive(Component)]
pub struct VoxelEditorCamera;

#[derive(Component)]
pub struct VoxelGridFloor;

#[derive(Component)]
pub struct VoxelGridBox;

#[derive(Component)]
pub struct VoxelAxisGizmo;

/// Generate a MagicaVoxel-style color palette
fn generate_palette() -> Vec<Color> {
    let mut palette = Vec::with_capacity(256);

    // Grayscale row (16 colors)
    for i in 0..16 {
        let v = i as f32 / 15.0;
        palette.push(Color::srgb(v, v, v));
    }

    // Vibrant primary colors
    let primary_colors = [
        (1.0, 0.0, 0.0), // Red
        (1.0, 0.5, 0.0), // Orange
        (1.0, 1.0, 0.0), // Yellow
        (0.5, 1.0, 0.0), // Lime
        (0.0, 1.0, 0.0), // Green
        (0.0, 1.0, 0.5), // Mint
        (0.0, 1.0, 1.0), // Cyan
        (0.0, 0.5, 1.0), // Sky
        (0.0, 0.0, 1.0), // Blue
        (0.5, 0.0, 1.0), // Purple
        (1.0, 0.0, 1.0), // Magenta
        (1.0, 0.0, 0.5), // Pink
    ];

    // Add primary colors with 4 brightness levels
    for (r, g, b) in &primary_colors {
        for brightness in [0.3, 0.5, 0.75, 1.0] {
            palette.push(Color::srgb(r * brightness, g * brightness, b * brightness));
        }
    }

    // Add more color variations
    for hue in 0..24 {
        for sat in 0..4 {
            let h = hue as f32 / 24.0;
            let s = 0.4 + sat as f32 * 0.2;
            let (r, g, b) = hsl_to_rgb(h, s, 0.5);
            palette.push(Color::srgb(r, g, b));
        }
    }

    // Fill remaining
    while palette.len() < 256 {
        let idx = palette.len();
        let hue = (idx as f32 * 0.05) % 1.0;
        let (r, g, b) = hsl_to_rgb(hue, 0.7, 0.5);
        palette.push(Color::srgb(r, g, b));
    }

    palette
}

fn hsl_to_rgb(h: f32, s: f32, l: f32) -> (f32, f32, f32) {
    if s == 0.0 {
        return (l, l, l);
    }

    let q = if l < 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };
    let p = 2.0 * l - q;

    let r = hue_to_rgb(p, q, h + 1.0 / 3.0);
    let g = hue_to_rgb(p, q, h);
    let b = hue_to_rgb(p, q, h - 1.0 / 3.0);

    (r, g, b)
}

fn hue_to_rgb(p: f32, q: f32, mut t: f32) -> f32 {
    if t < 0.0 {
        t += 1.0;
    }
    if t > 1.0 {
        t -= 1.0;
    }

    if t < 1.0 / 6.0 {
        return p + (q - p) * 6.0 * t;
    }
    if t < 1.0 / 2.0 {
        return q;
    }
    if t < 2.0 / 3.0 {
        return p + (q - p) * (2.0 / 3.0 - t) * 6.0;
    }
    p
}

pub fn setup_voxel_editor(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut state: ResMut<VoxelEditorState>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let size = Extent3d {
        width: 800,
        height: 600,
        ..default()
    };

    let mut image = Image {
        texture_descriptor: TextureDescriptor {
            label: None,
            size,
            dimension: TextureDimension::D2,
            format: TextureFormat::Bgra8UnormSrgb,
            mip_level_count: 1,
            sample_count: 1,
            usage: TextureUsages::TEXTURE_BINDING
                | TextureUsages::COPY_DST
                | TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        },
        ..default()
    };

    image.resize(size);

    let image_handle = images.add(image);
    state.texture_handle = Some(image_handle.clone());

    // Spawn the camera
    let camera_entity = commands
        .spawn((
            Camera3dBundle {
                camera: Camera {
                    target: RenderTarget::Image(image_handle),
                    clear_color: ClearColorConfig::Custom(Color::srgb(0.12, 0.12, 0.15)),
                    ..default()
                },
                transform: Transform::from_xyz(15.0, 12.0, 15.0)
                    .looking_at(Vec3::new(8.0, 0.0, 8.0), Vec3::Y),
                ..default()
            },
            VoxelEditorCamera,
            RenderLayers::layer(1),
        ))
        .id();

    state.camera_entity = Some(camera_entity);

    // Spawn grid floor
    spawn_grid_floor(&mut commands, &mut meshes, &mut materials, &mut state);

    // Spawn 3D grid box (wireframe cube)
    spawn_grid_box(&mut commands, &mut meshes, &mut materials, &mut state);

    // Spawn axis gizmo
    spawn_axis_gizmo(&mut commands, &mut meshes, &mut materials, &mut state);

    // Spawn lights for the voxel scene
    commands.spawn((
        PointLightBundle {
            point_light: PointLight {
                intensity: 80000.0,
                shadows_enabled: false,
                ..default()
            },
            transform: Transform::from_xyz(8.0, 20.0, 8.0),
            ..default()
        },
        RenderLayers::layer(1),
    ));

    commands.spawn((
        PointLightBundle {
            point_light: PointLight {
                intensity: 30000.0,
                shadows_enabled: false,
                ..default()
            },
            transform: Transform::from_xyz(-5.0, 10.0, 20.0),
            ..default()
        },
        RenderLayers::layer(1),
    ));
}

fn spawn_grid_floor(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    state: &mut VoxelEditorState,
) {
    let grid_size = state.grid_size as f32;

    let mut positions = Vec::new();
    let mut indices = Vec::new();

    for i in 0..=state.grid_size {
        let z = i as f32;
        let idx = positions.len() as u32;
        positions.push([0.0, 0.0, z]);
        positions.push([grid_size, 0.0, z]);
        indices.push(idx);
        indices.push(idx + 1);
    }

    for i in 0..=state.grid_size {
        let x = i as f32;
        let idx = positions.len() as u32;
        positions.push([x, 0.0, 0.0]);
        positions.push([x, 0.0, grid_size]);
        indices.push(idx);
        indices.push(idx + 1);
    }

    let mut mesh = Mesh::new(bevy::render::mesh::PrimitiveTopology::LineList, default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_indices(bevy::render::mesh::Indices::U32(indices));

    let grid_entity = commands
        .spawn((
            PbrBundle {
                mesh: meshes.add(mesh),
                material: materials.add(StandardMaterial {
                    base_color: Color::srgba(0.5, 0.5, 0.5, 1.0),
                    unlit: true,
                    ..default()
                }),
                transform: Transform::from_translation(Vec3::new(0.0, -0.01, 0.0)),
                ..default()
            },
            VoxelGridFloor,
            RenderLayers::layer(1),
            Pickable::IGNORE,
        ))
        .id();

    state.grid_entity = Some(grid_entity);
}

fn spawn_grid_box(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    state: &mut VoxelEditorState,
) {
    let s = state.grid_size as f32;
    let h = state.grid_size as f32; // Height same as width

    let mut positions = Vec::new();
    let mut indices = Vec::new();

    // Bottom face edges
    let bottom_corners = [[0.0, 0.0, 0.0], [s, 0.0, 0.0], [s, 0.0, s], [0.0, 0.0, s]];

    // Top face edges
    let top_corners = [[0.0, h, 0.0], [s, h, 0.0], [s, h, s], [0.0, h, s]];

    // Add bottom face edges
    for i in 0..4 {
        let idx = positions.len() as u32;
        positions.push(bottom_corners[i]);
        positions.push(bottom_corners[(i + 1) % 4]);
        indices.push(idx);
        indices.push(idx + 1);
    }

    // Add top face edges
    for i in 0..4 {
        let idx = positions.len() as u32;
        positions.push(top_corners[i]);
        positions.push(top_corners[(i + 1) % 4]);
        indices.push(idx);
        indices.push(idx + 1);
    }

    // Add vertical edges connecting top and bottom
    for i in 0..4 {
        let idx = positions.len() as u32;
        positions.push(bottom_corners[i]);
        positions.push(top_corners[i]);
        indices.push(idx);
        indices.push(idx + 1);
    }

    // Add grid lines on the back walls (for MagicaVoxel look)
    // Back wall (z = s)
    for i in 0..=state.grid_size {
        // Horizontal lines
        let idx = positions.len() as u32;
        positions.push([0.0, i as f32, s]);
        positions.push([s, i as f32, s]);
        indices.push(idx);
        indices.push(idx + 1);

        // Vertical lines
        let idx = positions.len() as u32;
        positions.push([i as f32, 0.0, s]);
        positions.push([i as f32, h, s]);
        indices.push(idx);
        indices.push(idx + 1);
    }

    // Right wall (x = s)
    for i in 0..=state.grid_size {
        // Horizontal lines
        let idx = positions.len() as u32;
        positions.push([s, i as f32, 0.0]);
        positions.push([s, i as f32, s]);
        indices.push(idx);
        indices.push(idx + 1);

        // Vertical lines
        let idx = positions.len() as u32;
        positions.push([s, 0.0, i as f32]);
        positions.push([s, h, i as f32]);
        indices.push(idx);
        indices.push(idx + 1);
    }

    let mut mesh = Mesh::new(bevy::render::mesh::PrimitiveTopology::LineList, default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_indices(bevy::render::mesh::Indices::U32(indices));

    let grid_box_entity = commands
        .spawn((
            PbrBundle {
                mesh: meshes.add(mesh),
                material: materials.add(StandardMaterial {
                    base_color: Color::srgba(0.4, 0.4, 0.45, 1.0),
                    unlit: true,
                    ..default()
                }),
                ..default()
            },
            VoxelGridBox,
            RenderLayers::layer(1),
            Pickable::IGNORE,
        ))
        .id();

    state.grid_box_entity = Some(grid_box_entity);
}

fn spawn_axis_gizmo(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    state: &mut VoxelEditorState,
) {
    let axis_length = 3.0;
    let axis_radius = 0.06;

    // X axis (Red)
    let x_axis = commands
        .spawn((
            PbrBundle {
                mesh: meshes.add(Cylinder::new(axis_radius, axis_length)),
                material: materials.add(StandardMaterial {
                    base_color: Color::srgb(1.0, 0.2, 0.2),
                    unlit: true,
                    ..default()
                }),
                transform: Transform::from_translation(Vec3::new(axis_length / 2.0, 0.0, 0.0))
                    .with_rotation(Quat::from_rotation_z(-std::f32::consts::FRAC_PI_2)),
                ..default()
            },
            VoxelAxisGizmo,
            RenderLayers::layer(1),
            Pickable::IGNORE,
        ))
        .id();

    // Y axis (Green)
    let y_axis = commands
        .spawn((
            PbrBundle {
                mesh: meshes.add(Cylinder::new(axis_radius, axis_length)),
                material: materials.add(StandardMaterial {
                    base_color: Color::srgb(0.2, 1.0, 0.2),
                    unlit: true,
                    ..default()
                }),
                transform: Transform::from_translation(Vec3::new(0.0, axis_length / 2.0, 0.0)),
                ..default()
            },
            VoxelAxisGizmo,
            RenderLayers::layer(1),
            Pickable::IGNORE,
        ))
        .id();

    // Z axis (Blue)
    let z_axis = commands
        .spawn((
            PbrBundle {
                mesh: meshes.add(Cylinder::new(axis_radius, axis_length)),
                material: materials.add(StandardMaterial {
                    base_color: Color::srgb(0.3, 0.5, 1.0),
                    unlit: true,
                    ..default()
                }),
                transform: Transform::from_translation(Vec3::new(0.0, 0.0, axis_length / 2.0))
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                ..default()
            },
            VoxelAxisGizmo,
            RenderLayers::layer(1),
            Pickable::IGNORE,
        ))
        .id();

    state.axis_entities = vec![x_axis, y_axis, z_axis];
}

pub fn voxel_editor_ui(
    contexts: &mut EguiContexts,
    state: &mut VoxelEditorState,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    if !state.is_open {
        return;
    }

    let texture_id = if let Some(texture_handle) = &state.texture_handle {
        Some(contexts.add_image(texture_handle.clone()))
    } else {
        None
    };

    let Some(ctx) = contexts.try_ctx_mut() else {
        return;
    };
    let mut is_open = state.is_open;

    egui::Window::new("Voxel Editor")
        .open(&mut is_open)
        .default_size(egui::vec2(950.0, 650.0))
        .min_size(egui::vec2(250.0, 250.0))
        .resizable(true)
        .vscroll(false)
        .hscroll(false)
        .show(ctx, |ui| {
            // Use BottomUp layout to place Status Bar at the bottom first
            ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                // Bottom status bar
                ui.horizontal(|ui| {
                    ui.label(format!("Tool: {:?}", state.tool));
                    ui.separator();
                    ui.label(format!("Voxels: {}", state.voxels.len()));
                });
                ui.separator();

                // Main Content (fills remaining space from top down)
                ui.with_layout(egui::Layout::top_down(egui::Align::LEFT), |ui| {
                    // Top Menu Bar
                    ui.horizontal(|ui| {
                        ui.menu_button("File", |ui| {
                            if ui.button("New").clicked() {
                                for (entity, _) in state.voxels.values() {
                                    commands.entity(*entity).despawn();
                                }
                                state.voxels.clear();
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui.button("Save").clicked() {
                                save_model(state);
                                ui.close_menu();
                            }
                            if ui.button("Load").clicked() {
                                load_model(state, commands, meshes, materials);
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui.button("Export to Scene").clicked() {
                                export_to_scene(state, commands, meshes, materials);
                                ui.close_menu();
                            }
                        });

                        ui.menu_button("Options", |ui| {
                            ui.checkbox(&mut state.show_grid, "Show Grid");
                        });

                        ui.separator();

                        // View tabs
                        if ui
                            .selectable_label(state.camera_view == CameraView::Free, "Free")
                            .clicked()
                        {
                            state.camera_view = CameraView::Free;
                        }
                        if ui
                            .selectable_label(state.camera_view == CameraView::Top, "Top")
                            .clicked()
                        {
                            state.camera_view = CameraView::Top;
                        }
                        if ui
                            .selectable_label(state.camera_view == CameraView::Front, "Front")
                            .clicked()
                        {
                            state.camera_view = CameraView::Front;
                        }
                        if ui
                            .selectable_label(state.camera_view == CameraView::Left, "Left")
                            .clicked()
                        {
                            state.camera_view = CameraView::Left;
                        }
                    });

                    ui.separator();

                    let available_height = ui.available_height();

                    ui.horizontal(|ui| {
                        // LEFT PANEL: Palette + Tools
                        ui.vertical(|ui| {
                            ui.set_width(170.0);
                            ui.set_height(available_height);

                            egui::ScrollArea::vertical()
                                .id_source("voxel_left_panel_scroll")
                                .show(ui, |ui| {
                                    // Current color preview (larger)
                                    ui.horizontal(|ui| {
                                        let rgba = state.selected_color.to_srgba();
                                        let color32 = egui::Color32::from_rgb(
                                            (rgba.red * 255.0) as u8,
                                            (rgba.green * 255.0) as u8,
                                            (rgba.blue * 255.0) as u8,
                                        );
                                        let (rect, _) = ui.allocate_exact_size(
                                            egui::vec2(40.0, 40.0),
                                            egui::Sense::hover(),
                                        );
                                        ui.painter().rect_filled(rect, 4.0, color32);
                                        ui.painter().rect_stroke(
                                            rect,
                                            4.0,
                                            egui::Stroke::new(1.0, egui::Color32::WHITE),
                                        );
                                    });

                                    ui.add_space(4.0);
                                    ui.label("Palette");

                                    // Color Palette Grid
                                    let cell_size = 9.0;
                                    let cols = 16;
                                    let rows = 16;

                                    egui::Frame::dark_canvas(ui.style()).show(ui, |ui| {
                                        for row in 0..rows {
                                            ui.horizontal(|ui| {
                                                ui.spacing_mut().item_spacing =
                                                    egui::vec2(0.0, 0.0);
                                                for col in 0..cols {
                                                    let idx = row * cols + col;
                                                    if idx < state.palette.len() {
                                                        let color = state.palette[idx];
                                                        let rgba = color.to_srgba();
                                                        let egui_color = egui::Color32::from_rgb(
                                                            (rgba.red * 255.0) as u8,
                                                            (rgba.green * 255.0) as u8,
                                                            (rgba.blue * 255.0) as u8,
                                                        );

                                                        let (rect, response) = ui
                                                            .allocate_exact_size(
                                                                egui::vec2(cell_size, cell_size),
                                                                egui::Sense::click(),
                                                            );

                                                        ui.painter()
                                                            .rect_filled(rect, 0.0, egui_color);

                                                        // Highlight selected
                                                        if idx == state.selected_palette_index {
                                                            ui.painter().rect_stroke(
                                                                rect,
                                                                0.0,
                                                                egui::Stroke::new(
                                                                    2.0,
                                                                    egui::Color32::WHITE,
                                                                ),
                                                            );
                                                        }

                                                        if response.clicked() {
                                                            state.selected_palette_index = idx;
                                                            state.selected_color = color;
                                                        }
                                                    }
                                                }
                                            });
                                        }
                                    });

                                    ui.add_space(8.0);
                                    ui.separator();

                                    // Tools Section
                                    ui.label("Tools");

                                    ui.horizontal(|ui| {
                                        if ui
                                            .selectable_label(
                                                state.tool == VoxelTool::Place,
                                                "🖌 Place",
                                            )
                                            .clicked()
                                        {
                                            state.tool = VoxelTool::Place;
                                        }
                                        if ui
                                            .selectable_label(
                                                state.tool == VoxelTool::Erase,
                                                "✖ Erase",
                                            )
                                            .clicked()
                                        {
                                            state.tool = VoxelTool::Erase;
                                        }
                                    });
                                    ui.horizontal(|ui| {
                                        if ui
                                            .selectable_label(state.tool == VoxelTool::Box, "▢ Box")
                                            .clicked()
                                        {
                                            state.tool = VoxelTool::Box;
                                        }
                                        if ui
                                            .selectable_label(
                                                state.tool == VoxelTool::Fill,
                                                "◼ Fill",
                                            )
                                            .clicked()
                                        {
                                            state.tool = VoxelTool::Fill;
                                        }
                                    });
                                    ui.horizontal(|ui| {
                                        if ui
                                            .selectable_label(
                                                state.tool == VoxelTool::Paint,
                                                "🎨 Paint",
                                            )
                                            .clicked()
                                        {
                                            state.tool = VoxelTool::Paint;
                                        }
                                        if ui
                                            .selectable_label(
                                                state.tool == VoxelTool::Attach,
                                                "➕ Attach",
                                            )
                                            .clicked()
                                        {
                                            state.tool = VoxelTool::Attach;
                                        }
                                    });
                                    ui.horizontal(|ui| {
                                        if ui
                                            .selectable_label(
                                                state.tool == VoxelTool::Line,
                                                "📏 Line",
                                            )
                                            .clicked()
                                        {
                                            state.tool = VoxelTool::Line;
                                        }
                                        if ui
                                            .selectable_label(
                                                state.tool == VoxelTool::PickColor,
                                                "💉 Pick",
                                            )
                                            .clicked()
                                        {
                                            state.tool = VoxelTool::PickColor;
                                        }
                                    });

                                    ui.add_space(4.0);
                                    ui.horizontal(|ui| {
                                        ui.label("Size:");
                                        ui.add(
                                            egui::DragValue::new(&mut state.brush_size)
                                                .range(1..=5),
                                        );
                                    });

                                    ui.add_space(8.0);
                                    ui.separator();

                                    // Mirror options
                                    ui.label("Mirror");
                                    ui.horizontal(|ui| {
                                        ui.checkbox(&mut state.mirror_x, "X");
                                        ui.checkbox(&mut state.mirror_y, "Y");
                                        ui.checkbox(&mut state.mirror_z, "Z");
                                    });

                                    ui.add_space(8.0);
                                    ui.separator();
                                    ui.label("Camera Controls:");
                                    ui.label("Right drag: Orbit");
                                    ui.label("Middle drag: Pan");
                                    ui.label("Scroll: Zoom");
                                });
                        });

                        ui.separator();

                        // CENTER: Viewport
                        let right_panel_width = 100.0;
                        let center_width = ui.available_width() - right_panel_width - 20.0;

                        ui.vertical(|ui| {
                            ui.set_width(center_width);
                            ui.set_height(available_height);

                            if let Some(tid) = texture_id {
                                let viewport_size = ui.available_size();
                                let response = ui.add(
                                    egui::Image::new(egui::load::SizedTexture::new(
                                        tid,
                                        viewport_size,
                                    ))
                                    .sense(egui::Sense::click_and_drag()),
                                );

                                state.viewport_rect = Some(response.rect);
                                state.viewport_hovered = response.hovered();
                            } else {
                                ui.label("Viewport not initialized");
                            }
                        });

                        ui.separator();

                        // RIGHT PANEL: Info
                        ui.vertical(|ui| {
                            ui.set_width(right_panel_width);
                            ui.set_height(available_height);

                            egui::ScrollArea::vertical()
                                .id_source("voxel_right_panel_scroll")
                                .show(ui, |ui| {
                                    ui.label("Cursor");
                                    ui.label(format!("X: {}", state.cursor_pos.x));
                                    ui.label(format!("Y: {}", state.cursor_pos.y));
                                    ui.label(format!("Z: {}", state.cursor_pos.z));

                                    ui.add_space(8.0);
                                    ui.separator();

                                    ui.label("Model");
                                    ui.label(format!("{} voxels", state.voxels.len()));

                                    ui.add_space(8.0);
                                    ui.separator();

                                    ui.label("Grid");
                                    ui.add(
                                        egui::DragValue::new(&mut state.grid_size)
                                            .range(8..=32)
                                            .prefix("Size: "),
                                    );
                                });
                        });
                    });
                });
            });
        });

    state.is_open = is_open;
}

fn save_model(state: &VoxelEditorState) {
    if let Some(path) = rfd::FileDialog::new()
        .add_filter("Voxel Model", &["json"])
        .save_file()
    {
        let data: Vec<((i32, i32, i32), [f32; 4])> = state
            .voxels
            .iter()
            .map(|(pos, (_, color))| ((pos.x, pos.y, pos.z), color.to_linear().to_f32_array()))
            .collect();
        let voxel_data = VoxelData { voxels: data };
        if let Ok(json) = serde_json::to_string(&voxel_data) {
            std::fs::write(path, json).ok();
        }
    }
}

fn load_model(
    state: &mut VoxelEditorState,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    if let Some(path) = rfd::FileDialog::new()
        .add_filter("Voxel Model", &["json"])
        .pick_file()
    {
        if let Ok(content) = std::fs::read_to_string(path) {
            if let Ok(voxel_data) = serde_json::from_str::<VoxelData>(&content) {
                for (entity, _) in state.voxels.values() {
                    commands.entity(*entity).despawn();
                }
                state.voxels.clear();

                for ((x, y, z), color_array) in voxel_data.voxels {
                    let pos = IVec3::new(x, y, z);
                    let color = Color::linear_rgba(
                        color_array[0],
                        color_array[1],
                        color_array[2],
                        color_array[3],
                    );
                    let old_color = state.selected_color;
                    state.selected_color = color;
                    spawn_voxel(commands, state, meshes, materials, pos);
                    state.selected_color = old_color;
                }
            }
        }
    }
}

fn export_to_scene(
    state: &VoxelEditorState,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    if state.voxels.is_empty() {
        return;
    }

    // Calculate center of the voxel model
    let mut min_pos = IVec3::new(i32::MAX, i32::MAX, i32::MAX);
    let mut max_pos = IVec3::new(i32::MIN, i32::MIN, i32::MIN);

    for pos in state.voxels.keys() {
        min_pos = min_pos.min(*pos);
        max_pos = max_pos.max(*pos);
    }

    let center = (min_pos + max_pos).as_vec3() / 2.0;

    // Spawn a parent entity for the exported model
    let parent = commands
        .spawn((
            SpatialBundle {
                transform: Transform::from_translation(Vec3::new(0.0, 1.0, 0.0)),
                ..default()
            },
            Name::new("Exported Voxel Model"),
        ))
        .id();

    // Spawn all voxels as children (in layer 0 for main scene)
    for (pos, (_, color)) in state.voxels.iter() {
        let local_pos = pos.as_vec3() - center + Vec3::new(0.5, 0.5, 0.5);

        let voxel_entity = commands
            .spawn((PbrBundle {
                mesh: meshes.add(Cuboid::new(0.98, 0.98, 0.98)),
                material: materials.add(StandardMaterial {
                    base_color: *color,
                    ..default()
                }),
                transform: Transform::from_translation(local_pos),
                ..default()
            },))
            .id();

        commands.entity(parent).add_child(voxel_entity);
    }
}

// System to handle camera controls
pub fn voxel_camera_system(
    mut state: ResMut<VoxelEditorState>,
    mut camera_q: Query<&mut Transform, With<VoxelEditorCamera>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut mouse_motion: EventReader<MouseMotion>,
    mut mouse_wheel: EventReader<MouseWheel>,
) {
    if !state.is_open {
        return;
    }

    // Only control camera when viewport is hovered
    if !state.viewport_hovered {
        mouse_motion.clear();
        mouse_wheel.clear();
        return;
    }

    let mut delta = Vec2::ZERO;
    for event in mouse_motion.read() {
        delta += event.delta;
    }

    let mut scroll = 0.0;
    for event in mouse_wheel.read() {
        scroll += event.y;
    }

    // Orbit camera (right mouse button)
    if mouse.pressed(MouseButton::Right) && delta != Vec2::ZERO {
        state.camera_yaw -= delta.x * 0.005;
        state.camera_pitch -= delta.y * 0.005;
        state.camera_pitch = state.camera_pitch.clamp(-1.4, 1.4);
    }

    // Pan camera (middle mouse button)
    if mouse.pressed(MouseButton::Middle) && delta != Vec2::ZERO {
        if let Ok(transform) = camera_q.get_single() {
            let right = transform.right();
            let up = Vec3::Y;
            state.camera_focus += right * -delta.x * 0.02;
            state.camera_focus += up * delta.y * 0.02;
        }
    }

    // Zoom (scroll wheel)
    if scroll != 0.0 {
        state.camera_distance -= scroll * 1.5;
        state.camera_distance = state.camera_distance.clamp(5.0, 50.0);
    }

    // Apply camera transform
    if let Ok(mut transform) = camera_q.get_single_mut() {
        match state.camera_view {
            CameraView::Free => {
                let x = state.camera_focus.x
                    + state.camera_distance * state.camera_yaw.cos() * state.camera_pitch.cos();
                let y = state.camera_focus.y + state.camera_distance * state.camera_pitch.sin();
                let z = state.camera_focus.z
                    + state.camera_distance * state.camera_yaw.sin() * state.camera_pitch.cos();

                transform.translation = Vec3::new(x, y, z);
                transform.look_at(state.camera_focus, Vec3::Y);
            }
            CameraView::Top => {
                let center = Vec3::new(
                    state.grid_size as f32 / 2.0,
                    0.0,
                    state.grid_size as f32 / 2.0,
                );
                transform.translation = Vec3::new(center.x, 30.0, center.z);
                transform.look_at(center, Vec3::Z);
            }
            CameraView::Front => {
                let center = Vec3::new(
                    state.grid_size as f32 / 2.0,
                    5.0,
                    state.grid_size as f32 / 2.0,
                );
                transform.translation = Vec3::new(center.x, center.y, -20.0);
                transform.look_at(center, Vec3::Y);
            }
            CameraView::Left => {
                let center = Vec3::new(
                    state.grid_size as f32 / 2.0,
                    5.0,
                    state.grid_size as f32 / 2.0,
                );
                transform.translation = Vec3::new(-20.0, center.y, center.z);
                transform.look_at(center, Vec3::Y);
            }
        }
    }
}

// System to handle 3D interaction (Raycasting)
pub fn voxel_interaction_system(
    mut commands: Commands,
    mut state: ResMut<VoxelEditorState>,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    camera_q: Query<(&Camera, &GlobalTransform), With<VoxelEditorCamera>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if !state.is_open {
        return;
    }

    // Only process on single click (just_pressed) for reliable behavior
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }

    if let Some(rect) = state.viewport_rect {
        if let Ok(window) = windows.get_single() {
            if let Some(cursor_pos) = window.cursor_position() {
                let egui_pos = egui::pos2(cursor_pos.x, cursor_pos.y);

                if rect.contains(egui_pos) {
                    let rel_x = egui_pos.x - rect.min.x;
                    let rel_y = egui_pos.y - rect.min.y;

                    let width = rect.width();
                    let height = rect.height();

                    if let Ok((camera, camera_transform)) = camera_q.get_single() {
                        let texture_size = Vec2::new(800.0, 600.0);

                        let viewport_pos = Vec2::new(
                            (rel_x / width) * texture_size.x,
                            (rel_y / height) * texture_size.y,
                        );

                        if let Some(ray) = camera.viewport_to_world(camera_transform, viewport_pos)
                        {
                            // First, try to raycast against existing voxels (for stacking)
                            let mut closest_hit: Option<(IVec3, f32, Vec3)> = None;

                            for (voxel_pos, _) in state.voxels.iter() {
                                let voxel_min = Vec3::new(
                                    voxel_pos.x as f32,
                                    voxel_pos.y as f32,
                                    voxel_pos.z as f32,
                                );
                                let voxel_max = voxel_min + Vec3::ONE;

                                if let Some((t, normal)) = ray_aabb_intersection(
                                    ray.origin,
                                    *ray.direction,
                                    voxel_min,
                                    voxel_max,
                                ) {
                                    if t > 0.0 {
                                        if closest_hit.is_none() || t < closest_hit.unwrap().1 {
                                            closest_hit = Some((*voxel_pos, t, normal));
                                        }
                                    }
                                }
                            }

                            // Calculate target position
                            let target_pos = if let Some((hit_pos, _, normal)) = closest_hit {
                                // Stack on top of existing voxel
                                let offset = IVec3::new(
                                    normal.x.round() as i32,
                                    normal.y.round() as i32,
                                    normal.z.round() as i32,
                                );
                                hit_pos + offset
                            } else {
                                // Raycast to ground plane
                                let dir = *ray.direction;
                                let t = -ray.origin.y / dir.y;
                                if t > 0.0 {
                                    let point = ray.origin + dir * t;
                                    IVec3::new(point.x.floor() as i32, 0, point.z.floor() as i32)
                                } else {
                                    return;
                                }
                            };

                            // Update cursor position
                            state.cursor_pos = target_pos;

                            match state.tool {
                                VoxelTool::Place | VoxelTool::Attach => {
                                    if !state.voxels.contains_key(&target_pos) {
                                        spawn_voxel(
                                            &mut commands,
                                            &mut state,
                                            &mut meshes,
                                            &mut materials,
                                            target_pos,
                                        );
                                    }
                                }
                                VoxelTool::Box => {
                                    if state.box_start.is_none() {
                                        state.box_start = Some(target_pos);
                                    } else {
                                        let start = state.box_start.take().unwrap();
                                        fill_box(
                                            &mut commands,
                                            &mut state,
                                            &mut meshes,
                                            &mut materials,
                                            start,
                                            target_pos,
                                        );
                                    }
                                }
                                VoxelTool::Line => {
                                    if state.box_start.is_none() {
                                        state.box_start = Some(target_pos);
                                    } else {
                                        let start = state.box_start.take().unwrap();
                                        draw_line(
                                            &mut commands,
                                            &mut state,
                                            &mut meshes,
                                            &mut materials,
                                            start,
                                            target_pos,
                                        );
                                    }
                                }
                                VoxelTool::Fill => {
                                    // Fill current Y level
                                    let y = target_pos.y;
                                    for x in 0..state.grid_size {
                                        for z in 0..state.grid_size {
                                            let pos = IVec3::new(x, y, z);
                                            if !state.voxels.contains_key(&pos) {
                                                spawn_voxel(
                                                    &mut commands,
                                                    &mut state,
                                                    &mut meshes,
                                                    &mut materials,
                                                    pos,
                                                );
                                            }
                                        }
                                    }
                                }
                                VoxelTool::Paint => {
                                    if let Some((hit_pos, _, _)) = closest_hit {
                                        if let Some((entity, _)) = state.voxels.get(&hit_pos) {
                                            commands.entity(*entity).despawn();
                                        }
                                        state.voxels.remove(&hit_pos);
                                        spawn_voxel(
                                            &mut commands,
                                            &mut state,
                                            &mut meshes,
                                            &mut materials,
                                            hit_pos,
                                        );
                                    }
                                }
                                VoxelTool::Erase => {
                                    if let Some((hit_pos, _, _)) = closest_hit {
                                        if let Some((entity, _)) = state.voxels.remove(&hit_pos) {
                                            commands.entity(entity).despawn();
                                        }
                                    }
                                }
                                VoxelTool::PickColor => {
                                    if let Some((hit_pos, _, _)) = closest_hit {
                                        if let Some((_, color)) = state.voxels.get(&hit_pos) {
                                            state.selected_color = *color;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

// Ray-AABB intersection returning t value and hit normal
fn ray_aabb_intersection(
    origin: Vec3,
    direction: Vec3,
    min: Vec3,
    max: Vec3,
) -> Option<(f32, Vec3)> {
    let inv_dir = Vec3::new(1.0 / direction.x, 1.0 / direction.y, 1.0 / direction.z);

    let t1 = (min.x - origin.x) * inv_dir.x;
    let t2 = (max.x - origin.x) * inv_dir.x;
    let t3 = (min.y - origin.y) * inv_dir.y;
    let t4 = (max.y - origin.y) * inv_dir.y;
    let t5 = (min.z - origin.z) * inv_dir.z;
    let t6 = (max.z - origin.z) * inv_dir.z;

    let tmin = t1.min(t2).max(t3.min(t4)).max(t5.min(t6));
    let tmax = t1.max(t2).min(t3.max(t4)).min(t5.max(t6));

    if tmax < 0.0 || tmin > tmax {
        return None;
    }

    let t = if tmin < 0.0 { tmax } else { tmin };

    // Calculate hit normal
    let hit_point = origin + direction * t;
    let center = (min + max) / 2.0;
    let relative = hit_point - center;
    let half_size = (max - min) / 2.0;

    let normal = if (relative.x.abs() / half_size.x)
        > (relative.y.abs() / half_size.y).max(relative.z.abs() / half_size.z)
    {
        Vec3::new(relative.x.signum(), 0.0, 0.0)
    } else if (relative.y.abs() / half_size.y) > (relative.z.abs() / half_size.z) {
        Vec3::new(0.0, relative.y.signum(), 0.0)
    } else {
        Vec3::new(0.0, 0.0, relative.z.signum())
    };

    Some((t, normal))
}

fn spawn_voxel(
    commands: &mut Commands,
    state: &mut VoxelEditorState,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    pos: IVec3,
) {
    let color = state.selected_color;
    let id = commands
        .spawn((
            PbrBundle {
                mesh: meshes.add(Cuboid::new(0.98, 0.98, 0.98)),
                material: materials.add(StandardMaterial {
                    base_color: color,
                    ..default()
                }),
                transform: Transform::from_translation(Vec3::new(
                    pos.x as f32 + 0.5,
                    pos.y as f32 + 0.5,
                    pos.z as f32 + 0.5,
                )),
                ..default()
            },
            PickableBundle::default(),
            RenderLayers::layer(1),
        ))
        .id();
    state.voxels.insert(pos, (id, color));
}

fn spawn_voxel_with_mirror(
    commands: &mut Commands,
    state: &mut VoxelEditorState,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    pos: IVec3,
) {
    // Spawn the main voxel
    if !state.voxels.contains_key(&pos) {
        spawn_voxel(commands, state, meshes, materials, pos);
    }

    let center = state.grid_size / 2;

    // Mirror X
    if state.mirror_x {
        let mirrored = IVec3::new(2 * center - pos.x - 1, pos.y, pos.z);
        if !state.voxels.contains_key(&mirrored) {
            spawn_voxel(commands, state, meshes, materials, mirrored);
        }
    }

    // Mirror Y
    if state.mirror_y {
        let mirrored = IVec3::new(pos.x, 2 * center - pos.y - 1, pos.z);
        if !state.voxels.contains_key(&mirrored) {
            spawn_voxel(commands, state, meshes, materials, mirrored);
        }
    }

    // Mirror Z
    if state.mirror_z {
        let mirrored = IVec3::new(pos.x, pos.y, 2 * center - pos.z - 1);
        if !state.voxels.contains_key(&mirrored) {
            spawn_voxel(commands, state, meshes, materials, mirrored);
        }
    }
}

fn fill_box(
    commands: &mut Commands,
    state: &mut VoxelEditorState,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    start: IVec3,
    end: IVec3,
) {
    let min_x = start.x.min(end.x);
    let max_x = start.x.max(end.x);
    let min_y = start.y.min(end.y);
    let max_y = start.y.max(end.y);
    let min_z = start.z.min(end.z);
    let max_z = start.z.max(end.z);

    for x in min_x..=max_x {
        for y in min_y..=max_y {
            for z in min_z..=max_z {
                let pos = IVec3::new(x, y, z);
                if !state.voxels.contains_key(&pos) {
                    spawn_voxel(commands, state, meshes, materials, pos);
                }
            }
        }
    }
}

fn draw_line(
    commands: &mut Commands,
    state: &mut VoxelEditorState,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    start: IVec3,
    end: IVec3,
) {
    // Bresenham's line algorithm in 3D
    let dx = (end.x - start.x).abs();
    let dy = (end.y - start.y).abs();
    let dz = (end.z - start.z).abs();

    let sx = if start.x < end.x { 1 } else { -1 };
    let sy = if start.y < end.y { 1 } else { -1 };
    let sz = if start.z < end.z { 1 } else { -1 };

    let dm = dx.max(dy).max(dz);
    let mut pos = start;

    for _ in 0..=dm {
        if !state.voxels.contains_key(&pos) {
            spawn_voxel(commands, state, meshes, materials, pos);
        }

        if pos == end {
            break;
        }

        // Advance each axis proportionally
        let ex = 2 * (pos.x - start.x) * dm - 2 * dx * ((pos.x - start.x).abs());
        let ey = 2 * (pos.y - start.y) * dm - 2 * dy * ((pos.y - start.y).abs());
        let ez = 2 * (pos.z - start.z) * dm - 2 * dz * ((pos.z - start.z).abs());

        if dx >= dy && dx >= dz {
            pos.x += sx;
            if ey.abs() <= dm {
                pos.y += sy * (dy > 0) as i32;
            }
            if ez.abs() <= dm {
                pos.z += sz * (dz > 0) as i32;
            }
        } else if dy >= dz {
            pos.y += sy;
            if ex.abs() <= dm {
                pos.x += sx * (dx > 0) as i32;
            }
            if ez.abs() <= dm {
                pos.z += sz * (dz > 0) as i32;
            }
        } else {
            pos.z += sz;
            if ex.abs() <= dm {
                pos.x += sx * (dx > 0) as i32;
            }
            if ey.abs() <= dm {
                pos.y += sy * (dy > 0) as i32;
            }
        }
    }
}
