// Advanced Components Module - Unity-style components for 2D and 3D
// Similar to Unity's component system

use bevy::prelude::*;
use bevy_egui::egui;
use serde::{Deserialize, Serialize};

// ============================================================================
// PHYSICS 2D - COLLIDERS
// ============================================================================

/// Circle Collider for 2D physics
#[derive(Component, Clone, Debug, Serialize, Deserialize, Reflect)]
#[reflect(Component)]
pub struct CircleCollider2D {
    pub radius: f32,
    pub offset: Vec2,
    pub is_trigger: bool,
    pub physics_material: PhysicsMaterial2D,
}

impl Default for CircleCollider2D {
    fn default() -> Self {
        Self {
            radius: 0.5,
            offset: Vec2::ZERO,
            is_trigger: false,
            physics_material: PhysicsMaterial2D::default(),
        }
    }
}

/// Polygon Collider for 2D physics
#[derive(Component, Clone, Debug, Serialize, Deserialize, Reflect)]
#[reflect(Component)]
pub struct PolygonCollider2D {
    pub points: Vec<Vec2>,
    pub offset: Vec2,
    pub is_trigger: bool,
    pub physics_material: PhysicsMaterial2D,
}

impl Default for PolygonCollider2D {
    fn default() -> Self {
        // Default to a simple triangle
        Self {
            points: vec![
                Vec2::new(0.0, 0.5),
                Vec2::new(-0.5, -0.5),
                Vec2::new(0.5, -0.5),
            ],
            offset: Vec2::ZERO,
            is_trigger: false,
            physics_material: PhysicsMaterial2D::default(),
        }
    }
}

/// Edge Collider for 2D physics (lines/chains)
#[derive(Component, Clone, Debug, Serialize, Deserialize, Reflect)]
#[reflect(Component)]
pub struct EdgeCollider2D {
    pub points: Vec<Vec2>,
    pub offset: Vec2,
    pub is_trigger: bool,
}

impl Default for EdgeCollider2D {
    fn default() -> Self {
        Self {
            points: vec![Vec2::new(-1.0, 0.0), Vec2::new(1.0, 0.0)],
            offset: Vec2::ZERO,
            is_trigger: false,
        }
    }
}

/// Physics Material for 2D colliders
#[derive(Clone, Debug, Serialize, Deserialize, Reflect, Default)]
pub struct PhysicsMaterial2D {
    pub friction: f32,
    pub bounciness: f32,
}

// ============================================================================
// PHYSICS 2D - EFFECTORS
// ============================================================================

/// Platform Effector - One-way platforms
#[derive(Component, Clone, Debug, Serialize, Deserialize, Reflect)]
#[reflect(Component)]
pub struct PlatformEffector2D {
    pub use_one_way: bool,
    pub use_one_way_grouping: bool,
    pub surface_arc: f32, // Degrees for one-way surface
    pub side_arc: f32,    // Side friction arc
    pub rotational_offset: f32,
}

impl Default for PlatformEffector2D {
    fn default() -> Self {
        Self {
            use_one_way: true,
            use_one_way_grouping: false,
            surface_arc: 180.0,
            side_arc: 0.0,
            rotational_offset: 0.0,
        }
    }
}

/// Area Effector - Apply forces in an area (wind, water current)
#[derive(Component, Clone, Debug, Serialize, Deserialize, Reflect)]
#[reflect(Component)]
pub struct AreaEffector2D {
    pub force_direction: Vec2,
    pub force_magnitude: f32,
    pub force_variation: f32,
    pub drag: f32,
    pub angular_drag: f32,
    pub use_global_angle: bool,
}

impl Default for AreaEffector2D {
    fn default() -> Self {
        Self {
            force_direction: Vec2::new(1.0, 0.0),
            force_magnitude: 10.0,
            force_variation: 0.0,
            drag: 0.0,
            angular_drag: 0.0,
            use_global_angle: true,
        }
    }
}

/// Point Effector - Attract/repel from a point
#[derive(Component, Clone, Debug, Serialize, Deserialize, Reflect)]
#[reflect(Component)]
pub struct PointEffector2D {
    pub force_magnitude: f32,
    pub force_variation: f32,
    pub distance_scale: f32,
    pub drag: f32,
    pub angular_drag: f32,
    /// Negative = attract, Positive = repel
    pub force_mode: PointEffectorMode,
}

#[derive(Clone, Debug, Serialize, Deserialize, Reflect, Default, PartialEq)]
pub enum PointEffectorMode {
    #[default]
    Attract,
    Repel,
}

impl Default for PointEffector2D {
    fn default() -> Self {
        Self {
            force_magnitude: 10.0,
            force_variation: 0.0,
            distance_scale: 1.0,
            drag: 0.0,
            angular_drag: 0.0,
            force_mode: PointEffectorMode::Attract,
        }
    }
}

// ============================================================================
// PHYSICS 2D - JOINTS
// ============================================================================

/// Hinge Joint 2D - Rotate around a point
#[derive(Component, Clone, Debug, Serialize, Deserialize, Reflect)]
#[reflect(Component)]
pub struct HingeJoint2D {
    pub connected_body: Option<Entity>,
    pub anchor: Vec2,
    pub connected_anchor: Vec2,
    pub use_motor: bool,
    pub motor_speed: f32,
    pub max_motor_torque: f32,
    pub use_limits: bool,
    pub lower_angle: f32,
    pub upper_angle: f32,
    pub break_force: f32,
    pub break_torque: f32,
}

impl Default for HingeJoint2D {
    fn default() -> Self {
        Self {
            connected_body: None,
            anchor: Vec2::ZERO,
            connected_anchor: Vec2::ZERO,
            use_motor: false,
            motor_speed: 0.0,
            max_motor_torque: 10000.0,
            use_limits: false,
            lower_angle: 0.0,
            upper_angle: 360.0,
            break_force: f32::INFINITY,
            break_torque: f32::INFINITY,
        }
    }
}

/// Spring Joint 2D - Connect with a spring
#[derive(Component, Clone, Debug, Serialize, Deserialize, Reflect)]
#[reflect(Component)]
pub struct SpringJoint2D {
    pub connected_body: Option<Entity>,
    pub anchor: Vec2,
    pub connected_anchor: Vec2,
    pub auto_configure_distance: bool,
    pub distance: f32,
    pub damping_ratio: f32,
    pub frequency: f32,
    pub break_force: f32,
}

impl Default for SpringJoint2D {
    fn default() -> Self {
        Self {
            connected_body: None,
            anchor: Vec2::ZERO,
            connected_anchor: Vec2::ZERO,
            auto_configure_distance: true,
            distance: 1.0,
            damping_ratio: 0.0,
            frequency: 1.0,
            break_force: f32::INFINITY,
        }
    }
}

/// Distance Joint 2D - Fixed distance constraint
#[derive(Component, Clone, Debug, Serialize, Deserialize, Reflect)]
#[reflect(Component)]
pub struct DistanceJoint2D {
    pub connected_body: Option<Entity>,
    pub anchor: Vec2,
    pub connected_anchor: Vec2,
    pub auto_configure_distance: bool,
    pub distance: f32,
    pub max_distance_only: bool,
    pub break_force: f32,
}

impl Default for DistanceJoint2D {
    fn default() -> Self {
        Self {
            connected_body: None,
            anchor: Vec2::ZERO,
            connected_anchor: Vec2::ZERO,
            auto_configure_distance: true,
            distance: 1.0,
            max_distance_only: false,
            break_force: f32::INFINITY,
        }
    }
}

// ============================================================================
// PHYSICS 3D - COLLIDERS
// ============================================================================

/// Sphere Collider for 3D physics
#[derive(Component, Clone, Debug, Serialize, Deserialize, Reflect)]
#[reflect(Component)]
pub struct SphereCollider {
    pub radius: f32,
    pub center: Vec3,
    pub is_trigger: bool,
    pub physics_material: PhysicsMaterial3D,
}

impl Default for SphereCollider {
    fn default() -> Self {
        Self {
            radius: 0.5,
            center: Vec3::ZERO,
            is_trigger: false,
            physics_material: PhysicsMaterial3D::default(),
        }
    }
}

/// Capsule Collider for 3D physics
#[derive(Component, Clone, Debug, Serialize, Deserialize, Reflect)]
#[reflect(Component)]
pub struct CapsuleCollider {
    pub radius: f32,
    pub height: f32,
    pub center: Vec3,
    pub direction: CapsuleDirection,
    pub is_trigger: bool,
    pub physics_material: PhysicsMaterial3D,
}

#[derive(Clone, Debug, Serialize, Deserialize, Reflect, Default, PartialEq)]
pub enum CapsuleDirection {
    XAxis,
    #[default]
    YAxis,
    ZAxis,
}

impl Default for CapsuleCollider {
    fn default() -> Self {
        Self {
            radius: 0.5,
            height: 2.0,
            center: Vec3::ZERO,
            direction: CapsuleDirection::YAxis,
            is_trigger: false,
            physics_material: PhysicsMaterial3D::default(),
        }
    }
}

/// Mesh Collider for 3D physics
#[derive(Component, Clone, Debug, Serialize, Deserialize, Reflect)]
#[reflect(Component)]
pub struct MeshCollider {
    pub convex: bool,
    pub is_trigger: bool,
    pub physics_material: PhysicsMaterial3D,
}

impl Default for MeshCollider {
    fn default() -> Self {
        Self {
            convex: true,
            is_trigger: false,
            physics_material: PhysicsMaterial3D::default(),
        }
    }
}

/// Physics Material for 3D colliders
#[derive(Clone, Debug, Serialize, Deserialize, Reflect)]
pub struct PhysicsMaterial3D {
    pub dynamic_friction: f32,
    pub static_friction: f32,
    pub bounciness: f32,
    pub friction_combine: PhysicsCombineMode,
    pub bounce_combine: PhysicsCombineMode,
}

#[derive(Clone, Debug, Serialize, Deserialize, Reflect, Default, PartialEq)]
pub enum PhysicsCombineMode {
    #[default]
    Average,
    Minimum,
    Maximum,
    Multiply,
}

impl Default for PhysicsMaterial3D {
    fn default() -> Self {
        Self {
            dynamic_friction: 0.6,
            static_friction: 0.6,
            bounciness: 0.0,
            friction_combine: PhysicsCombineMode::Average,
            bounce_combine: PhysicsCombineMode::Average,
        }
    }
}

// ============================================================================
// PHYSICS 3D - CHARACTER CONTROLLER
// ============================================================================

/// Character Controller - For smooth character movement
#[derive(Component, Clone, Debug, Serialize, Deserialize, Reflect)]
#[reflect(Component)]
pub struct CharacterController {
    pub height: f32,
    pub radius: f32,
    pub center: Vec3,
    pub slope_limit: f32,
    pub step_offset: f32,
    pub skin_width: f32,
    pub min_move_distance: f32,
    // Runtime state
    #[reflect(ignore)]
    pub is_grounded: bool,
    #[reflect(ignore)]
    pub velocity: Vec3,
}

impl Default for CharacterController {
    fn default() -> Self {
        Self {
            height: 2.0,
            radius: 0.5,
            center: Vec3::new(0.0, 1.0, 0.0),
            slope_limit: 45.0,
            step_offset: 0.3,
            skin_width: 0.08,
            min_move_distance: 0.001,
            is_grounded: false,
            velocity: Vec3::ZERO,
        }
    }
}

// ============================================================================
// PHYSICS 3D - JOINTS
// ============================================================================

/// Hinge Joint 3D - Rotate around an axis
#[derive(Component, Clone, Debug, Serialize, Deserialize, Reflect)]
#[reflect(Component)]
pub struct HingeJoint {
    pub connected_body: Option<Entity>,
    pub anchor: Vec3,
    pub axis: Vec3,
    pub use_motor: bool,
    pub motor_velocity: f32,
    pub motor_force: f32,
    pub use_limits: bool,
    pub min_angle: f32,
    pub max_angle: f32,
    pub break_force: f32,
    pub break_torque: f32,
}

impl Default for HingeJoint {
    fn default() -> Self {
        Self {
            connected_body: None,
            anchor: Vec3::ZERO,
            axis: Vec3::X,
            use_motor: false,
            motor_velocity: 0.0,
            motor_force: 10000.0,
            use_limits: false,
            min_angle: 0.0,
            max_angle: 360.0,
            break_force: f32::INFINITY,
            break_torque: f32::INFINITY,
        }
    }
}

/// Spring Joint 3D - Connect with a spring
#[derive(Component, Clone, Debug, Serialize, Deserialize, Reflect)]
#[reflect(Component)]
pub struct SpringJoint {
    pub connected_body: Option<Entity>,
    pub anchor: Vec3,
    pub connected_anchor: Vec3,
    pub spring: f32,
    pub damper: f32,
    pub min_distance: f32,
    pub max_distance: f32,
    pub tolerance: f32,
    pub break_force: f32,
    pub break_torque: f32,
}

impl Default for SpringJoint {
    fn default() -> Self {
        Self {
            connected_body: None,
            anchor: Vec3::ZERO,
            connected_anchor: Vec3::ZERO,
            spring: 10.0,
            damper: 0.2,
            min_distance: 0.0,
            max_distance: 0.0,
            tolerance: 0.025,
            break_force: f32::INFINITY,
            break_torque: f32::INFINITY,
        }
    }
}

/// Fixed Joint 3D - Rigidly connect two bodies
#[derive(Component, Clone, Debug, Serialize, Deserialize, Reflect)]
#[reflect(Component)]
pub struct FixedJoint {
    pub connected_body: Option<Entity>,
    pub break_force: f32,
    pub break_torque: f32,
}

impl Default for FixedJoint {
    fn default() -> Self {
        Self {
            connected_body: None,
            break_force: f32::INFINITY,
            break_torque: f32::INFINITY,
        }
    }
}

// ============================================================================
// RENDERING - TRAIL RENDERER
// ============================================================================

/// Trail Renderer - Creates a trail behind moving objects
#[derive(Component, Clone, Debug, Serialize, Deserialize, Reflect)]
#[reflect(Component)]
pub struct TrailRenderer {
    pub time: f32, // How long the trail lasts
    pub start_width: f32,
    pub end_width: f32,
    pub start_color: Color,
    pub end_color: Color,
    pub min_vertex_distance: f32,
    pub emitting: bool,
    // Runtime data
    #[reflect(ignore)]
    pub positions: Vec<(Vec3, f32)>, // (position, time_created)
}

impl Default for TrailRenderer {
    fn default() -> Self {
        Self {
            time: 2.0,
            start_width: 0.5,
            end_width: 0.0,
            start_color: Color::WHITE,
            end_color: Color::srgba(1.0, 1.0, 1.0, 0.0),
            min_vertex_distance: 0.1,
            emitting: true,
            positions: Vec::new(),
        }
    }
}

/// Trail Renderer 2D - 2D version
#[derive(Component, Clone, Debug, Serialize, Deserialize, Reflect)]
#[reflect(Component)]
pub struct TrailRenderer2D {
    pub time: f32,
    pub start_width: f32,
    pub end_width: f32,
    pub start_color: Color,
    pub end_color: Color,
    pub min_vertex_distance: f32,
    pub emitting: bool,
    pub sorting_layer: i32,
    #[reflect(ignore)]
    pub positions: Vec<(Vec2, f32)>,
}

impl Default for TrailRenderer2D {
    fn default() -> Self {
        Self {
            time: 2.0,
            start_width: 0.5,
            end_width: 0.0,
            start_color: Color::WHITE,
            end_color: Color::srgba(1.0, 1.0, 1.0, 0.0),
            min_vertex_distance: 0.1,
            emitting: true,
            sorting_layer: 0,
            positions: Vec::new(),
        }
    }
}

// ============================================================================
// RENDERING - LINE RENDERER
// ============================================================================

/// Line Renderer - Draw lines in 3D
#[derive(Component, Clone, Debug, Serialize, Deserialize, Reflect)]
#[reflect(Component)]
pub struct LineRenderer {
    pub positions: Vec<Vec3>,
    pub start_width: f32,
    pub end_width: f32,
    pub start_color: Color,
    pub end_color: Color,
    pub use_world_space: bool,
    pub loop_line: bool,
}

impl Default for LineRenderer {
    fn default() -> Self {
        Self {
            positions: vec![Vec3::ZERO, Vec3::new(1.0, 0.0, 0.0)],
            start_width: 0.1,
            end_width: 0.1,
            start_color: Color::WHITE,
            end_color: Color::WHITE,
            use_world_space: true,
            loop_line: false,
        }
    }
}

/// Line Renderer 2D - Draw lines in 2D
#[derive(Component, Clone, Debug, Serialize, Deserialize, Reflect)]
#[reflect(Component)]
pub struct LineRenderer2D {
    pub positions: Vec<Vec2>,
    pub start_width: f32,
    pub end_width: f32,
    pub start_color: Color,
    pub end_color: Color,
    pub use_world_space: bool,
    pub loop_line: bool,
    pub sorting_layer: i32,
}

impl Default for LineRenderer2D {
    fn default() -> Self {
        Self {
            positions: vec![Vec2::ZERO, Vec2::new(1.0, 0.0)],
            start_width: 0.1,
            end_width: 0.1,
            start_color: Color::WHITE,
            end_color: Color::WHITE,
            use_world_space: true,
            loop_line: false,
            sorting_layer: 0,
        }
    }
}

// ============================================================================
// RENDERING - LIGHTS
// ============================================================================

/// Spot Light component
#[derive(Component, Clone, Debug, Serialize, Deserialize, Reflect)]
#[reflect(Component)]
pub struct SpotLightComponent {
    pub color: Color,
    pub intensity: f32,
    pub range: f32,
    pub inner_angle: f32, // degrees
    pub outer_angle: f32, // degrees
    pub shadows_enabled: bool,
}

impl Default for SpotLightComponent {
    fn default() -> Self {
        Self {
            color: Color::WHITE,
            intensity: 800.0,
            range: 10.0,
            inner_angle: 15.0,
            outer_angle: 45.0,
            shadows_enabled: true,
        }
    }
}

/// Directional Light component
#[derive(Component, Clone, Debug, Serialize, Deserialize, Reflect)]
#[reflect(Component)]
pub struct DirectionalLightComponent {
    pub color: Color,
    pub intensity: f32,
    pub shadows_enabled: bool,
    pub shadow_depth_bias: f32,
    pub shadow_normal_bias: f32,
}

impl Default for DirectionalLightComponent {
    fn default() -> Self {
        Self {
            color: Color::WHITE,
            intensity: 100000.0,
            shadows_enabled: true,
            shadow_depth_bias: 0.02,
            shadow_normal_bias: 1.8,
        }
    }
}

// ============================================================================
// CAMERA EFFECTS
// ============================================================================

/// Camera Shake component
#[derive(Component, Clone, Debug, Serialize, Deserialize, Reflect)]
#[reflect(Component)]
pub struct CameraShake {
    pub intensity: f32,
    pub frequency: f32,
    pub decay: f32,
    pub is_shaking: bool,
    #[reflect(ignore)]
    pub shake_timer: f32,
    #[reflect(ignore)]
    pub current_offset: Vec3,
}

impl Default for CameraShake {
    fn default() -> Self {
        Self {
            intensity: 0.5,
            frequency: 25.0,
            decay: 2.0,
            is_shaking: false,
            shake_timer: 0.0,
            current_offset: Vec3::ZERO,
        }
    }
}

/// Camera Zoom component
#[derive(Component, Clone, Debug, Serialize, Deserialize, Reflect)]
#[reflect(Component)]
pub struct CameraZoom {
    pub target_zoom: f32,
    pub zoom_speed: f32,
    pub min_zoom: f32,
    pub max_zoom: f32,
    #[reflect(ignore)]
    pub current_zoom: f32,
}

impl Default for CameraZoom {
    fn default() -> Self {
        Self {
            target_zoom: 1.0,
            zoom_speed: 5.0,
            min_zoom: 0.5,
            max_zoom: 3.0,
            current_zoom: 1.0,
        }
    }
}

// ============================================================================
// AUDIO
// ============================================================================

/// Audio Source component
#[derive(Component, Clone, Debug, Serialize, Deserialize, Reflect)]
#[reflect(Component)]
pub struct AudioSourceComponent {
    pub audio_clip: String, // Path to audio file
    pub volume: f32,
    pub pitch: f32,
    pub loop_audio: bool,
    pub play_on_awake: bool,
    pub spatial_blend: f32, // 0 = 2D, 1 = 3D
    pub min_distance: f32,
    pub max_distance: f32,
    #[reflect(ignore)]
    pub is_playing: bool,
}

impl Default for AudioSourceComponent {
    fn default() -> Self {
        Self {
            audio_clip: String::new(),
            volume: 1.0,
            pitch: 1.0,
            loop_audio: false,
            play_on_awake: false,
            spatial_blend: 0.0,
            min_distance: 1.0,
            max_distance: 500.0,
            is_playing: false,
        }
    }
}

/// Audio Listener component
#[derive(Component, Clone, Debug, Default, Serialize, Deserialize, Reflect)]
#[reflect(Component)]
pub struct AudioListener;

// ============================================================================
// PLUGIN
// ============================================================================

pub struct AdvancedComponentsPlugin;

impl Plugin for AdvancedComponentsPlugin {
    fn build(&self, app: &mut App) {
        app
            // Register 2D components
            .register_type::<CircleCollider2D>()
            .register_type::<PolygonCollider2D>()
            .register_type::<EdgeCollider2D>()
            .register_type::<PlatformEffector2D>()
            .register_type::<AreaEffector2D>()
            .register_type::<PointEffector2D>()
            .register_type::<HingeJoint2D>()
            .register_type::<SpringJoint2D>()
            .register_type::<DistanceJoint2D>()
            .register_type::<TrailRenderer2D>()
            .register_type::<LineRenderer2D>()
            // Register 3D components
            .register_type::<SphereCollider>()
            .register_type::<CapsuleCollider>()
            .register_type::<MeshCollider>()
            .register_type::<CharacterController>()
            .register_type::<HingeJoint>()
            .register_type::<SpringJoint>()
            .register_type::<FixedJoint>()
            .register_type::<TrailRenderer>()
            .register_type::<LineRenderer>()
            .register_type::<SpotLightComponent>()
            .register_type::<DirectionalLightComponent>()
            // Register universal components
            .register_type::<CameraShake>()
            .register_type::<CameraZoom>()
            .register_type::<AudioSourceComponent>()
            .register_type::<AudioListener>()
            // Add systems
            .add_systems(
                Update,
                (
                    trail_renderer_system,
                    trail_renderer_2d_system,
                    camera_shake_system,
                ),
            );
    }
}

use bevy::ecs::system::SystemState;

/// Exclusive system that draws advanced component inspectors using World access
/// Uses egui::Area positioned inside the Inspector panel area
fn advanced_components_inspector_exclusive_system(world: &mut World) {
    // Get editor state to find selected entity
    let selected_entity = {
        let Some(editor_state) = world.get_resource::<super::EditorState>() else {
            return;
        };
        editor_state.selected_entity
    };
    let Some(selected) = selected_entity else {
        return;
    };

    // Check if any advanced components exist on the entity
    let has_colliders = world.get::<CircleCollider2D>(selected).is_some()
        || world.get::<PolygonCollider2D>(selected).is_some()
        || world.get::<EdgeCollider2D>(selected).is_some()
        || world.get::<SphereCollider>(selected).is_some()
        || world.get::<CapsuleCollider>(selected).is_some()
        || world.get::<MeshCollider>(selected).is_some();

    let has_physics = world.get::<CharacterController>(selected).is_some()
        || world.get::<HingeJoint2D>(selected).is_some()
        || world.get::<SpringJoint2D>(selected).is_some()
        || world.get::<DistanceJoint2D>(selected).is_some()
        || world.get::<PlatformEffector2D>(selected).is_some()
        || world.get::<AreaEffector2D>(selected).is_some()
        || world.get::<PointEffector2D>(selected).is_some();

    let has_effects = world.get::<TrailRenderer>(selected).is_some()
        || world.get::<TrailRenderer2D>(selected).is_some()
        || world.get::<LineRenderer>(selected).is_some()
        || world.get::<LineRenderer2D>(selected).is_some()
        || world.get::<SpotLightComponent>(selected).is_some()
        || world.get::<DirectionalLightComponent>(selected).is_some()
        || world.get::<CameraShake>(selected).is_some()
        || world.get::<CameraZoom>(selected).is_some()
        || world.get::<AudioSourceComponent>(selected).is_some();

    if !has_colliders && !has_physics && !has_effects {
        return;
    }

    // Get egui context using SystemState
    let mut state: SystemState<bevy_egui::EguiContexts> = SystemState::new(world);
    let mut egui_ctx = state.get_mut(world);
    let Some(ctx) = egui_ctx.try_ctx_mut() else {
        state.apply(world);
        return;
    };
    let ctx = ctx.clone();
    state.apply(world);

    // Draw using egui::Area positioned in the Inspector panel area (below Material)
    // Position adjusted to be inside the Inspector panel
    egui::Area::new(egui::Id::new("advanced_components_area"))
        .anchor(egui::Align2::RIGHT_TOP, [-15.0, 220.0])
        .show(&ctx, |ui| {
            // Match Inspector panel background
            let frame = egui::Frame::none()
                .fill(egui::Color32::from_rgb(30, 33, 45))
                .inner_margin(8.0);
            frame.show(ui, |ui| {
                ui.set_max_width(270.0);
                egui::ScrollArea::vertical()
                    .max_height(250.0)
                    .show(ui, |ui| {
                        // Draw colliders
                        if has_colliders {
                            if let Some(mut c) = world.get_mut::<CircleCollider2D>(selected) {
                                circle_collider_2d_inspector(ui, &mut c);
                            }
                            if let Some(mut c) = world.get_mut::<PolygonCollider2D>(selected) {
                                polygon_collider_2d_inspector(ui, &mut c);
                            }
                            if let Some(mut c) = world.get_mut::<EdgeCollider2D>(selected) {
                                edge_collider_2d_inspector(ui, &mut c);
                            }
                            if let Some(mut c) = world.get_mut::<SphereCollider>(selected) {
                                sphere_collider_inspector(ui, &mut c);
                            }
                            if let Some(mut c) = world.get_mut::<CapsuleCollider>(selected) {
                                capsule_collider_inspector(ui, &mut c);
                            }
                            if let Some(mut c) = world.get_mut::<MeshCollider>(selected) {
                                mesh_collider_inspector(ui, &mut c);
                            }
                        }

                        // Draw physics
                        if has_physics {
                            if let Some(mut c) = world.get_mut::<CharacterController>(selected) {
                                character_controller_inspector(ui, &mut c);
                            }
                            if let Some(mut j) = world.get_mut::<HingeJoint2D>(selected) {
                                hinge_joint_2d_inspector(ui, &mut j);
                            }
                            if let Some(mut j) = world.get_mut::<SpringJoint2D>(selected) {
                                spring_joint_2d_inspector(ui, &mut j);
                            }
                            if let Some(mut j) = world.get_mut::<DistanceJoint2D>(selected) {
                                distance_joint_2d_inspector(ui, &mut j);
                            }
                            if let Some(mut e) = world.get_mut::<PlatformEffector2D>(selected) {
                                platform_effector_2d_inspector(ui, &mut e);
                            }
                            if let Some(mut e) = world.get_mut::<AreaEffector2D>(selected) {
                                area_effector_2d_inspector(ui, &mut e);
                            }
                            if let Some(mut e) = world.get_mut::<PointEffector2D>(selected) {
                                point_effector_2d_inspector(ui, &mut e);
                            }
                        }

                        // Draw effects
                        if has_effects {
                            if let Some(mut t) = world.get_mut::<TrailRenderer>(selected) {
                                trail_renderer_inspector(ui, &mut t);
                            }
                            if let Some(mut t) = world.get_mut::<TrailRenderer2D>(selected) {
                                trail_renderer_2d_inspector(ui, &mut t);
                            }
                            if let Some(mut l) = world.get_mut::<LineRenderer>(selected) {
                                line_renderer_inspector(ui, &mut l);
                            }
                            if let Some(mut l) = world.get_mut::<LineRenderer2D>(selected) {
                                line_renderer_2d_inspector(ui, &mut l);
                            }
                            if let Some(mut s) = world.get_mut::<SpotLightComponent>(selected) {
                                spot_light_inspector(ui, &mut s);
                            }
                            if let Some(mut d) =
                                world.get_mut::<DirectionalLightComponent>(selected)
                            {
                                directional_light_inspector(ui, &mut d);
                            }
                            if let Some(mut s) = world.get_mut::<CameraShake>(selected) {
                                camera_shake_inspector(ui, &mut s);
                            }
                            if let Some(mut z) = world.get_mut::<CameraZoom>(selected) {
                                camera_zoom_inspector(ui, &mut z);
                            }
                            if let Some(mut a) = world.get_mut::<AudioSourceComponent>(selected) {
                                audio_source_inspector(ui, &mut a);
                            }
                        }
                    });
            });
        });
}

/// Inspector UI system for colliders (7 queries)
fn inspector_colliders_ui_system(
    mut egui_ctx: bevy_egui::EguiContexts,
    editor_state: Res<super::EditorState>,
    mut commands: Commands,
    mut circle_q: Query<&mut CircleCollider2D>,
    mut polygon_q: Query<&mut PolygonCollider2D>,
    mut edge_q: Query<&mut EdgeCollider2D>,
    mut sphere_q: Query<&mut SphereCollider>,
    mut capsule_q: Query<&mut CapsuleCollider>,
    mut mesh_q: Query<&mut MeshCollider>,
) {
    let Some(entity) = editor_state.selected_entity else {
        return;
    };
    let Some(ctx) = egui_ctx.try_ctx_mut() else {
        return;
    };

    let has_any = circle_q.get(entity).is_ok()
        || polygon_q.get(entity).is_ok()
        || edge_q.get(entity).is_ok()
        || sphere_q.get(entity).is_ok()
        || capsule_q.get(entity).is_ok()
        || mesh_q.get(entity).is_ok();

    if !has_any {
        return;
    }

    egui::SidePanel::right("colliders_inspector")
        .resizable(false)
        .default_width(0.0)
        .min_width(0.0)
        .show_separator_line(false)
        .frame(egui::Frame::none())
        .show(ctx, |ui| {
            if let Ok(mut c) = circle_q.get_mut(entity) {
                circle_collider_2d_inspector(ui, &mut c);
            }
            if let Ok(mut c) = polygon_q.get_mut(entity) {
                polygon_collider_2d_inspector(ui, &mut c);
            }
            if let Ok(mut c) = edge_q.get_mut(entity) {
                edge_collider_2d_inspector(ui, &mut c);
            }
            if let Ok(mut c) = sphere_q.get_mut(entity) {
                sphere_collider_inspector(ui, &mut c);
            }
            if let Ok(mut c) = capsule_q.get_mut(entity) {
                capsule_collider_inspector(ui, &mut c);
            }
            if let Ok(mut c) = mesh_q.get_mut(entity) {
                mesh_collider_inspector(ui, &mut c);
            }
        });
}

/// Inspector UI system for physics components (8 queries)
fn inspector_physics_ui_system(
    mut egui_ctx: bevy_egui::EguiContexts,
    editor_state: Res<super::EditorState>,
    mut commands: Commands,
    mut character_q: Query<&mut CharacterController>,
    mut hinge_q: Query<&mut HingeJoint2D>,
    mut spring_q: Query<&mut SpringJoint2D>,
    mut distance_q: Query<&mut DistanceJoint2D>,
    mut platform_q: Query<&mut PlatformEffector2D>,
    mut area_q: Query<&mut AreaEffector2D>,
    mut point_q: Query<&mut PointEffector2D>,
) {
    let Some(entity) = editor_state.selected_entity else {
        return;
    };
    let Some(ctx) = egui_ctx.try_ctx_mut() else {
        return;
    };

    let has_any = character_q.get(entity).is_ok()
        || hinge_q.get(entity).is_ok()
        || spring_q.get(entity).is_ok()
        || distance_q.get(entity).is_ok()
        || platform_q.get(entity).is_ok()
        || area_q.get(entity).is_ok()
        || point_q.get(entity).is_ok();

    if !has_any {
        return;
    }

    egui::SidePanel::right("physics_inspector")
        .resizable(false)
        .default_width(0.0)
        .min_width(0.0)
        .show_separator_line(false)
        .frame(egui::Frame::none())
        .show(ctx, |ui| {
            if let Ok(mut c) = character_q.get_mut(entity) {
                character_controller_inspector(ui, &mut c);
            }
            if let Ok(mut j) = hinge_q.get_mut(entity) {
                hinge_joint_2d_inspector(ui, &mut j);
            }
            if let Ok(mut j) = spring_q.get_mut(entity) {
                spring_joint_2d_inspector(ui, &mut j);
            }
            if let Ok(mut j) = distance_q.get_mut(entity) {
                distance_joint_2d_inspector(ui, &mut j);
            }
            if let Ok(mut e) = platform_q.get_mut(entity) {
                platform_effector_2d_inspector(ui, &mut e);
            }
            if let Ok(mut e) = area_q.get_mut(entity) {
                area_effector_2d_inspector(ui, &mut e);
            }
            if let Ok(mut e) = point_q.get_mut(entity) {
                point_effector_2d_inspector(ui, &mut e);
            }
        });
}

/// Inspector UI system for effects components (10 queries)
fn inspector_effects_ui_system(
    mut egui_ctx: bevy_egui::EguiContexts,
    editor_state: Res<super::EditorState>,
    mut commands: Commands,
    mut trail_q: Query<&mut TrailRenderer>,
    mut trail2d_q: Query<&mut TrailRenderer2D>,
    mut line_q: Query<&mut LineRenderer>,
    mut line2d_q: Query<&mut LineRenderer2D>,
    mut spot_q: Query<&mut SpotLightComponent>,
    mut dir_q: Query<&mut DirectionalLightComponent>,
    mut shake_q: Query<&mut CameraShake>,
    mut zoom_q: Query<&mut CameraZoom>,
    mut audio_q: Query<&mut AudioSourceComponent>,
) {
    let Some(entity) = editor_state.selected_entity else {
        return;
    };
    let Some(ctx) = egui_ctx.try_ctx_mut() else {
        return;
    };

    let has_any = trail_q.get(entity).is_ok()
        || trail2d_q.get(entity).is_ok()
        || line_q.get(entity).is_ok()
        || line2d_q.get(entity).is_ok()
        || spot_q.get(entity).is_ok()
        || dir_q.get(entity).is_ok()
        || shake_q.get(entity).is_ok()
        || zoom_q.get(entity).is_ok()
        || audio_q.get(entity).is_ok();

    if !has_any {
        return;
    }

    egui::SidePanel::right("effects_inspector")
        .resizable(false)
        .default_width(0.0)
        .min_width(0.0)
        .show_separator_line(false)
        .frame(egui::Frame::none())
        .show(ctx, |ui| {
            if let Ok(mut t) = trail_q.get_mut(entity) {
                trail_renderer_inspector(ui, &mut t);
            }
            if let Ok(mut t) = trail2d_q.get_mut(entity) {
                trail_renderer_2d_inspector(ui, &mut t);
            }
            if let Ok(mut l) = line_q.get_mut(entity) {
                line_renderer_inspector(ui, &mut l);
            }
            if let Ok(mut l) = line2d_q.get_mut(entity) {
                line_renderer_2d_inspector(ui, &mut l);
            }
            if let Ok(mut s) = spot_q.get_mut(entity) {
                spot_light_inspector(ui, &mut s);
            }
            if let Ok(mut d) = dir_q.get_mut(entity) {
                directional_light_inspector(ui, &mut d);
            }
            if let Ok(mut s) = shake_q.get_mut(entity) {
                camera_shake_inspector(ui, &mut s);
            }
            if let Ok(mut z) = zoom_q.get_mut(entity) {
                camera_zoom_inspector(ui, &mut z);
            }
            if let Ok(mut a) = audio_q.get_mut(entity) {
                audio_source_inspector(ui, &mut a);
            }
        });
}

/// System that renders advanced component inspectors inside the main Inspector SidePanel
/// This is split into multiple systems to avoid Bevy's query limit
fn advanced_inspector_system(
    mut egui_ctx: bevy_egui::EguiContexts,
    editor_state: Res<super::EditorState>,
    // Colliders
    mut circle_collider_q: Query<&mut CircleCollider2D>,
    mut polygon_collider_q: Query<&mut PolygonCollider2D>,
    mut sphere_collider_q: Query<&mut SphereCollider>,
    mut capsule_collider_q: Query<&mut CapsuleCollider>,
    // Physics
    mut character_controller_q: Query<&mut CharacterController>,
    mut hinge_joint_2d_q: Query<&mut HingeJoint2D>,
    mut spring_joint_2d_q: Query<&mut SpringJoint2D>,
    mut platform_effector_q: Query<&mut PlatformEffector2D>,
    // Renderers
    mut trail_renderer_q: Query<&mut TrailRenderer>,
    mut trail_renderer_2d_q: Query<&mut TrailRenderer2D>,
    // Camera/Audio
    mut camera_shake_q: Query<&mut CameraShake>,
    mut audio_source_q: Query<&mut AudioSourceComponent>,
) {
    let Some(selected) = editor_state.selected_entity else {
        return;
    };
    let Some(ctx) = egui_ctx.try_ctx_mut() else {
        return;
    };

    // Check if the entity has ANY of our advanced components
    let has_any_component = circle_collider_q.get(selected).is_ok()
        || polygon_collider_q.get(selected).is_ok()
        || sphere_collider_q.get(selected).is_ok()
        || capsule_collider_q.get(selected).is_ok()
        || character_controller_q.get(selected).is_ok()
        || hinge_joint_2d_q.get(selected).is_ok()
        || spring_joint_2d_q.get(selected).is_ok()
        || platform_effector_q.get(selected).is_ok()
        || trail_renderer_q.get(selected).is_ok()
        || trail_renderer_2d_q.get(selected).is_ok()
        || camera_shake_q.get(selected).is_ok()
        || audio_source_q.get(selected).is_ok();

    // Only show window if entity has at least one advanced component
    if !has_any_component {
        return;
    }

    // Use Window to render inside the inspector area
    egui::Window::new("Advanced Components")
        .anchor(egui::Align2::RIGHT_TOP, [-5.0, 340.0])
        .resizable(false)
        .collapsible(false)
        .title_bar(false)
        .frame(egui::Frame::none())
        .show(ctx, |ui| {
            ui.set_max_width(280.0);

            // Colliders - only show if entity has this component
            if let Ok(mut c) = circle_collider_q.get_mut(selected) {
                circle_collider_2d_inspector(ui, &mut c);
            }
            if let Ok(mut c) = polygon_collider_q.get_mut(selected) {
                polygon_collider_2d_inspector(ui, &mut c);
            }
            if let Ok(mut c) = sphere_collider_q.get_mut(selected) {
                sphere_collider_inspector(ui, &mut c);
            }
            if let Ok(mut c) = capsule_collider_q.get_mut(selected) {
                capsule_collider_inspector(ui, &mut c);
            }

            // Physics - only show if entity has this component
            if let Ok(mut c) = character_controller_q.get_mut(selected) {
                character_controller_inspector(ui, &mut c);
            }
            if let Ok(mut j) = hinge_joint_2d_q.get_mut(selected) {
                hinge_joint_2d_inspector(ui, &mut j);
            }
            if let Ok(mut j) = spring_joint_2d_q.get_mut(selected) {
                spring_joint_2d_inspector(ui, &mut j);
            }
            if let Ok(mut e) = platform_effector_q.get_mut(selected) {
                platform_effector_2d_inspector(ui, &mut e);
            }

            // Renderers - only show if entity has this component
            if let Ok(mut t) = trail_renderer_q.get_mut(selected) {
                trail_renderer_inspector(ui, &mut t);
            }
            if let Ok(mut t) = trail_renderer_2d_q.get_mut(selected) {
                trail_renderer_2d_inspector(ui, &mut t);
            }

            // Camera/Audio - only show if entity has this component
            if let Ok(mut s) = camera_shake_q.get_mut(selected) {
                camera_shake_inspector(ui, &mut s);
            }
            if let Ok(mut a) = audio_source_q.get_mut(selected) {
                audio_source_inspector(ui, &mut a);
            }
        });
}

// ============================================================================
// SYSTEMS
// ============================================================================

fn trail_renderer_system(
    time: Res<Time>,
    mut query: Query<(&mut TrailRenderer, &GlobalTransform)>,
) {
    let current_time = time.elapsed_seconds();

    for (mut trail, transform) in query.iter_mut() {
        if !trail.emitting {
            continue;
        }

        let pos = transform.translation();

        // Add new position if moved enough
        if let Some(last) = trail.positions.last() {
            if pos.distance(last.0) >= trail.min_vertex_distance {
                trail.positions.push((pos, current_time));
            }
        } else {
            trail.positions.push((pos, current_time));
        }

        // Remove old positions
        let trail_time = trail.time;
        trail
            .positions
            .retain(|(_, t)| current_time - *t < trail_time);
    }
}

fn trail_renderer_2d_system(
    time: Res<Time>,
    mut query: Query<(&mut TrailRenderer2D, &GlobalTransform)>,
) {
    let current_time = time.elapsed_seconds();

    for (mut trail, transform) in query.iter_mut() {
        if !trail.emitting {
            continue;
        }

        let pos = transform.translation().truncate();

        if let Some(last) = trail.positions.last() {
            if pos.distance(last.0) >= trail.min_vertex_distance {
                trail.positions.push((pos, current_time));
            }
        } else {
            trail.positions.push((pos, current_time));
        }

        let trail_time = trail.time;
        trail
            .positions
            .retain(|(_, t)| current_time - *t < trail_time);
    }
}

fn camera_shake_system(time: Res<Time>, mut query: Query<(&mut CameraShake, &mut Transform)>) {
    for (mut shake, mut transform) in query.iter_mut() {
        if !shake.is_shaking {
            continue;
        }

        shake.shake_timer += time.delta_seconds();

        let decay = (-shake.decay * shake.shake_timer).exp();
        if decay < 0.01 {
            shake.is_shaking = false;
            shake.shake_timer = 0.0;
            shake.current_offset = Vec3::ZERO;
            continue;
        }

        // Generate random shake offset
        let t = shake.shake_timer * shake.frequency;
        let offset = Vec3::new(
            (t * 1.1).sin() * shake.intensity * decay,
            (t * 1.3).cos() * shake.intensity * decay,
            0.0,
        );

        // Remove old offset and apply new
        transform.translation -= shake.current_offset;
        transform.translation += offset;
        shake.current_offset = offset;
    }
}

/// System 1: Colliders inspector (6 queries)
#[allow(dead_code)]
fn inspector_colliders_system(
    mut egui_ctx: bevy_egui::EguiContexts,
    editor_state: Res<super::EditorState>,
    mut circle_collider_q: Query<&mut CircleCollider2D>,
    mut polygon_collider_q: Query<&mut PolygonCollider2D>,
    mut edge_collider_q: Query<&mut EdgeCollider2D>,
    mut sphere_collider_q: Query<&mut SphereCollider>,
    mut capsule_collider_q: Query<&mut CapsuleCollider>,
    mut mesh_collider_q: Query<&mut MeshCollider>,
) {
    let _ = (
        egui_ctx,
        editor_state,
        circle_collider_q,
        polygon_collider_q,
        edge_collider_q,
        sphere_collider_q,
        capsule_collider_q,
        mesh_collider_q,
    );
    // This function is no longer used - components are rendered in main inspector
}

#[allow(dead_code)]
fn inspector_physics_system() {}

#[allow(dead_code)]
fn inspector_effects_system() {}

// ============================================================================
// INSPECTOR UI FUNCTIONS
// ============================================================================

pub fn circle_collider_2d_inspector(ui: &mut egui::Ui, collider: &mut CircleCollider2D) {
    ui.collapsing("⭕ Circle Collider 2D", |ui| {
        ui.horizontal(|ui| {
            ui.label("Radius:");
            ui.add(
                egui::DragValue::new(&mut collider.radius)
                    .speed(0.01)
                    .range(0.01..=100.0),
            );
        });
        ui.label("Offset:");
        ui.horizontal(|ui| {
            ui.add(
                egui::DragValue::new(&mut collider.offset.x)
                    .speed(0.1)
                    .prefix("X: "),
            );
            ui.add(
                egui::DragValue::new(&mut collider.offset.y)
                    .speed(0.1)
                    .prefix("Y: "),
            );
        });
        ui.checkbox(&mut collider.is_trigger, "Is Trigger");
        ui.collapsing("Physics Material", |ui| {
            ui.horizontal(|ui| {
                ui.label("Friction:");
                ui.add(
                    egui::DragValue::new(&mut collider.physics_material.friction)
                        .speed(0.01)
                        .range(0.0..=1.0),
                );
            });
            ui.horizontal(|ui| {
                ui.label("Bounciness:");
                ui.add(
                    egui::DragValue::new(&mut collider.physics_material.bounciness)
                        .speed(0.01)
                        .range(0.0..=1.0),
                );
            });
        });
    });
}

pub fn polygon_collider_2d_inspector(ui: &mut egui::Ui, collider: &mut PolygonCollider2D) {
    ui.collapsing("🔷 Polygon Collider 2D", |ui| {
        ui.label(format!("Points: {}", collider.points.len()));
        ui.checkbox(&mut collider.is_trigger, "Is Trigger");
        ui.label("Offset:");
        ui.horizontal(|ui| {
            ui.add(
                egui::DragValue::new(&mut collider.offset.x)
                    .speed(0.1)
                    .prefix("X: "),
            );
            ui.add(
                egui::DragValue::new(&mut collider.offset.y)
                    .speed(0.1)
                    .prefix("Y: "),
            );
        });
    });
}

pub fn edge_collider_2d_inspector(ui: &mut egui::Ui, collider: &mut EdgeCollider2D) {
    ui.collapsing("📏 Edge Collider 2D", |ui| {
        ui.label(format!("Points: {}", collider.points.len()));
        ui.checkbox(&mut collider.is_trigger, "Is Trigger");
    });
}

pub fn platform_effector_2d_inspector(ui: &mut egui::Ui, effector: &mut PlatformEffector2D) {
    ui.collapsing("📦 Platform Effector 2D", |ui| {
        ui.checkbox(&mut effector.use_one_way, "Use One Way");
        ui.checkbox(&mut effector.use_one_way_grouping, "Use One Way Grouping");
        ui.horizontal(|ui| {
            ui.label("Surface Arc:");
            ui.add(
                egui::DragValue::new(&mut effector.surface_arc)
                    .speed(1.0)
                    .suffix("°"),
            );
        });
        ui.horizontal(|ui| {
            ui.label("Side Arc:");
            ui.add(
                egui::DragValue::new(&mut effector.side_arc)
                    .speed(1.0)
                    .suffix("°"),
            );
        });
        ui.horizontal(|ui| {
            ui.label("Rotational Offset:");
            ui.add(
                egui::DragValue::new(&mut effector.rotational_offset)
                    .speed(1.0)
                    .suffix("°"),
            );
        });
    });
}

pub fn area_effector_2d_inspector(ui: &mut egui::Ui, effector: &mut AreaEffector2D) {
    ui.collapsing("💨 Area Effector 2D", |ui| {
        ui.label("Force Direction:");
        ui.horizontal(|ui| {
            ui.add(
                egui::DragValue::new(&mut effector.force_direction.x)
                    .speed(0.1)
                    .prefix("X: "),
            );
            ui.add(
                egui::DragValue::new(&mut effector.force_direction.y)
                    .speed(0.1)
                    .prefix("Y: "),
            );
        });
        ui.horizontal(|ui| {
            ui.label("Force Magnitude:");
            ui.add(egui::DragValue::new(&mut effector.force_magnitude).speed(0.1));
        });
        ui.horizontal(|ui| {
            ui.label("Drag:");
            ui.add(egui::DragValue::new(&mut effector.drag).speed(0.01));
        });
        ui.checkbox(&mut effector.use_global_angle, "Use Global Angle");
    });
}

pub fn point_effector_2d_inspector(ui: &mut egui::Ui, effector: &mut PointEffector2D) {
    ui.collapsing("🎯 Point Effector 2D", |ui| {
        ui.horizontal(|ui| {
            ui.label("Mode:");
            if ui
                .selectable_label(effector.force_mode == PointEffectorMode::Attract, "Attract")
                .clicked()
            {
                effector.force_mode = PointEffectorMode::Attract;
            }
            if ui
                .selectable_label(effector.force_mode == PointEffectorMode::Repel, "Repel")
                .clicked()
            {
                effector.force_mode = PointEffectorMode::Repel;
            }
        });
        ui.horizontal(|ui| {
            ui.label("Force:");
            ui.add(egui::DragValue::new(&mut effector.force_magnitude).speed(0.1));
        });
        ui.horizontal(|ui| {
            ui.label("Distance Scale:");
            ui.add(egui::DragValue::new(&mut effector.distance_scale).speed(0.1));
        });
    });
}

pub fn hinge_joint_2d_inspector(ui: &mut egui::Ui, joint: &mut HingeJoint2D) {
    ui.collapsing("🔗 Hinge Joint 2D", |ui| {
        ui.label("Anchor:");
        ui.horizontal(|ui| {
            ui.add(
                egui::DragValue::new(&mut joint.anchor.x)
                    .speed(0.1)
                    .prefix("X: "),
            );
            ui.add(
                egui::DragValue::new(&mut joint.anchor.y)
                    .speed(0.1)
                    .prefix("Y: "),
            );
        });
        ui.checkbox(&mut joint.use_motor, "Use Motor");
        if joint.use_motor {
            ui.horizontal(|ui| {
                ui.label("Motor Speed:");
                ui.add(egui::DragValue::new(&mut joint.motor_speed).speed(1.0));
            });
            ui.horizontal(|ui| {
                ui.label("Max Torque:");
                ui.add(egui::DragValue::new(&mut joint.max_motor_torque).speed(10.0));
            });
        }
        ui.checkbox(&mut joint.use_limits, "Use Limits");
        if joint.use_limits {
            ui.horizontal(|ui| {
                ui.label("Lower:");
                ui.add(
                    egui::DragValue::new(&mut joint.lower_angle)
                        .speed(1.0)
                        .suffix("°"),
                );
                ui.label("Upper:");
                ui.add(
                    egui::DragValue::new(&mut joint.upper_angle)
                        .speed(1.0)
                        .suffix("°"),
                );
            });
        }
    });
}

pub fn spring_joint_2d_inspector(ui: &mut egui::Ui, joint: &mut SpringJoint2D) {
    ui.collapsing("🌀 Spring Joint 2D", |ui| {
        ui.horizontal(|ui| {
            ui.label("Distance:");
            ui.add(egui::DragValue::new(&mut joint.distance).speed(0.1));
        });
        ui.horizontal(|ui| {
            ui.label("Damping:");
            ui.add(
                egui::DragValue::new(&mut joint.damping_ratio)
                    .speed(0.01)
                    .range(0.0..=1.0),
            );
        });
        ui.horizontal(|ui| {
            ui.label("Frequency:");
            ui.add(egui::DragValue::new(&mut joint.frequency).speed(0.1));
        });
        ui.checkbox(
            &mut joint.auto_configure_distance,
            "Auto Configure Distance",
        );
    });
}

pub fn distance_joint_2d_inspector(ui: &mut egui::Ui, joint: &mut DistanceJoint2D) {
    ui.collapsing("📏 Distance Joint 2D", |ui| {
        ui.horizontal(|ui| {
            ui.label("Distance:");
            ui.add(egui::DragValue::new(&mut joint.distance).speed(0.1));
        });
        ui.checkbox(&mut joint.max_distance_only, "Max Distance Only");
        ui.checkbox(
            &mut joint.auto_configure_distance,
            "Auto Configure Distance",
        );
    });
}

pub fn sphere_collider_inspector(ui: &mut egui::Ui, collider: &mut SphereCollider) {
    ui.collapsing("🔵 Sphere Collider", |ui| {
        ui.horizontal(|ui| {
            ui.label("Radius:");
            ui.add(
                egui::DragValue::new(&mut collider.radius)
                    .speed(0.01)
                    .range(0.01..=100.0),
            );
        });
        ui.label("Center:");
        ui.horizontal(|ui| {
            ui.add(
                egui::DragValue::new(&mut collider.center.x)
                    .speed(0.1)
                    .prefix("X: "),
            );
            ui.add(
                egui::DragValue::new(&mut collider.center.y)
                    .speed(0.1)
                    .prefix("Y: "),
            );
            ui.add(
                egui::DragValue::new(&mut collider.center.z)
                    .speed(0.1)
                    .prefix("Z: "),
            );
        });
        ui.checkbox(&mut collider.is_trigger, "Is Trigger");
    });
}

pub fn capsule_collider_inspector(ui: &mut egui::Ui, collider: &mut CapsuleCollider) {
    ui.collapsing("💊 Capsule Collider", |ui| {
        ui.horizontal(|ui| {
            ui.label("Radius:");
            ui.add(egui::DragValue::new(&mut collider.radius).speed(0.01));
        });
        ui.horizontal(|ui| {
            ui.label("Height:");
            ui.add(egui::DragValue::new(&mut collider.height).speed(0.1));
        });
        ui.label("Direction:");
        ui.horizontal(|ui| {
            if ui
                .selectable_label(collider.direction == CapsuleDirection::XAxis, "X")
                .clicked()
            {
                collider.direction = CapsuleDirection::XAxis;
            }
            if ui
                .selectable_label(collider.direction == CapsuleDirection::YAxis, "Y")
                .clicked()
            {
                collider.direction = CapsuleDirection::YAxis;
            }
            if ui
                .selectable_label(collider.direction == CapsuleDirection::ZAxis, "Z")
                .clicked()
            {
                collider.direction = CapsuleDirection::ZAxis;
            }
        });
        ui.checkbox(&mut collider.is_trigger, "Is Trigger");
    });
}

pub fn mesh_collider_inspector(ui: &mut egui::Ui, collider: &mut MeshCollider) {
    ui.collapsing("🔺 Mesh Collider", |ui| {
        ui.checkbox(&mut collider.convex, "Convex");
        ui.checkbox(&mut collider.is_trigger, "Is Trigger");
    });
}

pub fn character_controller_inspector(ui: &mut egui::Ui, controller: &mut CharacterController) {
    ui.collapsing("🎮 Character Controller", |ui| {
        ui.horizontal(|ui| {
            ui.label("Height:");
            ui.add(egui::DragValue::new(&mut controller.height).speed(0.1));
        });
        ui.horizontal(|ui| {
            ui.label("Radius:");
            ui.add(egui::DragValue::new(&mut controller.radius).speed(0.01));
        });
        ui.label("Center:");
        ui.horizontal(|ui| {
            ui.add(
                egui::DragValue::new(&mut controller.center.x)
                    .speed(0.1)
                    .prefix("X: "),
            );
            ui.add(
                egui::DragValue::new(&mut controller.center.y)
                    .speed(0.1)
                    .prefix("Y: "),
            );
            ui.add(
                egui::DragValue::new(&mut controller.center.z)
                    .speed(0.1)
                    .prefix("Z: "),
            );
        });
        ui.horizontal(|ui| {
            ui.label("Slope Limit:");
            ui.add(
                egui::DragValue::new(&mut controller.slope_limit)
                    .speed(1.0)
                    .suffix("°"),
            );
        });
        ui.horizontal(|ui| {
            ui.label("Step Offset:");
            ui.add(egui::DragValue::new(&mut controller.step_offset).speed(0.01));
        });
        ui.label(format!("Is Grounded: {}", controller.is_grounded));
    });
}

pub fn hinge_joint_inspector(ui: &mut egui::Ui, joint: &mut HingeJoint) {
    ui.collapsing("🔗 Hinge Joint", |ui| {
        ui.label("Anchor:");
        ui.horizontal(|ui| {
            ui.add(
                egui::DragValue::new(&mut joint.anchor.x)
                    .speed(0.1)
                    .prefix("X: "),
            );
            ui.add(
                egui::DragValue::new(&mut joint.anchor.y)
                    .speed(0.1)
                    .prefix("Y: "),
            );
            ui.add(
                egui::DragValue::new(&mut joint.anchor.z)
                    .speed(0.1)
                    .prefix("Z: "),
            );
        });
        ui.label("Axis:");
        ui.horizontal(|ui| {
            ui.add(
                egui::DragValue::new(&mut joint.axis.x)
                    .speed(0.1)
                    .prefix("X: "),
            );
            ui.add(
                egui::DragValue::new(&mut joint.axis.y)
                    .speed(0.1)
                    .prefix("Y: "),
            );
            ui.add(
                egui::DragValue::new(&mut joint.axis.z)
                    .speed(0.1)
                    .prefix("Z: "),
            );
        });
        ui.checkbox(&mut joint.use_motor, "Use Motor");
        ui.checkbox(&mut joint.use_limits, "Use Limits");
    });
}

pub fn spring_joint_inspector(ui: &mut egui::Ui, joint: &mut SpringJoint) {
    ui.collapsing("🌀 Spring Joint", |ui| {
        ui.horizontal(|ui| {
            ui.label("Spring:");
            ui.add(egui::DragValue::new(&mut joint.spring).speed(0.1));
        });
        ui.horizontal(|ui| {
            ui.label("Damper:");
            ui.add(egui::DragValue::new(&mut joint.damper).speed(0.01));
        });
        ui.horizontal(|ui| {
            ui.label("Min Distance:");
            ui.add(egui::DragValue::new(&mut joint.min_distance).speed(0.1));
        });
        ui.horizontal(|ui| {
            ui.label("Max Distance:");
            ui.add(egui::DragValue::new(&mut joint.max_distance).speed(0.1));
        });
    });
}

pub fn fixed_joint_inspector(ui: &mut egui::Ui, joint: &mut FixedJoint) {
    ui.collapsing("🔒 Fixed Joint", |ui| {
        ui.label(format!("Connected Body: {:?}", joint.connected_body));
        ui.horizontal(|ui| {
            ui.label("Break Force:");
            if joint.break_force.is_infinite() {
                ui.label("Infinity");
            } else {
                ui.add(egui::DragValue::new(&mut joint.break_force).speed(10.0));
            }
        });
    });
}

pub fn trail_renderer_inspector(ui: &mut egui::Ui, trail: &mut TrailRenderer) {
    ui.collapsing("✨ Trail Renderer", |ui| {
        ui.checkbox(&mut trail.emitting, "Emitting");
        ui.horizontal(|ui| {
            ui.label("Time:");
            ui.add(egui::DragValue::new(&mut trail.time).speed(0.1).suffix("s"));
        });
        ui.horizontal(|ui| {
            ui.label("Start Width:");
            ui.add(egui::DragValue::new(&mut trail.start_width).speed(0.01));
        });
        ui.horizontal(|ui| {
            ui.label("End Width:");
            ui.add(egui::DragValue::new(&mut trail.end_width).speed(0.01));
        });
        ui.horizontal(|ui| {
            ui.label("Min Vertex Distance:");
            ui.add(egui::DragValue::new(&mut trail.min_vertex_distance).speed(0.01));
        });
        ui.label(format!("Points: {}", trail.positions.len()));
    });
}

pub fn trail_renderer_2d_inspector(ui: &mut egui::Ui, trail: &mut TrailRenderer2D) {
    ui.collapsing("✨ Trail Renderer 2D", |ui| {
        ui.checkbox(&mut trail.emitting, "Emitting");
        ui.horizontal(|ui| {
            ui.label("Time:");
            ui.add(egui::DragValue::new(&mut trail.time).speed(0.1).suffix("s"));
        });
        ui.horizontal(|ui| {
            ui.label("Start Width:");
            ui.add(egui::DragValue::new(&mut trail.start_width).speed(0.01));
        });
        ui.horizontal(|ui| {
            ui.label("End Width:");
            ui.add(egui::DragValue::new(&mut trail.end_width).speed(0.01));
        });
        ui.horizontal(|ui| {
            ui.label("Sorting Layer:");
            ui.add(egui::DragValue::new(&mut trail.sorting_layer).speed(1));
        });
        ui.label(format!("Points: {}", trail.positions.len()));
    });
}

pub fn line_renderer_inspector(ui: &mut egui::Ui, line: &mut LineRenderer) {
    ui.collapsing("✏️ Line Renderer", |ui| {
        ui.label(format!("Points: {}", line.positions.len()));
        ui.horizontal(|ui| {
            ui.label("Start Width:");
            ui.add(egui::DragValue::new(&mut line.start_width).speed(0.01));
        });
        ui.horizontal(|ui| {
            ui.label("End Width:");
            ui.add(egui::DragValue::new(&mut line.end_width).speed(0.01));
        });
        ui.checkbox(&mut line.use_world_space, "Use World Space");
        ui.checkbox(&mut line.loop_line, "Loop");
    });
}

pub fn line_renderer_2d_inspector(ui: &mut egui::Ui, line: &mut LineRenderer2D) {
    ui.collapsing("✏️ Line Renderer 2D", |ui| {
        ui.label(format!("Points: {}", line.positions.len()));
        ui.horizontal(|ui| {
            ui.label("Start Width:");
            ui.add(egui::DragValue::new(&mut line.start_width).speed(0.01));
        });
        ui.horizontal(|ui| {
            ui.label("End Width:");
            ui.add(egui::DragValue::new(&mut line.end_width).speed(0.01));
        });
        ui.checkbox(&mut line.use_world_space, "Use World Space");
        ui.checkbox(&mut line.loop_line, "Loop");
        ui.horizontal(|ui| {
            ui.label("Sorting Layer:");
            ui.add(egui::DragValue::new(&mut line.sorting_layer).speed(1));
        });
    });
}

pub fn spot_light_inspector(ui: &mut egui::Ui, light: &mut SpotLightComponent) {
    ui.collapsing("🔦 Spot Light", |ui| {
        ui.horizontal(|ui| {
            ui.label("Intensity:");
            ui.add(egui::DragValue::new(&mut light.intensity).speed(10.0));
        });
        ui.horizontal(|ui| {
            ui.label("Range:");
            ui.add(egui::DragValue::new(&mut light.range).speed(0.1));
        });
        ui.horizontal(|ui| {
            ui.label("Inner Angle:");
            ui.add(
                egui::DragValue::new(&mut light.inner_angle)
                    .speed(1.0)
                    .suffix("°"),
            );
        });
        ui.horizontal(|ui| {
            ui.label("Outer Angle:");
            ui.add(
                egui::DragValue::new(&mut light.outer_angle)
                    .speed(1.0)
                    .suffix("°"),
            );
        });
        ui.checkbox(&mut light.shadows_enabled, "Shadows");
    });
}

pub fn directional_light_inspector(ui: &mut egui::Ui, light: &mut DirectionalLightComponent) {
    ui.collapsing("☀️ Directional Light", |ui| {
        ui.horizontal(|ui| {
            ui.label("Intensity:");
            ui.add(egui::DragValue::new(&mut light.intensity).speed(1000.0));
        });
        ui.checkbox(&mut light.shadows_enabled, "Shadows");
        if light.shadows_enabled {
            ui.horizontal(|ui| {
                ui.label("Shadow Depth Bias:");
                ui.add(egui::DragValue::new(&mut light.shadow_depth_bias).speed(0.001));
            });
            ui.horizontal(|ui| {
                ui.label("Shadow Normal Bias:");
                ui.add(egui::DragValue::new(&mut light.shadow_normal_bias).speed(0.1));
            });
        }
    });
}

pub fn camera_shake_inspector(ui: &mut egui::Ui, shake: &mut CameraShake) {
    ui.collapsing("📳 Camera Shake", |ui| {
        ui.horizontal(|ui| {
            ui.label("Intensity:");
            ui.add(egui::DragValue::new(&mut shake.intensity).speed(0.01));
        });
        ui.horizontal(|ui| {
            ui.label("Frequency:");
            ui.add(egui::DragValue::new(&mut shake.frequency).speed(0.5));
        });
        ui.horizontal(|ui| {
            ui.label("Decay:");
            ui.add(egui::DragValue::new(&mut shake.decay).speed(0.1));
        });
        ui.horizontal(|ui| {
            if ui.button("🎬 Test Shake").clicked() {
                shake.is_shaking = true;
                shake.shake_timer = 0.0;
            }
            if shake.is_shaking {
                ui.label("Shaking...");
            }
        });
    });
}

pub fn camera_zoom_inspector(ui: &mut egui::Ui, zoom: &mut CameraZoom) {
    ui.collapsing("🔍 Camera Zoom", |ui| {
        ui.horizontal(|ui| {
            ui.label("Target Zoom:");
            ui.add(
                egui::DragValue::new(&mut zoom.target_zoom)
                    .speed(0.1)
                    .range(zoom.min_zoom..=zoom.max_zoom),
            );
        });
        ui.horizontal(|ui| {
            ui.label("Zoom Speed:");
            ui.add(egui::DragValue::new(&mut zoom.zoom_speed).speed(0.1));
        });
        ui.horizontal(|ui| {
            ui.label("Min:");
            ui.add(egui::DragValue::new(&mut zoom.min_zoom).speed(0.1));
            ui.label("Max:");
            ui.add(egui::DragValue::new(&mut zoom.max_zoom).speed(0.1));
        });
        ui.label(format!("Current: {:.2}x", zoom.current_zoom));
    });
}

pub fn audio_source_inspector(ui: &mut egui::Ui, audio: &mut AudioSourceComponent) {
    ui.collapsing("🔊 Audio Source", |ui| {
        ui.horizontal(|ui| {
            ui.label("Clip:");
            ui.text_edit_singleline(&mut audio.audio_clip);
        });
        ui.horizontal(|ui| {
            ui.label("Volume:");
            ui.add(egui::Slider::new(&mut audio.volume, 0.0..=1.0));
        });
        ui.horizontal(|ui| {
            ui.label("Pitch:");
            ui.add(
                egui::DragValue::new(&mut audio.pitch)
                    .speed(0.01)
                    .range(0.1..=3.0),
            );
        });
        ui.checkbox(&mut audio.loop_audio, "Loop");
        ui.checkbox(&mut audio.play_on_awake, "Play On Awake");
        ui.horizontal(|ui| {
            ui.label("Spatial Blend:");
            ui.add(egui::Slider::new(&mut audio.spatial_blend, 0.0..=1.0).text("2D/3D"));
        });
        if audio.spatial_blend > 0.0 {
            ui.horizontal(|ui| {
                ui.label("Min Distance:");
                ui.add(egui::DragValue::new(&mut audio.min_distance).speed(0.1));
            });
            ui.horizontal(|ui| {
                ui.label("Max Distance:");
                ui.add(egui::DragValue::new(&mut audio.max_distance).speed(1.0));
            });
        }
        ui.label(format!("Playing: {}", audio.is_playing));
    });
}

pub fn audio_listener_inspector(ui: &mut egui::Ui) {
    ui.collapsing("👂 Audio Listener", |ui| {
        ui.label("Active audio listener for this entity.");
        ui.label("There should only be one active listener.");
    });
}
