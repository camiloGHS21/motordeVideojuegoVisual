// Game logic and components
pub struct GamePlugin;

use bevy::prelude::*;
use bevy_rapier2d::prelude::{QueryFilter as QueryFilter2D, RapierContext as RapierContext2D};
use bevy_rapier3d::prelude::{QueryFilter, RapierContext};

pub mod export_types;
pub mod scripting;
pub mod ui_loader;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(scripting::ScriptingPlugin)
            .add_plugins(ui_loader::UILoaderPlugin)
            .add_systems(
                Update,
                (
                    player_controller_3d,
                    player_controller_2d,
                    draw_raycast_gizmos,
                    camera_follow_2d,
                    parallax_system,
                    animation_state_machine_system,
                )
                    .run_if(game_is_running),
            )
            .register_type::<RaycastVisualizer>()
            .register_type::<CameraFollow2D>()
            .register_type::<ParallaxLayer>()
            .register_type::<AnimationStateMachine>();
    }
}

fn game_is_running(game_control: Res<crate::editor::GameControl>) -> bool {
    game_control.state == crate::editor::GameState::Running
}

/// Component to mark an entity as controlled by the player (3D)
#[derive(Component, Default, Reflect)]
#[reflect(Component)]
pub struct PlayerController3D {
    pub speed: f32,
    pub jump_force: f32,
}

/// Component to visualize raycasts in the editor (2D and 3D)
#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct RaycastVisualizer {
    pub enabled: bool,
    pub is_2d: bool,
    pub origin_offset: Vec3,
    pub direction: Vec3,
    pub max_distance: f32,
    pub color: Color,
    pub show_hit: bool,
}

impl Default for RaycastVisualizer {
    fn default() -> Self {
        Self {
            enabled: true,
            is_2d: false,
            origin_offset: Vec3::ZERO,
            direction: Vec3::Z, // Forward in 3D (usually -Z in Bevy, but Z is common default)
            max_distance: 10.0,
            color: Color::srgb(1.0, 0.0, 0.0),
            show_hit: true,
        }
    }
}

/// System to draw raycast gizmos and optionally visualize hits
fn draw_raycast_gizmos(
    mut gizmos: Gizmos,
    query: Query<(Entity, &RaycastVisualizer, &GlobalTransform)>,
    rapier_context: Res<RapierContext>,
    rapier_context_2d: Res<RapierContext2D>,
) {
    for (_entity, visualizer, global_transform) in query.iter() {
        if !visualizer.enabled {
            continue;
        }

        let transform = global_transform.compute_transform();
        let start = transform.translation + transform.rotation * visualizer.origin_offset;
        let dir = (transform.rotation * visualizer.direction).normalize_or_zero();
        let end = start + dir * visualizer.max_distance;

        // Draw the ray
        gizmos.line(start, end, visualizer.color);

        if visualizer.show_hit {
            if visualizer.is_2d {
                // 2D Raycast
                let start_2d = Vec2::new(start.x, start.y);
                let dir_2d = Vec2::new(dir.x, dir.y).normalize_or_zero();

                if let Some((_entity, toi)) = rapier_context_2d.cast_ray(
                    start_2d,
                    dir_2d,
                    visualizer.max_distance,
                    true,
                    QueryFilter2D::default(),
                ) {
                    let hit_point = start + dir * toi;
                    gizmos.circle_2d(Vec2::new(hit_point.x, hit_point.y), 0.1, visualizer.color);
                }
            } else {
                // 3D Raycast
                if let Some((_entity, toi)) = rapier_context.cast_ray(
                    start,
                    dir,
                    visualizer.max_distance,
                    true,
                    QueryFilter::default(),
                ) {
                    let hit_point = start + dir * toi;
                    gizmos.sphere(hit_point, Quat::IDENTITY, 0.1, visualizer.color);
                }
            }
        }
    }
}

/// Component to mark an entity as controlled by the player (2D)
#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct PlayerController2D {
    pub speed: f32,
    pub jump_force: f32,
    pub coyote_time: f32,
    pub jump_buffer_time: f32,
    pub gravity_scale: f32,

    // Internal state
    #[reflect(ignore)]
    pub coyote_timer: f32,
    #[reflect(ignore)]
    pub jump_buffer_timer: f32,
    #[reflect(ignore)]
    pub is_grounded: bool,
    #[reflect(ignore)]
    pub vertical_velocity: f32,
}

impl Default for PlayerController2D {
    fn default() -> Self {
        Self {
            speed: 200.0,
            jump_force: 300.0,
            coyote_time: 0.1,
            jump_buffer_time: 0.1,
            gravity_scale: 1.0,
            coyote_timer: 0.0,
            jump_buffer_timer: 0.0,
            is_grounded: false,
            vertical_velocity: 0.0,
        }
    }
}

/// 3D Player controller system - WASD movement
fn player_controller_3d(
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut query: Query<(&PlayerController3D, &mut Transform)>,
) {
    for (controller, mut transform) in query.iter_mut() {
        let speed = if controller.speed > 0.0 {
            controller.speed
        } else {
            5.0
        };
        let mut direction = Vec3::ZERO;

        if keyboard.pressed(KeyCode::KeyW) {
            direction.z -= 1.0;
        }
        if keyboard.pressed(KeyCode::KeyS) {
            direction.z += 1.0;
        }
        if keyboard.pressed(KeyCode::KeyA) {
            direction.x -= 1.0;
        }
        if keyboard.pressed(KeyCode::KeyD) {
            direction.x += 1.0;
        }
        if keyboard.pressed(KeyCode::Space) {
            direction.y += 1.0;
        }
        if keyboard.pressed(KeyCode::ShiftLeft) {
            direction.y -= 1.0;
        }

        if direction.length_squared() > 0.0 {
            direction = direction.normalize();
            transform.translation += direction * speed * time.delta_seconds();
        }
    }
}

/// 2D Player controller system - Arrow keys or WASD movement
fn player_controller_2d(
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut query: Query<(Entity, &mut PlayerController2D, &mut Transform)>,
    rapier_context: Res<RapierContext2D>,
) {
    let dt = time.delta_seconds();

    for (entity, mut controller, mut transform) in query.iter_mut() {
        // 1. Ground Detection
        let ray_origin = Vec2::new(transform.translation.x, transform.translation.y - 16.0); // Assuming ~32px height
        let ray_dir = Vec2::NEG_Y;
        let ray_dist = 5.0;

        // Filter out the player's own collider
        let filter = QueryFilter2D::default().exclude_collider(entity);

        let is_grounded = if let Some((_, toi)) =
            rapier_context.cast_ray(ray_origin, ray_dir, ray_dist, true, filter)
        {
            toi < 1.0 // Close enough to be grounded
        } else {
            false
        };

        controller.is_grounded = is_grounded;

        // 2. Coyote Time
        if is_grounded {
            controller.coyote_timer = controller.coyote_time;
            controller.vertical_velocity = 0.0; // Reset vertical velocity when grounded
        } else {
            controller.coyote_timer -= dt;
        }

        // 3. Jump Buffering
        if keyboard.just_pressed(KeyCode::Space)
            || keyboard.just_pressed(KeyCode::ArrowUp)
            || keyboard.just_pressed(KeyCode::KeyW)
        {
            controller.jump_buffer_timer = controller.jump_buffer_time;
        } else {
            controller.jump_buffer_timer -= dt;
        }

        // 4. Jump Logic
        if controller.jump_buffer_timer > 0.0 && controller.coyote_timer > 0.0 {
            controller.vertical_velocity = controller.jump_force;
            controller.jump_buffer_timer = 0.0; // Consume jump
            controller.coyote_timer = 0.0; // Consume coyote time
        }

        // 5. Variable Jump Height
        if (keyboard.just_released(KeyCode::Space)
            || keyboard.just_released(KeyCode::ArrowUp)
            || keyboard.just_released(KeyCode::KeyW))
            && controller.vertical_velocity > 0.0
        {
            controller.vertical_velocity *= 0.5; // Cut jump short
        }

        // 6. Gravity
        if !is_grounded {
            controller.vertical_velocity -= 980.0 * controller.gravity_scale * dt;
        }

        // 7. Horizontal Movement
        let mut direction = 0.0;
        if keyboard.pressed(KeyCode::ArrowLeft) || keyboard.pressed(KeyCode::KeyA) {
            direction -= 1.0;
        }
        if keyboard.pressed(KeyCode::ArrowRight) || keyboard.pressed(KeyCode::KeyD) {
            direction += 1.0;
        }

        // Apply Movement
        transform.translation.x += direction * controller.speed * dt;
        transform.translation.y += controller.vertical_velocity * dt;
    }
}

/// Component for a smooth 2D camera follow
#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct CameraFollow2D {
    pub target: Option<Entity>,
    pub offset: Vec2,
    pub smooth_speed: f32,
    pub deadzone: Vec2,
}

impl Default for CameraFollow2D {
    fn default() -> Self {
        Self {
            target: None,
            offset: Vec2::ZERO,
            smooth_speed: 5.0,
            deadzone: Vec2::new(1.0, 1.0),
        }
    }
}

/// System to make the camera follow a target in 2D
fn camera_follow_2d(
    time: Res<Time>,
    mut camera_query: Query<(&CameraFollow2D, &mut Transform), Without<PlayerController2D>>,
    target_query: Query<&GlobalTransform>,
) {
    let dt = time.delta_seconds();

    for (follow, mut camera_transform) in camera_query.iter_mut() {
        if let Some(target_entity) = follow.target {
            if let Ok(target_transform) = target_query.get(target_entity) {
                let target_pos = target_transform.translation();
                let desired_pos = Vec3::new(
                    target_pos.x + follow.offset.x,
                    target_pos.y + follow.offset.y,
                    camera_transform.translation.z,
                );
                // Deadzone check (simplified: if distance > deadzone, move)
                let delta = desired_pos - camera_transform.translation;

                if delta.x.abs() > follow.deadzone.x || delta.y.abs() > follow.deadzone.y {
                    // Smooth Damping
                    camera_transform.translation = camera_transform
                        .translation
                        .lerp(desired_pos, follow.smooth_speed * dt);
                }
            }
        }
    }
}

/// Component for parallax background layers
#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct ParallaxLayer {
    pub speed_multiplier: Vec2,
    pub repeat_x: bool,
    pub layer_width: f32,
    // Internal state for infinite scrolling
    #[reflect(ignore)]
    pub start_pos: Vec2,
    #[reflect(ignore)]
    pub initialized: bool,
}

impl Default for ParallaxLayer {
    fn default() -> Self {
        Self {
            speed_multiplier: Vec2::new(0.5, 0.5),
            repeat_x: false,
            layer_width: 1000.0, // Default large width
            start_pos: Vec2::ZERO,
            initialized: false,
        }
    }
}

fn parallax_system(
    mut query: Query<(&mut Transform, &mut ParallaxLayer)>,
    camera_query: Query<&Transform, (With<Camera>, Without<ParallaxLayer>)>,
) {
    if let Ok(camera_transform) = camera_query.get_single() {
        let camera_pos = camera_transform.translation.truncate();

        for (mut transform, mut layer) in query.iter_mut() {
            if !layer.initialized {
                layer.start_pos = transform.translation.truncate();
                layer.initialized = true;
            }

            let dist_x = camera_pos.x * layer.speed_multiplier.x;
            let dist_y = camera_pos.y * layer.speed_multiplier.y;

            let new_pos_x = layer.start_pos.x + dist_x;
            let new_pos_y = layer.start_pos.y + dist_y;

            // Infinite scrolling logic for X axis
            if layer.repeat_x && layer.layer_width > 0.0 {
                let temp_x = camera_pos.x * (1.0 - layer.speed_multiplier.x);
                if temp_x > layer.start_pos.x + layer.layer_width {
                    layer.start_pos.x += layer.layer_width;
                } else if temp_x < layer.start_pos.x - layer.layer_width {
                    layer.start_pos.x -= layer.layer_width;
                }
            }

            transform.translation.x = new_pos_x;
            transform.translation.y = new_pos_y;
        }
    }
}

/// Component to manage animation states based on character movement
#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct AnimationStateMachine {
    pub idle_anim: String,
    pub run_anim: String,
    pub jump_anim: String,
    pub fall_anim: String,
    #[reflect(ignore)]
    pub current_state: String,
}

impl Default for AnimationStateMachine {
    fn default() -> Self {
        Self {
            idle_anim: "Idle".to_string(),
            run_anim: "Run".to_string(),
            jump_anim: "Jump".to_string(),
            fall_anim: "Fall".to_string(),
            current_state: String::new(),
        }
    }
}

fn animation_state_machine_system(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut query: Query<(
        &PlayerController2D,
        &mut AnimationStateMachine,
        &mut crate::editor::animation::AnimationPlayer,
        &mut Transform,
    )>,
) {
    for (controller, mut state_machine, mut player, mut transform) in query.iter_mut() {
        let mut new_state = state_machine.idle_anim.clone();
        let mut is_moving_horizontally = false;

        // Check horizontal input
        if keyboard.pressed(KeyCode::ArrowLeft) || keyboard.pressed(KeyCode::KeyA) {
            transform.scale.x = -1.0 * transform.scale.x.abs(); // Face left
            is_moving_horizontally = true;
        } else if keyboard.pressed(KeyCode::ArrowRight) || keyboard.pressed(KeyCode::KeyD) {
            transform.scale.x = 1.0 * transform.scale.x.abs(); // Face right
            is_moving_horizontally = true;
        }

        // Determine state
        if !controller.is_grounded {
            if controller.vertical_velocity > 0.0 {
                new_state = state_machine.jump_anim.clone();
            } else {
                new_state = state_machine.fall_anim.clone();
            }
        } else if is_moving_horizontally {
            new_state = state_machine.run_anim.clone();
        } else {
            new_state = state_machine.idle_anim.clone();
        }

        // Transition
        if state_machine.current_state != new_state {
            state_machine.current_state = new_state.clone();
            player.play(&new_state);
        }
    }
}
