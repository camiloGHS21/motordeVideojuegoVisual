use bevy::prelude::*;

pub mod animation;
pub mod animator;
mod assets_panel;
pub mod audio;
pub mod camera;
pub mod components;
pub mod console;
pub mod culling;
pub mod export;
pub mod game_systems_ui;
pub mod game_ui;
pub mod grid;
mod hierarchy;
mod inspector;
mod loaders;
pub mod model_loader;
pub mod nodes;
pub mod particles;
pub mod persistence;
pub mod physics2d;
pub mod prefabs;
pub mod scene_metadata;
mod script_loader;
pub mod skeleton;
pub mod sorting_layers;
pub mod sprite2d;
pub mod sprite_editor;
pub mod spritesheet;
pub mod templates;
pub mod terrain;
mod theme;
pub mod tilemap;
pub mod tween;
mod ui;
pub mod ui_editor;
pub mod voxel_editor;

pub struct EditorPlugin;

impl Plugin for EditorPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<EditorState>()
            .init_resource::<nodes::NodeGraph>()
            .init_resource::<console::ConsoleLogs>()
            .init_resource::<GameControl>()
            .init_resource::<sprite_editor::SpriteEditorState>()
            .init_resource::<voxel_editor::VoxelEditorState>()
            .init_resource::<ScriptRegistry>()
            .init_resource::<prefabs::PrefabRegistry>()
            .init_resource::<grid::GridSettings>()
            .add_plugins(script_loader::ScriptLoaderPlugin)
            .init_resource::<GizmoDragState>()
            .init_resource::<sorting_layers::SortingLayers>()
            .insert_resource(game_systems_ui::GameSystemsUIState::new())
            .add_plugins(components::AdvancedComponentsPlugin)
            .add_plugins(persistence::PersistencePlugin)
            .add_plugins(animation::AnimationPlugin)
            .add_plugins(particles::ParticlePlugin)
            .add_plugins(audio::AudioPlugin)
            .add_plugins(game_ui::GameUIPlugin)
            .add_plugins(tilemap::TilemapPlugin)
            .add_plugins(terrain::TerrainPlugin)
            .add_plugins(scene_metadata::SceneMetadataPlugin)
            .add_plugins(culling::FrustumCullingPlugin)
            .add_plugins(model_loader::ModelLoaderPlugin)
            .add_plugins(spritesheet::SpritesheetPlugin)
            .add_plugins(tween::TweenPlugin)
            .add_plugins(skeleton::SkeletonPlugin)
            .add_plugins(export::ExportPlugin)
            .add_plugins(animator::AnimatorPlugin)
            .add_plugins(ui_editor::UIEditorPlugin)
            .add_plugins(sprite2d::Sprite2DPlugin)
            .add_plugins(physics2d::Physics2DPlugin)
            .register_asset_loader(loaders::ThreeDsLoader)
            .configure_sets(
                Update,
                EditorSet
                    .after(bevy_egui::EguiSet::InitContexts)
                    .run_if(in_state(crate::AppState::Editor)),
            )
            .add_systems(
                OnEnter(crate::AppState::Editor),
                (voxel_editor::setup_voxel_editor, grid::spawn_grid),
            )
            .add_systems(
                Update,
                (
                    ui::editor_ui_system.in_set(EditorSet),
                    camera::camera_controller.run_if(in_state(crate::AppState::Editor)),
                    camera::camera_settings_system.run_if(in_state(crate::AppState::Editor)),
                    camera::apply_texture_filtering_on_load
                        .run_if(in_state(crate::AppState::Editor)),
                    voxel_editor::voxel_interaction_system
                        .run_if(in_state(crate::AppState::Editor)),
                    voxel_editor::voxel_camera_system.run_if(in_state(crate::AppState::Editor)),
                    grid::update_grid.run_if(in_state(crate::AppState::Editor)),
                    tool_mode_keyboard_system.run_if(in_state(crate::AppState::Editor)),
                    pick_selection_sync_system.run_if(in_state(crate::AppState::Editor)),
                    // gizmo_mode_system.run_if(in_state(crate::AppState::Editor)),
                    custom_gizmo_system.run_if(in_state(crate::AppState::Editor)),
                    sprite_editor::sprite_editor_animation_system
                        .run_if(in_state(crate::AppState::Editor)),
                    sorting_layers::sorting_layer_editor_ui
                        .run_if(in_state(crate::AppState::Editor)),
                    // Game Systems UI windows
                    game_systems_ui::object_pooling_window
                        .run_if(in_state(crate::AppState::Editor)),
                    game_systems_ui::camera_effects_window
                        .run_if(in_state(crate::AppState::Editor)),
                    game_systems_ui::debug_drawing_window.run_if(in_state(crate::AppState::Editor)),
                    game_systems_ui::particle_effects_window
                        .run_if(in_state(crate::AppState::Editor)),
                ),
            );
    }
}

fn tool_mode_keyboard_system(
    key_input: Res<ButtonInput<KeyCode>>,
    mut editor_state: ResMut<EditorState>,
) {
    if key_input.just_pressed(KeyCode::KeyQ) {
        editor_state.tool_mode = ToolMode::Select;
    }
    if key_input.just_pressed(KeyCode::KeyW) {
        editor_state.tool_mode = ToolMode::Move;
    }
    if key_input.just_pressed(KeyCode::KeyE) {
        editor_state.tool_mode = ToolMode::Rotate;
    }
    if key_input.just_pressed(KeyCode::KeyR) {
        editor_state.tool_mode = ToolMode::Scale;
    }
    if key_input.just_pressed(KeyCode::KeyG) {
        editor_state.show_grid = !editor_state.show_grid;
    }
}

fn pick_selection_sync_system(
    mut editor_state: ResMut<EditorState>,
    query: Query<
        (Entity, &bevy_mod_picking::selection::PickSelection),
        Changed<bevy_mod_picking::selection::PickSelection>,
    >,
) {
    for (entity, selection) in query.iter() {
        if selection.is_selected {
            editor_state.selected_entity = Some(entity);
        }
    }
}

// pub fn gizmo_mode_system(mut gizmo_settings: ResMut<bevy_transform_gizmo::GizmoSettings>) {
//     gizmo_settings.enabled = false;
// }

#[derive(Resource, Default)]
pub struct GizmoDragState {
    pub dragging: bool,
    pub axis: Option<GizmoAxis>,
    pub hovered_axis: Option<GizmoAxis>,
    pub start_pos: Vec2,
    pub start_value: Vec3,
}

#[derive(Clone, Copy, PartialEq)]
pub enum GizmoAxis {
    X,
    Y,
    Z,
}

pub fn custom_gizmo_system(
    editor_state: Res<EditorState>,
    mut gizmos: Gizmos,
    mut query: Query<&mut Transform>,
    mode_2d_query: Query<&EditorMode2D>,
    sprite_query: Query<&Sprite>,
    mouse_button: Res<ButtonInput<MouseButton>>,
    windows: Query<&bevy::window::Window>,
    camera_query: Query<(&Camera, &GlobalTransform), With<camera::EditorCamera>>,
    mut drag_state: ResMut<GizmoDragState>,
) {
    let Some(entity) = editor_state.selected_entity else {
        return;
    };
    let Ok(mut transform) = query.get_mut(entity) else {
        return;
    };
    let pos = transform.translation;

    let is_2d = mode_2d_query.get(entity).is_ok();

    // Skip mismatched view/entity combinations
    match editor_state.active_view {
        EditorView::View3D if is_2d => return,
        EditorView::View2D if !is_2d => return,
        _ => {}
    }

    let Ok(window) = windows.get_single() else {
        return;
    };
    let Some(cursor_pos) = window.cursor_position() else {
        return;
    };
    let Ok((camera, camera_transform)) = camera_query.get_single() else {
        return;
    };

    let world_to_screen = |p: Vec3| camera.world_to_viewport(camera_transform, p);

    let dist_to_line = |s: Vec2, e: Vec2, c: Vec2| -> f32 {
        let l = e - s;
        let len = l.length();
        if len < 0.001 {
            return f32::MAX;
        }
        let t = ((c - s).dot(l) / (len * len)).clamp(0.0, 1.0);
        (c - (s + l * t)).length()
    };

    let red = Color::srgb(1.0, 0.2, 0.2);
    let green = Color::srgb(0.2, 1.0, 0.2);
    let blue = Color::srgb(0.2, 0.2, 1.0);
    let white = Color::srgb(1.0, 1.0, 1.0);

    match editor_state.tool_mode {
        ToolMode::Select => {
            let color = Color::srgb(0.2, 0.6, 1.0);
            if is_2d {
                let size = sprite_query
                    .get(entity)
                    .ok()
                    .and_then(|s| s.custom_size)
                    .unwrap_or(Vec2::new(100.0, 100.0));
                let h = size / 2.0;
                gizmos.line(
                    pos + Vec3::new(-h.x, -h.y, 0.0),
                    pos + Vec3::new(h.x, -h.y, 0.0),
                    color,
                );
                gizmos.line(
                    pos + Vec3::new(h.x, -h.y, 0.0),
                    pos + Vec3::new(h.x, h.y, 0.0),
                    color,
                );
                gizmos.line(
                    pos + Vec3::new(h.x, h.y, 0.0),
                    pos + Vec3::new(-h.x, h.y, 0.0),
                    color,
                );
                gizmos.line(
                    pos + Vec3::new(-h.x, h.y, 0.0),
                    pos + Vec3::new(-h.x, -h.y, 0.0),
                    color,
                );
            } else {
                gizmos.cuboid(
                    Transform::from_translation(pos).with_scale(Vec3::splat(1.2) * transform.scale),
                    color,
                );
            }
        }
        ToolMode::Move => {
            let len = if is_2d { 50.0 } else { 1.5 };
            let thresh = if is_2d { 30.0 } else { 20.0 };
            let sens = if is_2d { 1.0 } else { 0.01 };

            let x_end = pos + Vec3::X * len;
            let y_end = pos + Vec3::Y * len;
            let z_end = pos + Vec3::Z * len;

            let ps = world_to_screen(pos);
            let xs = world_to_screen(x_end);
            let ys = world_to_screen(y_end);
            let zs = world_to_screen(z_end);

            if !drag_state.dragging {
                drag_state.hovered_axis = None;
                let mut min = thresh;
                if let (Some(p), Some(x)) = (ps, xs) {
                    let d = dist_to_line(p, x, cursor_pos);
                    if d < min {
                        min = d;
                        drag_state.hovered_axis = Some(GizmoAxis::X);
                    }
                }
                if let (Some(p), Some(y)) = (ps, ys) {
                    let d = dist_to_line(p, y, cursor_pos);
                    if d < min {
                        min = d;
                        drag_state.hovered_axis = Some(GizmoAxis::Y);
                    }
                }
                if !is_2d {
                    if let (Some(p), Some(z)) = (ps, zs) {
                        let d = dist_to_line(p, z, cursor_pos);
                        if d < min {
                            drag_state.hovered_axis = Some(GizmoAxis::Z);
                        }
                    }
                }
            }

            gizmos.arrow(pos, x_end, red);
            gizmos.arrow(pos, y_end, green);
            if !is_2d {
                gizmos.arrow(pos, z_end, blue);
            }

            if drag_state.dragging {
                if let Some(axis) = drag_state.axis {
                    let delta = (cursor_pos - drag_state.start_pos) * sens;
                    let prog = match axis {
                        GizmoAxis::X => (0.5 + delta.x / (len * 2.0)).clamp(0.0, 1.0),
                        GizmoAxis::Y => (0.5 - delta.y / (len * 2.0)).clamp(0.0, 1.0),
                        GizmoAxis::Z => (0.5 - delta.x / (len * 2.0)).clamp(0.0, 1.0),
                    };
                    let prog_end = match axis {
                        GizmoAxis::X => pos + Vec3::X * len * prog,
                        GizmoAxis::Y => pos + Vec3::Y * len * prog,
                        GizmoAxis::Z => pos + Vec3::Z * len * prog,
                    };
                    gizmos.line(pos, prog_end, white);
                }
            }

            if mouse_button.just_pressed(MouseButton::Left) && !drag_state.dragging {
                if let Some(axis) = drag_state.hovered_axis {
                    drag_state.dragging = true;
                    drag_state.start_pos = cursor_pos;
                    drag_state.start_value = transform.translation;
                    drag_state.axis = Some(axis);
                }
            }

            if mouse_button.pressed(MouseButton::Left) && drag_state.dragging {
                let delta = (cursor_pos - drag_state.start_pos) * sens;
                match drag_state.axis {
                    Some(GizmoAxis::X) => {
                        transform.translation.x = drag_state.start_value.x + delta.x
                    }
                    Some(GizmoAxis::Y) => {
                        transform.translation.y = drag_state.start_value.y - delta.y
                    }
                    Some(GizmoAxis::Z) => {
                        transform.translation.z = drag_state.start_value.z - delta.x
                    }
                    None => {}
                }
            }

            if mouse_button.just_released(MouseButton::Left) {
                drag_state.dragging = false;
                drag_state.axis = None;
            }
        }
        ToolMode::Rotate => {
            let radius = if is_2d { 40.0 } else { 1.2 };
            let thresh = if is_2d { 40.0 } else { 50.0 };
            let sens = if is_2d { 0.02 } else { 0.01 };

            // For 2D, only show Z rotation circle
            if is_2d {
                gizmos.circle(pos, Dir3::Z, radius, blue);
            } else {
                gizmos.circle(pos, Dir3::X, radius, red);
                gizmos.circle(pos, Dir3::Y, radius, green);
                gizmos.circle(pos, Dir3::Z, radius, blue);
            }

            let sample_circle = |normal: Vec3| -> Vec<Option<Vec2>> {
                (0..8)
                    .map(|i| {
                        let angle = (i as f32) * std::f32::consts::PI * 2.0 / 8.0;
                        let point = if normal == Vec3::X {
                            pos + Vec3::new(0.0, radius * angle.cos(), radius * angle.sin())
                        } else if normal == Vec3::Y {
                            pos + Vec3::new(radius * angle.cos(), 0.0, radius * angle.sin())
                        } else {
                            pos + Vec3::new(radius * angle.cos(), radius * angle.sin(), 0.0)
                        };
                        world_to_screen(point)
                    })
                    .collect()
            };

            let min_dist = |pts: &[Option<Vec2>]| {
                pts.iter()
                    .filter_map(|p| p.map(|pt| (cursor_pos - pt).length()))
                    .fold(f32::MAX, f32::min)
            };

            if !drag_state.dragging {
                drag_state.hovered_axis = None;
                if is_2d {
                    let z_pts = sample_circle(Vec3::Z);
                    if min_dist(&z_pts) < thresh {
                        drag_state.hovered_axis = Some(GizmoAxis::Z);
                    }
                } else {
                    let x_pts = sample_circle(Vec3::X);
                    let y_pts = sample_circle(Vec3::Y);
                    let z_pts = sample_circle(Vec3::Z);
                    let xd = min_dist(&x_pts);
                    let yd = min_dist(&y_pts);
                    let zd = min_dist(&z_pts);
                    let best = xd.min(yd).min(zd);
                    if best < thresh {
                        if best == xd {
                            drag_state.hovered_axis = Some(GizmoAxis::X);
                        } else if best == yd {
                            drag_state.hovered_axis = Some(GizmoAxis::Y);
                        } else {
                            drag_state.hovered_axis = Some(GizmoAxis::Z);
                        }
                    }
                }
            }

            if drag_state.dragging {
                if let Some(axis) = drag_state.axis {
                    let delta = (cursor_pos - drag_state.start_pos) * sens;
                    let rot = match axis {
                        GizmoAxis::X => delta.y,
                        GizmoAxis::Y => delta.x,
                        GizmoAxis::Z => delta.x,
                    };
                    let arc = rot.clamp(-std::f32::consts::PI, std::f32::consts::PI);
                    for i in 0..16 {
                        let t0 = (i as f32) / 16.0 * arc;
                        let t1 = ((i + 1) as f32) / 16.0 * arc;
                        let (p0, p1) = match axis {
                            GizmoAxis::X => (
                                pos + Vec3::new(0.0, radius * t0.cos(), radius * t0.sin()),
                                pos + Vec3::new(0.0, radius * t1.cos(), radius * t1.sin()),
                            ),
                            GizmoAxis::Y => (
                                pos + Vec3::new(radius * t0.cos(), 0.0, radius * t0.sin()),
                                pos + Vec3::new(radius * t1.cos(), 0.0, radius * t1.sin()),
                            ),
                            GizmoAxis::Z => (
                                pos + Vec3::new(radius * t0.cos(), radius * t0.sin(), 0.0),
                                pos + Vec3::new(radius * t1.cos(), radius * t1.sin(), 0.0),
                            ),
                        };
                        gizmos.line(p0, p1, white);
                    }
                }
            }

            if mouse_button.just_pressed(MouseButton::Left) && !drag_state.dragging {
                if let Some(axis) = drag_state.hovered_axis {
                    drag_state.dragging = true;
                    drag_state.start_pos = cursor_pos;
                    let euler = transform.rotation.to_euler(EulerRot::XYZ);
                    drag_state.start_value = Vec3::new(euler.0, euler.1, euler.2);
                    drag_state.axis = Some(axis);
                }
            }

            if mouse_button.pressed(MouseButton::Left) && drag_state.dragging {
                let delta = (cursor_pos - drag_state.start_pos) * sens;
                match drag_state.axis {
                    Some(GizmoAxis::X) => {
                        transform.rotation = Quat::from_euler(
                            EulerRot::XYZ,
                            drag_state.start_value.x + delta.y,
                            drag_state.start_value.y,
                            drag_state.start_value.z,
                        )
                    }
                    Some(GizmoAxis::Y) => {
                        transform.rotation = Quat::from_euler(
                            EulerRot::XYZ,
                            drag_state.start_value.x,
                            drag_state.start_value.y + delta.x,
                            drag_state.start_value.z,
                        )
                    }
                    Some(GizmoAxis::Z) => {
                        transform.rotation = Quat::from_euler(
                            EulerRot::XYZ,
                            drag_state.start_value.x,
                            drag_state.start_value.y,
                            drag_state.start_value.z + delta.x,
                        )
                    }
                    None => {}
                }
            }

            if mouse_button.just_released(MouseButton::Left) {
                drag_state.dragging = false;
                drag_state.axis = None;
            }
        }
        ToolMode::Scale => {
            let len = if is_2d { 40.0 } else { 1.2 };
            let handle = if is_2d { 8.0 } else { 0.15 };
            let thresh = if is_2d { 30.0 } else { 20.0 };
            let sens = if is_2d { 0.01 } else { 0.01 };

            let x_end = pos + Vec3::X * len;
            let y_end = pos + Vec3::Y * len;
            let z_end = pos + Vec3::Z * len;

            let ps = world_to_screen(pos);
            let xs = world_to_screen(x_end);
            let ys = world_to_screen(y_end);
            let zs = world_to_screen(z_end);

            if !drag_state.dragging {
                drag_state.hovered_axis = None;
                let mut min = thresh;
                if let (Some(p), Some(x)) = (ps, xs) {
                    let d = dist_to_line(p, x, cursor_pos);
                    if d < min {
                        min = d;
                        drag_state.hovered_axis = Some(GizmoAxis::X);
                    }
                }
                if let (Some(p), Some(y)) = (ps, ys) {
                    let d = dist_to_line(p, y, cursor_pos);
                    if d < min {
                        min = d;
                        drag_state.hovered_axis = Some(GizmoAxis::Y);
                    }
                }
                if !is_2d {
                    if let (Some(p), Some(z)) = (ps, zs) {
                        let d = dist_to_line(p, z, cursor_pos);
                        if d < min {
                            drag_state.hovered_axis = Some(GizmoAxis::Z);
                        }
                    }
                }
            }

            gizmos.line(pos, x_end, red);
            gizmos.line(pos, y_end, green);
            gizmos.cuboid(
                Transform::from_translation(x_end).with_scale(Vec3::splat(handle)),
                red,
            );
            gizmos.cuboid(
                Transform::from_translation(y_end).with_scale(Vec3::splat(handle)),
                green,
            );
            if !is_2d {
                gizmos.line(pos, z_end, blue);
                gizmos.cuboid(
                    Transform::from_translation(z_end).with_scale(Vec3::splat(handle)),
                    blue,
                );
            }

            if mouse_button.just_pressed(MouseButton::Left) && !drag_state.dragging {
                if let Some(axis) = drag_state.hovered_axis {
                    drag_state.dragging = true;
                    drag_state.start_pos = cursor_pos;
                    drag_state.start_value = transform.scale;
                    drag_state.axis = Some(axis);
                }
            }

            if mouse_button.pressed(MouseButton::Left) && drag_state.dragging {
                let delta = (cursor_pos - drag_state.start_pos) * sens;
                match drag_state.axis {
                    Some(GizmoAxis::X) => {
                        transform.scale.x = (drag_state.start_value.x + delta.x).max(0.1)
                    }
                    Some(GizmoAxis::Y) => {
                        transform.scale.y = (drag_state.start_value.y - delta.y).max(0.1)
                    }
                    Some(GizmoAxis::Z) => {
                        transform.scale.z = (drag_state.start_value.z - delta.x).max(0.1)
                    }
                    None => {}
                }
            }

            if mouse_button.just_released(MouseButton::Left) {
                drag_state.dragging = false;
                drag_state.axis = None;
            }
        }
    }
}

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct EditorSet;

#[derive(Resource)]
pub struct EditorState {
    pub selected_entity: Option<Entity>,
    pub show_nodes: bool,
    pub active_view: EditorView,
    pub active_bottom_tab: BottomTab,
    pub focus_request: Option<Entity>,
    pub editing_script_for: Option<Entity>,
    pub renaming_entity: Option<Entity>,
    pub rename_buffer: String,
    pub prefab_spawn_request: Option<(String, Vec3)>,
    pub show_prefab_creation_modal: bool,
    pub prefab_creation_name: String,
    pub prefab_creation_path: String,
    pub prefab_creation_desc: String,
    pub current_assets_path: std::path::PathBuf,
    pub selected_asset: Option<std::path::PathBuf>,
    pub renaming_asset: Option<std::path::PathBuf>,
    pub asset_rename_buffer: String,
    pub show_new_folder_modal: bool,
    pub new_folder_name: String,
    pub asset_search_query: String,
    pub project_root: std::path::PathBuf,
    pub tool_mode: ToolMode,
    pub show_grid: bool,
    pub dragged_entity: Option<Entity>,
    pub inspector_tab: InspectorTab,
    pub preview_scene_handle: Option<Handle<Scene>>,
    pub preview_scene_path: Option<String>,
    pub show_camera_settings: bool,
    pub show_sorting_layer_editor: bool,
    pub clipboard_transform: Option<Transform>,
}

impl Default for EditorState {
    fn default() -> Self {
        Self {
            selected_entity: None,
            show_nodes: false,
            active_view: EditorView::View3D,
            active_bottom_tab: BottomTab::Assets,
            focus_request: None,
            project_root: std::path::PathBuf::from("."),
            editing_script_for: None,
            renaming_entity: None,
            rename_buffer: String::new(),
            prefab_spawn_request: None,
            show_prefab_creation_modal: false,
            prefab_creation_name: String::new(),
            prefab_creation_path: String::new(),
            prefab_creation_desc: String::new(),
            current_assets_path: std::path::PathBuf::from("assets"),
            selected_asset: None,
            renaming_asset: None,
            asset_rename_buffer: String::new(),
            show_new_folder_modal: false,
            new_folder_name: String::new(),
            asset_search_query: String::new(),
            tool_mode: ToolMode::Select,
            show_grid: true,
            dragged_entity: None,
            inspector_tab: InspectorTab::Inspector,
            preview_scene_handle: None,
            preview_scene_path: None,
            show_camera_settings: false,
            show_sorting_layer_editor: false,
            clipboard_transform: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InspectorTab {
    #[default]
    Inspector,
    Terrain,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditorView {
    View2D,
    View3D,
    UI,
    Script,
    Animator,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BottomTab {
    Assets,
    Console,
    Animation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToolMode {
    #[default]
    Select,
    Move,
    Rotate,
    Scale,
}

#[derive(Resource, Default)]
pub struct GameControl {
    pub state: GameState,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum GameState {
    #[default]
    Stopped,
    Running,
    Paused,
}

#[derive(Component, Default, Clone)]
pub struct EntityScript {
    pub script_id: Option<usize>,
    pub enabled: bool,
}

#[derive(Component)]
pub struct EditorMode3D;

#[derive(Component)]
pub struct EditorMode2D;

#[derive(Resource, Default)]
pub struct ScriptRegistry {
    pub scripts: Vec<ScriptAsset>,
    pub next_id: usize,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ScriptType {
    Visual,
    Python,
}

#[derive(Clone)]
pub struct ScriptAsset {
    pub id: usize,
    pub name: String,
    pub script_type: ScriptType,
    pub graph: nodes::NodeGraph,
    pub python_code: String,
    pub file_path: Option<String>,
    /// Show Python documentation modal
    pub show_docs_modal: bool,
    /// Search filter for documentation
    pub docs_search: String,
}

impl ScriptRegistry {
    pub fn create_script(&mut self, name: &str, script_type: ScriptType) -> usize {
        let id = self.next_id;
        self.scripts.push(ScriptAsset {
            id,
            name: name.to_string(),
            script_type,
            graph: nodes::NodeGraph::default(),
            python_code: String::new(),
            file_path: None,
            show_docs_modal: false,
            docs_search: String::new(),
        });
        self.next_id += 1;
        id
    }
    pub fn get_script(&self, id: usize) -> Option<&ScriptAsset> {
        self.scripts.iter().find(|s| s.id == id)
    }
    pub fn get_script_mut(&mut self, id: usize) -> Option<&mut ScriptAsset> {
        self.scripts.iter_mut().find(|s| s.id == id)
    }
    pub fn find_by_name(&self, name: &str) -> Option<usize> {
        self.scripts.iter().find(|s| s.name == name).map(|s| s.id)
    }
}
