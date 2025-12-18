use crate::editor::{EditorState, EditorView};
use bevy::input::mouse::{MouseMotion, MouseWheel};
use bevy::prelude::*;

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum CameraMode {
    Orbit,
    Fly,
}

#[derive(Component)]
pub struct EditorCamera {
    pub radius: f32,
    pub focus: Vec3,
    pub orbit_sensitivity: f32,
    pub pan_sensitivity: f32,
    pub zoom_sensitivity: f32,
    pub fly_speed: f32,
    pub mode: CameraMode,
    pub last_3d_rotation: Option<Quat>,
}

impl Default for EditorCamera {
    fn default() -> Self {
        Self {
            radius: 10.0,
            focus: Vec3::ZERO,
            orbit_sensitivity: 0.5,
            pan_sensitivity: 0.5,
            zoom_sensitivity: 0.5,
            fly_speed: 10.0,
            mode: CameraMode::Orbit,
            last_3d_rotation: None,
        }
    }
}

pub fn camera_controller(
    mut mouse_motion_events: EventReader<MouseMotion>,
    mut mouse_wheel_events: EventReader<MouseWheel>,
    mouse_button_input: Res<ButtonInput<MouseButton>>,
    key_input: Res<ButtonInput<KeyCode>>,
    mut commands: Commands,
    mut query: Query<(Entity, &mut Transform, &mut EditorCamera, &mut Projection)>,
    transform_query: Query<&Transform, Without<EditorCamera>>, // Query for target entities
    mut editor_state: ResMut<EditorState>,                     // Mutable to clear focus_request
    time: Res<Time>,
) {
    let mut delta = Vec2::ZERO;
    for event in mouse_motion_events.read() {
        delta += event.delta;
    }

    let mut zoom = 0.0;
    for event in mouse_wheel_events.read() {
        zoom += event.y;
    }

    for (entity, mut transform, mut camera, mut projection) in query.iter_mut() {
        // Handle Focus Request
        if let Some(target_entity) = editor_state.focus_request {
            if let Ok(target_transform) = transform_query.get(target_entity) {
                camera.focus = target_transform.translation;

                // Different handling for 2D vs 3D
                match editor_state.active_view {
                    EditorView::View2D => {
                        // For 2D, position camera directly above target and zoom in
                        transform.translation.x = target_transform.translation.x;
                        transform.translation.y = target_transform.translation.y;
                        camera.focus.x = target_transform.translation.x;
                        camera.focus.y = target_transform.translation.y;
                        // Set zoom to show sprite properly
                        if let Projection::Orthographic(ref mut ortho) = *projection {
                            ortho.scale = 0.2; // Good zoom level for sprites
                        }
                    }
                    _ => {
                        // For 3D, move camera to a reasonable distance
                        let offset = transform.forward() * -camera.radius;
                        transform.translation = camera.focus + offset;
                        transform.look_at(camera.focus, Vec3::Y);
                    }
                }
            }
            // Clear request
            editor_state.focus_request = None;
        }

        // Handle View Switching (2D <-> 3D)
        match editor_state.active_view {
            EditorView::View2D => {
                if let Projection::Perspective(_) = *projection {
                    // Switching to 2D: Save 3D rotation
                    camera.last_3d_rotation = Some(transform.rotation);

                    *projection = Projection::Orthographic(OrthographicProjection {
                        scale: 0.5, // Better initial zoom for 2D
                        scaling_mode: bevy::render::camera::ScalingMode::WindowSize(1.0),
                        ..default()
                    });
                    // Reset orientation for 2D - looking down -Z axis
                    transform.rotation = Quat::IDENTITY;
                    transform.translation.z = 100.0;
                    transform.translation.x = 0.0;
                    transform.translation.y = 0.0;
                    camera.focus.x = 0.0;
                    camera.focus.y = 0.0;

                    // Switch to Camera2d
                    commands
                        .entity(entity)
                        .remove::<Camera3d>()
                        .insert(Camera2d::default())
                        .insert(bevy::render::camera::CameraRenderGraph::new(
                            bevy::core_pipeline::core_2d::graph::Core2d,
                        ));
                }

                // 2D Controls (Pan & Zoom)
                let mut _any_change = false;

                // Pan (Right or Middle Click)
                if (mouse_button_input.pressed(MouseButton::Right)
                    || mouse_button_input.pressed(MouseButton::Middle))
                    && delta != Vec2::ZERO
                {
                    let sensitivity = camera.pan_sensitivity * 2.0 * time.delta_seconds();
                    transform.translation.x -= delta.x * sensitivity * 100.0;
                    transform.translation.y += delta.y * sensitivity * 100.0;
                    camera.focus.x = transform.translation.x;
                    camera.focus.y = transform.translation.y;
                    _any_change = true;
                }

                // Zoom (Scroll) - Much faster zoom
                if zoom != 0.0 {
                    if let Projection::Orthographic(ref mut ortho) = *projection {
                        ortho.scale -= zoom * 0.1; // 100x faster zoom
                        ortho.scale = ortho.scale.clamp(0.05, 5.0); // Wider range
                        _any_change = true;
                    }
                }
            }
            EditorView::View3D => {
                if let Projection::Orthographic(_) = *projection {
                    // Switching to 3D
                    *projection = Projection::Perspective(PerspectiveProjection::default());

                    // Restore 3D orientation if available
                    if let Some(rotation) = camera.last_3d_rotation {
                        transform.rotation = rotation;
                        // Position camera based on focus and rotation
                        let offset = rotation * Vec3::Z * camera.radius;
                        transform.translation = camera.focus + offset;
                    } else {
                        // Default restore
                        transform.look_at(camera.focus, Vec3::Y);
                    }

                    // Switch to Camera3d
                    commands
                        .entity(entity)
                        .remove::<Camera2d>()
                        .insert(Camera3d::default())
                        .insert(bevy::render::camera::CameraRenderGraph::new(
                            bevy::core_pipeline::core_3d::graph::Core3d,
                        ));
                }

                // Toggle Mode (Orbit/Fly)
                if key_input.just_pressed(KeyCode::KeyC) {
                    camera.mode = match camera.mode {
                        CameraMode::Orbit => CameraMode::Fly,
                        CameraMode::Fly => CameraMode::Orbit,
                    };
                    println!("Camera Mode: {:?}", camera.mode);
                }

                match camera.mode {
                    CameraMode::Orbit => {
                        let mut _any_change = false;

                        // Orbit (Right Click)
                        if mouse_button_input.pressed(MouseButton::Right) && delta != Vec2::ZERO {
                            let sensitivity = camera.orbit_sensitivity * time.delta_seconds();
                            let yaw = -delta.x * sensitivity;
                            let pitch = -delta.y * sensitivity;

                            // Rotate around focus
                            let rotation =
                                Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch);
                            let offset = transform.translation - camera.focus;
                            let new_offset = rotation * offset;
                            transform.translation = camera.focus + new_offset;
                            transform.look_at(camera.focus, Vec3::Y);
                            _any_change = true;
                        }

                        // Pan (Middle Click)
                        if mouse_button_input.pressed(MouseButton::Middle) && delta != Vec2::ZERO {
                            let sensitivity = camera.pan_sensitivity * time.delta_seconds();
                            let right = transform.right();
                            let up = transform.up();
                            let pan =
                                (right * -delta.x * sensitivity) + (up * delta.y * sensitivity);
                            camera.focus += pan;
                            transform.translation += pan;
                            _any_change = true;
                        }

                        // Zoom (Scroll)
                        if zoom != 0.0 {
                            let sensitivity = camera.zoom_sensitivity;
                            let forward = transform.forward();
                            let zoom_vec = forward * zoom * sensitivity;
                            transform.translation += zoom_vec;
                            _any_change = true;
                        }
                    }
                    CameraMode::Fly => {
                        // Fly Logic (Right Click to look)
                        if mouse_button_input.pressed(MouseButton::Right) {
                            // Rotate
                            let sensitivity = 0.003;
                            let (mut yaw, mut pitch, _roll) =
                                transform.rotation.to_euler(EulerRot::YXZ);
                            yaw -= delta.x * sensitivity;
                            pitch -= delta.y * sensitivity;
                            transform.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.0);

                            // Move
                            let mut velocity = Vec3::ZERO;
                            let speed = camera.fly_speed * time.delta_seconds();
                            let local_z = transform.local_z();
                            let local_x = transform.local_x();
                            let local_y = transform.local_y();

                            if key_input.pressed(KeyCode::KeyW) {
                                velocity -= local_z * speed;
                            }
                            if key_input.pressed(KeyCode::KeyS) {
                                velocity += local_z * speed;
                            }
                            if key_input.pressed(KeyCode::KeyA) {
                                velocity -= local_x * speed;
                            }
                            if key_input.pressed(KeyCode::KeyD) {
                                velocity += local_x * speed;
                            }
                            if key_input.pressed(KeyCode::KeyE) {
                                velocity += local_y * speed;
                            }
                            if key_input.pressed(KeyCode::KeyQ) {
                                velocity -= local_y * speed;
                            }

                            transform.translation += velocity;

                            // Update focus so switching back to orbit feels natural
                            camera.focus =
                                transform.translation + transform.forward() * camera.radius;
                        }
                    }
                }
            }
            _ => {} // Script view, do nothing
        }
    }
}
#[derive(Component, Clone, Debug)]
pub struct CameraSettings {
    pub pixel_perfect: bool,
    pub zoom: f32,
}

impl Default for CameraSettings {
    fn default() -> Self {
        Self {
            pixel_perfect: false,
            zoom: 1.0,
        }
    }
}

pub fn camera_settings_system(
    mut query: Query<(&mut Projection, &CameraSettings), Changed<CameraSettings>>,
    mut images: ResMut<Assets<Image>>,
) {
    for (mut projection, settings) in query.iter_mut() {
        if let Projection::Orthographic(ref mut ortho) = *projection {
            if settings.pixel_perfect {
                // Enforce integer scaling for true pixel perfect rendering
                // Round zoom to nearest integer, minimum 1.0
                let integer_zoom = settings.zoom.round().max(1.0);
                ortho.scaling_mode =
                    bevy::render::camera::ScalingMode::WindowSize(1.0 / integer_zoom);

                // Set all images to Nearest Neighbor
                for (_, image) in images.iter_mut() {
                    image.sampler = bevy::render::texture::ImageSampler::nearest();
                }
            } else {
                // Smooth scaling
                ortho.scaling_mode =
                    bevy::render::camera::ScalingMode::WindowSize(1.0 / settings.zoom);

                // Set all images to Linear (Smooth)
                for (_, image) in images.iter_mut() {
                    image.sampler = bevy::render::texture::ImageSampler::linear();
                }
            }
            ortho.scale = 1.0; // Reset scale as we handle zoom via WindowSize
        }
    }
}

pub fn apply_texture_filtering_on_load(
    mut events: EventReader<AssetEvent<Image>>,
    mut images: ResMut<Assets<Image>>,
    query: Query<&CameraSettings>,
) {
    // Only proceed if we have a camera with settings
    let Ok(settings) = query.get_single() else {
        return;
    };

    for event in events.read() {
        if let AssetEvent::Added { id } = event {
            if let Some(image) = images.get_mut(*id) {
                if settings.pixel_perfect {
                    image.sampler = bevy::render::texture::ImageSampler::nearest();
                } else {
                    image.sampler = bevy::render::texture::ImageSampler::linear();
                }
            }
        }
    }
}
