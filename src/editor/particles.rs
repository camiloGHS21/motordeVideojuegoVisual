// Particle System - Visual effects with particle emitters
// Similar to Unity Particle System / Godot CPUParticles

use bevy::prelude::*;
use bevy_egui::egui;
use rand::Rng;
use serde::{Deserialize, Serialize};

// ============================================================================
// PARTICLE EMITTER COMPONENT
// ============================================================================

/// Emits particles from an entity
#[derive(Component)]
pub struct ParticleEmitter {
    pub config: ParticleConfig,
    pub active: bool,
    pub particles: Vec<Particle>,
    pub emission_timer: f32,
    pub elapsed: f32,
}

impl Default for ParticleEmitter {
    fn default() -> Self {
        Self {
            config: ParticleConfig::default(),
            active: true,
            particles: Vec::with_capacity(1000),
            emission_timer: 0.0,
            elapsed: 0.0,
        }
    }
}

/// Configuration for particle behavior
#[derive(Clone, Serialize, Deserialize)]
pub struct ParticleConfig {
    // Emission
    pub emission_rate: f32, // particles per second
    pub burst_count: u32,   // particles per burst
    pub max_particles: usize,
    pub duration: f32, // 0 = infinite
    pub looping: bool,

    // Lifetime
    pub lifetime_min: f32,
    pub lifetime_max: f32,

    // Shape
    pub shape: EmitterShape,

    // Initial velocity
    pub velocity_min: Vec3,
    pub velocity_max: Vec3,

    // Size
    pub size_start: f32,
    pub size_end: f32,

    // Color (simple start/end)
    pub color_start: Color,
    pub color_end: Color,

    // Color over lifetime (gradient)
    pub color_gradient: Option<ColorGradient>,

    // Physics
    pub gravity: Vec3,
    pub drag: f32,

    // Rotation
    pub rotation_speed: f32,

    // Rendering
    pub blend_mode: BlendMode,
    pub sprite: Option<String>,
}

/// A color gradient with multiple stops
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct ColorGradient {
    /// List of (time, color) pairs where time is 0.0-1.0
    pub stops: Vec<(f32, Color)>,
}

impl ColorGradient {
    /// Create a new gradient with start and end colors
    pub fn new(start: Color, end: Color) -> Self {
        Self {
            stops: vec![(0.0, start), (1.0, end)],
        }
    }

    /// Add a color stop at the given time (0.0-1.0)
    pub fn add_stop(&mut self, time: f32, color: Color) {
        self.stops.push((time.clamp(0.0, 1.0), color));
        self.stops.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    }

    /// Sample the gradient at the given time (0.0-1.0)
    pub fn sample(&self, t: f32) -> Color {
        if self.stops.is_empty() {
            return Color::WHITE;
        }
        if self.stops.len() == 1 {
            return self.stops[0].1;
        }

        let t = t.clamp(0.0, 1.0);

        // Find surrounding stops
        let mut prev_stop = &self.stops[0];
        let mut next_stop = &self.stops[self.stops.len() - 1];

        for i in 0..self.stops.len() - 1 {
            if self.stops[i].0 <= t && self.stops[i + 1].0 >= t {
                prev_stop = &self.stops[i];
                next_stop = &self.stops[i + 1];
                break;
            }
        }

        // Handle edge cases
        if t <= prev_stop.0 {
            return prev_stop.1;
        }
        if t >= next_stop.0 {
            return next_stop.1;
        }

        // Interpolate
        let local_t = (t - prev_stop.0) / (next_stop.0 - prev_stop.0);
        lerp_color(prev_stop.1, next_stop.1, local_t)
    }
}

impl Default for ParticleConfig {
    fn default() -> Self {
        Self {
            emission_rate: 10.0,
            burst_count: 0,
            max_particles: 1000,
            duration: 0.0,
            looping: true,
            lifetime_min: 1.0,
            lifetime_max: 2.0,
            shape: EmitterShape::Point,
            velocity_min: Vec3::new(-1.0, 2.0, -1.0),
            velocity_max: Vec3::new(1.0, 4.0, 1.0),
            size_start: 0.2,
            size_end: 0.0,
            color_start: Color::srgba(1.0, 1.0, 1.0, 1.0),
            color_end: Color::srgba(1.0, 1.0, 1.0, 0.0),
            color_gradient: None,
            gravity: Vec3::new(0.0, -9.8, 0.0),
            drag: 0.1,
            rotation_speed: 0.0,
            blend_mode: BlendMode::Additive,
            sprite: None,
        }
    }
}

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Default)]
pub enum EmitterShape {
    #[default]
    Point,
    Sphere {
        radius: f32,
    },
    Hemisphere {
        radius: f32,
    },
    Box {
        size: Vec3,
    },
    Cone {
        angle: f32,
        radius: f32,
    },
    Circle {
        radius: f32,
    },
    Rectangle {
        width: f32,
        height: f32,
    },
    Edge {
        length: f32,
    },
}

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Default)]
pub enum BlendMode {
    #[default]
    Additive,
    Alpha,
    Multiply,
}

// ============================================================================
// INDIVIDUAL PARTICLE
// ============================================================================

#[derive(Clone)]
pub struct Particle {
    pub position: Vec3,
    pub velocity: Vec3,
    pub lifetime: f32,
    pub max_lifetime: f32,
    pub size: f32,
    pub rotation: f32,
    pub color: Color,
}

impl Particle {
    pub fn progress(&self) -> f32 {
        1.0 - (self.lifetime / self.max_lifetime)
    }
}

// ============================================================================
// PARTICLE PRESETS
// ============================================================================

impl ParticleConfig {
    pub fn fire() -> Self {
        Self {
            emission_rate: 50.0,
            max_particles: 500,
            lifetime_min: 0.5,
            lifetime_max: 1.5,
            velocity_min: Vec3::new(-0.3, 1.0, -0.3),
            velocity_max: Vec3::new(0.3, 3.0, 0.3),
            size_start: 0.3,
            size_end: 0.0,
            color_start: Color::srgba(1.0, 0.6, 0.1, 1.0),
            color_end: Color::srgba(1.0, 0.0, 0.0, 0.0),
            gravity: Vec3::new(0.0, 1.0, 0.0),
            drag: 0.5,
            ..default()
        }
    }

    pub fn smoke() -> Self {
        Self {
            emission_rate: 20.0,
            max_particles: 200,
            lifetime_min: 2.0,
            lifetime_max: 4.0,
            velocity_min: Vec3::new(-0.5, 0.5, -0.5),
            velocity_max: Vec3::new(0.5, 1.5, 0.5),
            size_start: 0.2,
            size_end: 1.0,
            color_start: Color::srgba(0.5, 0.5, 0.5, 0.8),
            color_end: Color::srgba(0.3, 0.3, 0.3, 0.0),
            gravity: Vec3::new(0.0, 0.2, 0.0),
            drag: 0.8,
            blend_mode: BlendMode::Alpha,
            ..default()
        }
    }

    pub fn sparks() -> Self {
        Self {
            emission_rate: 100.0,
            max_particles: 500,
            lifetime_min: 0.2,
            lifetime_max: 0.5,
            velocity_min: Vec3::new(-3.0, 1.0, -3.0),
            velocity_max: Vec3::new(3.0, 5.0, 3.0),
            size_start: 0.05,
            size_end: 0.02,
            color_start: Color::srgba(1.0, 0.9, 0.5, 1.0),
            color_end: Color::srgba(1.0, 0.5, 0.0, 0.0),
            gravity: Vec3::new(0.0, -15.0, 0.0),
            drag: 0.0,
            ..default()
        }
    }

    pub fn snow() -> Self {
        Self {
            emission_rate: 30.0,
            max_particles: 500,
            lifetime_min: 3.0,
            lifetime_max: 5.0,
            shape: EmitterShape::Box {
                size: Vec3::new(10.0, 0.0, 10.0),
            },
            velocity_min: Vec3::new(-0.2, -1.0, -0.2),
            velocity_max: Vec3::new(0.2, -0.5, 0.2),
            size_start: 0.05,
            size_end: 0.05,
            color_start: Color::srgba(1.0, 1.0, 1.0, 1.0),
            color_end: Color::srgba(1.0, 1.0, 1.0, 0.0),
            gravity: Vec3::ZERO,
            drag: 0.0,
            blend_mode: BlendMode::Alpha,
            ..default()
        }
    }

    pub fn explosion() -> Self {
        Self {
            emission_rate: 0.0,
            burst_count: 100,
            max_particles: 200,
            looping: false,
            duration: 0.1,
            lifetime_min: 0.5,
            lifetime_max: 1.0,
            shape: EmitterShape::Sphere { radius: 0.1 },
            velocity_min: Vec3::new(-5.0, -5.0, -5.0),
            velocity_max: Vec3::new(5.0, 5.0, 5.0),
            size_start: 0.3,
            size_end: 0.0,
            color_start: Color::srgba(1.0, 0.8, 0.2, 1.0),
            color_end: Color::srgba(1.0, 0.2, 0.0, 0.0),
            gravity: Vec3::new(0.0, -5.0, 0.0),
            drag: 0.3,
            ..default()
        }
    }
}

// ============================================================================
// PARTICLE SIMULATION SYSTEM
// ============================================================================

pub fn particle_simulation_system(
    time: Res<Time>,
    mut query: Query<(&mut ParticleEmitter, &GlobalTransform)>,
) {
    let dt = time.delta_seconds();
    let mut rng = rand::thread_rng();

    for (mut emitter, transform) in query.iter_mut() {
        if !emitter.active {
            continue;
        }

        let spawn_pos = transform.translation();

        // Clone config values we need to avoid borrow issues
        let config_clone = emitter.config.clone();
        let max_particles = config_clone.max_particles;
        let emission_rate = config_clone.emission_rate;
        let duration = config_clone.duration;
        let looping = config_clone.looping;
        let gravity = config_clone.gravity;
        let drag = config_clone.drag;
        let size_start = config_clone.size_start;
        let size_end = config_clone.size_end;
        let color_start = config_clone.color_start;
        let color_end = config_clone.color_end;

        // Update elapsed time
        emitter.elapsed += dt;

        // Check duration
        if duration > 0.0 && emitter.elapsed > duration {
            if looping {
                emitter.elapsed = 0.0;
            } else {
                emitter.active = false;
            }
        }

        // Emit new particles
        if emitter.particles.len() < max_particles {
            emitter.emission_timer += dt * emission_rate;

            while emitter.emission_timer >= 1.0 && emitter.particles.len() < max_particles {
                emitter.emission_timer -= 1.0;
                spawn_particle(&mut emitter.particles, &config_clone, spawn_pos, &mut rng);
            }
        }

        // Update existing particles
        emitter.particles.retain_mut(|particle| {
            particle.lifetime -= dt;

            if particle.lifetime <= 0.0 {
                return false;
            }

            // Apply physics
            particle.velocity += gravity * dt;
            particle.velocity *= 1.0 - drag * dt;
            particle.position += particle.velocity * dt;

            // Interpolate size and color
            let t = particle.progress();
            particle.size = size_start + (size_end - size_start) * t;

            // Use gradient if available, otherwise use start/end colors
            if let Some(ref gradient) = config_clone.color_gradient {
                particle.color = gradient.sample(t);
            } else {
                particle.color = lerp_color(color_start, color_end, t);
            }

            true
        });
    }
}

fn spawn_particle(
    particles: &mut Vec<Particle>,
    config: &ParticleConfig,
    base_pos: Vec3,
    rng: &mut impl Rng,
) {
    let offset = match config.shape {
        EmitterShape::Point => Vec3::ZERO,
        EmitterShape::Sphere { radius } => {
            let theta = rng.gen::<f32>() * std::f32::consts::TAU;
            let phi = rng.gen::<f32>() * std::f32::consts::PI;
            let r = rng.gen::<f32>() * radius;
            Vec3::new(
                r * theta.sin() * phi.cos(),
                r * phi.sin(),
                r * theta.cos() * phi.cos(),
            )
        }
        EmitterShape::Hemisphere { radius } => {
            // Only positive Y (upper hemisphere)
            let theta = rng.gen::<f32>() * std::f32::consts::TAU;
            let phi = rng.gen::<f32>() * std::f32::consts::FRAC_PI_2; // 0 to PI/2
            let r = rng.gen::<f32>() * radius;
            Vec3::new(
                r * theta.sin() * phi.cos(),
                r * phi.sin().abs(), // Always positive
                r * theta.cos() * phi.cos(),
            )
        }
        EmitterShape::Box { size } => Vec3::new(
            (rng.gen::<f32>() - 0.5) * size.x,
            (rng.gen::<f32>() - 0.5) * size.y,
            (rng.gen::<f32>() - 0.5) * size.z,
        ),
        EmitterShape::Cone { angle, radius } => {
            let theta = rng.gen::<f32>() * std::f32::consts::TAU;
            let r = rng.gen::<f32>() * radius;
            let _ = angle; // Angle affects velocity direction, not position
            Vec3::new(r * theta.cos(), 0.0, r * theta.sin())
        }
        EmitterShape::Circle { radius } => {
            let theta = rng.gen::<f32>() * std::f32::consts::TAU;
            let r = rng.gen::<f32>() * radius;
            Vec3::new(r * theta.cos(), 0.0, r * theta.sin())
        }
        EmitterShape::Rectangle { width, height } => {
            // 2D rectangle on XZ plane
            Vec3::new(
                (rng.gen::<f32>() - 0.5) * width,
                0.0,
                (rng.gen::<f32>() - 0.5) * height,
            )
        }
        EmitterShape::Edge { length } => {
            // Line along X axis
            Vec3::new((rng.gen::<f32>() - 0.5) * length, 0.0, 0.0)
        }
    };

    let velocity = Vec3::new(
        rng.gen_range(config.velocity_min.x..=config.velocity_max.x),
        rng.gen_range(config.velocity_min.y..=config.velocity_max.y),
        rng.gen_range(config.velocity_min.z..=config.velocity_max.z),
    );

    let lifetime = rng.gen_range(config.lifetime_min..=config.lifetime_max);

    particles.push(Particle {
        position: base_pos + offset,
        velocity,
        lifetime,
        max_lifetime: lifetime,
        size: config.size_start,
        rotation: 0.0,
        color: config.color_start,
    });
}

fn lerp_color(a: Color, b: Color, t: f32) -> Color {
    let a = a.to_srgba();
    let b = b.to_srgba();
    Color::srgba(
        a.red + (b.red - a.red) * t,
        a.green + (b.green - a.green) * t,
        a.blue + (b.blue - a.blue) * t,
        a.alpha + (b.alpha - a.alpha) * t,
    )
}

// ============================================================================
// PARTICLE RENDERING (Simple gizmo-based for now)
// ============================================================================

pub fn particle_render_gizmos(query: Query<&ParticleEmitter>, mut gizmos: Gizmos) {
    for emitter in query.iter() {
        for particle in &emitter.particles {
            let color = particle.color;
            gizmos.sphere(particle.position, Quat::IDENTITY, particle.size, color);
        }
    }
}

// ============================================================================
// PARTICLE EMITTER INSPECTOR UI
// ============================================================================

pub fn particle_inspector_ui(ui: &mut egui::Ui, emitter: &mut ParticleEmitter) {
    ui.collapsing("🌟 Particle Emitter", |ui| {
        ui.checkbox(&mut emitter.active, "Active");

        ui.separator();
        ui.label("Presets:");
        ui.horizontal(|ui| {
            if ui.button("🔥 Fire").clicked() {
                emitter.config = ParticleConfig::fire();
            }
            if ui.button("💨 Smoke").clicked() {
                emitter.config = ParticleConfig::smoke();
            }
            if ui.button("✨ Sparks").clicked() {
                emitter.config = ParticleConfig::sparks();
            }
        });
        ui.horizontal(|ui| {
            if ui.button("❄️ Snow").clicked() {
                emitter.config = ParticleConfig::snow();
            }
            if ui.button("💥 Explosion").clicked() {
                emitter.config = ParticleConfig::explosion();
                emitter.elapsed = 0.0;
            }
        });

        ui.separator();
        ui.label("Emission:");
        ui.horizontal(|ui| {
            ui.label("Rate:");
            ui.add(egui::DragValue::new(&mut emitter.config.emission_rate).speed(1.0));
        });
        ui.horizontal(|ui| {
            ui.label("Max:");
            ui.add(egui::DragValue::new(&mut emitter.config.max_particles).speed(10));
        });

        ui.separator();
        ui.label("Lifetime:");
        ui.horizontal(|ui| {
            ui.label("Min:");
            ui.add(egui::DragValue::new(&mut emitter.config.lifetime_min).speed(0.1));
            ui.label("Max:");
            ui.add(egui::DragValue::new(&mut emitter.config.lifetime_max).speed(0.1));
        });

        ui.separator();
        ui.label("Size:");
        ui.horizontal(|ui| {
            ui.label("Start:");
            ui.add(egui::DragValue::new(&mut emitter.config.size_start).speed(0.01));
            ui.label("End:");
            ui.add(egui::DragValue::new(&mut emitter.config.size_end).speed(0.01));
        });

        // Shape selection
        ui.separator();
        ui.label("Shape:");
        egui::ComboBox::from_label("")
            .selected_text(shape_name(&emitter.config.shape))
            .show_ui(ui, |ui| {
                if ui
                    .selectable_label(matches!(emitter.config.shape, EmitterShape::Point), "Point")
                    .clicked()
                {
                    emitter.config.shape = EmitterShape::Point;
                }
                if ui
                    .selectable_label(
                        matches!(emitter.config.shape, EmitterShape::Sphere { .. }),
                        "Sphere",
                    )
                    .clicked()
                {
                    emitter.config.shape = EmitterShape::Sphere { radius: 1.0 };
                }
                if ui
                    .selectable_label(
                        matches!(emitter.config.shape, EmitterShape::Hemisphere { .. }),
                        "Hemisphere",
                    )
                    .clicked()
                {
                    emitter.config.shape = EmitterShape::Hemisphere { radius: 1.0 };
                }
                if ui
                    .selectable_label(
                        matches!(emitter.config.shape, EmitterShape::Box { .. }),
                        "Box",
                    )
                    .clicked()
                {
                    emitter.config.shape = EmitterShape::Box { size: Vec3::ONE };
                }
                if ui
                    .selectable_label(
                        matches!(emitter.config.shape, EmitterShape::Cone { .. }),
                        "Cone",
                    )
                    .clicked()
                {
                    emitter.config.shape = EmitterShape::Cone {
                        angle: 45.0,
                        radius: 1.0,
                    };
                }
                if ui
                    .selectable_label(
                        matches!(emitter.config.shape, EmitterShape::Circle { .. }),
                        "Circle",
                    )
                    .clicked()
                {
                    emitter.config.shape = EmitterShape::Circle { radius: 1.0 };
                }
                if ui
                    .selectable_label(
                        matches!(emitter.config.shape, EmitterShape::Rectangle { .. }),
                        "Rectangle",
                    )
                    .clicked()
                {
                    emitter.config.shape = EmitterShape::Rectangle {
                        width: 1.0,
                        height: 1.0,
                    };
                }
                if ui
                    .selectable_label(
                        matches!(emitter.config.shape, EmitterShape::Edge { .. }),
                        "Edge",
                    )
                    .clicked()
                {
                    emitter.config.shape = EmitterShape::Edge { length: 2.0 };
                }
            });

        // Shape parameters
        match &mut emitter.config.shape {
            EmitterShape::Sphere { radius }
            | EmitterShape::Hemisphere { radius }
            | EmitterShape::Circle { radius } => {
                ui.horizontal(|ui| {
                    ui.label("Radius:");
                    ui.add(egui::DragValue::new(radius).speed(0.1));
                });
            }
            EmitterShape::Box { size } => {
                ui.horizontal(|ui| {
                    ui.label("Size X:");
                    ui.add(egui::DragValue::new(&mut size.x).speed(0.1));
                });
                ui.horizontal(|ui| {
                    ui.label("Size Y:");
                    ui.add(egui::DragValue::new(&mut size.y).speed(0.1));
                });
                ui.horizontal(|ui| {
                    ui.label("Size Z:");
                    ui.add(egui::DragValue::new(&mut size.z).speed(0.1));
                });
            }
            EmitterShape::Cone { angle, radius } => {
                ui.horizontal(|ui| {
                    ui.label("Angle:");
                    ui.add(egui::DragValue::new(angle).speed(1.0).suffix("°"));
                });
                ui.horizontal(|ui| {
                    ui.label("Radius:");
                    ui.add(egui::DragValue::new(radius).speed(0.1));
                });
            }
            EmitterShape::Rectangle { width, height } => {
                ui.horizontal(|ui| {
                    ui.label("Width:");
                    ui.add(egui::DragValue::new(width).speed(0.1));
                });
                ui.horizontal(|ui| {
                    ui.label("Height:");
                    ui.add(egui::DragValue::new(height).speed(0.1));
                });
            }
            EmitterShape::Edge { length } => {
                ui.horizontal(|ui| {
                    ui.label("Length:");
                    ui.add(egui::DragValue::new(length).speed(0.1));
                });
            }
            EmitterShape::Point => {}
        }

        // Color
        ui.separator();
        ui.label("Color:");

        let start_rgba = emitter.config.color_start.to_srgba();
        let end_rgba = emitter.config.color_end.to_srgba();
        let mut start_arr = [
            start_rgba.red,
            start_rgba.green,
            start_rgba.blue,
            start_rgba.alpha,
        ];
        let mut end_arr = [end_rgba.red, end_rgba.green, end_rgba.blue, end_rgba.alpha];

        ui.horizontal(|ui| {
            ui.label("Start:");
            if ui
                .color_edit_button_rgba_unmultiplied(&mut start_arr)
                .changed()
            {
                emitter.config.color_start =
                    Color::srgba(start_arr[0], start_arr[1], start_arr[2], start_arr[3]);
            }
        });
        ui.horizontal(|ui| {
            ui.label("End:");
            if ui
                .color_edit_button_rgba_unmultiplied(&mut end_arr)
                .changed()
            {
                emitter.config.color_end =
                    Color::srgba(end_arr[0], end_arr[1], end_arr[2], end_arr[3]);
            }
        });

        // Color gradient toggle
        let has_gradient = emitter.config.color_gradient.is_some();
        let mut use_gradient = has_gradient;
        if ui
            .checkbox(&mut use_gradient, "Use Color Gradient")
            .changed()
        {
            if use_gradient && !has_gradient {
                emitter.config.color_gradient = Some(ColorGradient::new(
                    emitter.config.color_start,
                    emitter.config.color_end,
                ));
            } else if !use_gradient {
                emitter.config.color_gradient = None;
            }
        }

        if let Some(gradient) = &mut emitter.config.color_gradient {
            ui.label(format!("Gradient stops: {}", gradient.stops.len()));
            if ui.button("Add Stop at 0.5").clicked() {
                let mid_color = gradient.sample(0.5);
                gradient.add_stop(0.5, mid_color);
            }
        }

        ui.separator();
        ui.label(format!("Particles: {}", emitter.particles.len()));
    });
}

fn shape_name(shape: &EmitterShape) -> &'static str {
    match shape {
        EmitterShape::Point => "Point",
        EmitterShape::Sphere { .. } => "Sphere",
        EmitterShape::Hemisphere { .. } => "Hemisphere",
        EmitterShape::Box { .. } => "Box",
        EmitterShape::Cone { .. } => "Cone",
        EmitterShape::Circle { .. } => "Circle",
        EmitterShape::Rectangle { .. } => "Rectangle",
        EmitterShape::Edge { .. } => "Edge",
    }
}

// ============================================================================
// PARTICLE PLUGIN
// ============================================================================

pub struct ParticlePlugin;

impl Plugin for ParticlePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (particle_simulation_system, particle_render_gizmos));
    }
}
