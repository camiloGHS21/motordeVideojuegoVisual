// Tweening System - Property interpolation for smooth animations
// Similar to DOTween / Godot Tween

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

// ============================================================================
// EASING FUNCTIONS
// ============================================================================

/// Easing function types
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Ease {
    #[default]
    Linear,
    // Quadratic
    QuadIn,
    QuadOut,
    QuadInOut,
    // Cubic
    CubicIn,
    CubicOut,
    CubicInOut,
    // Quartic
    QuartIn,
    QuartOut,
    QuartInOut,
    // Quintic
    QuintIn,
    QuintOut,
    QuintInOut,
    // Sine
    SineIn,
    SineOut,
    SineInOut,
    // Exponential
    ExpoIn,
    ExpoOut,
    ExpoInOut,
    // Circular
    CircIn,
    CircOut,
    CircInOut,
    // Bounce
    BounceIn,
    BounceOut,
    BounceInOut,
    // Elastic
    ElasticIn,
    ElasticOut,
    ElasticInOut,
    // Back (overshoot)
    BackIn,
    BackOut,
    BackInOut,
}

impl Ease {
    /// Apply the easing function to a normalized time value (0.0 - 1.0)
    pub fn apply(&self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Ease::Linear => t,
            // Quadratic
            Ease::QuadIn => t * t,
            Ease::QuadOut => 1.0 - (1.0 - t) * (1.0 - t),
            Ease::QuadInOut => {
                if t < 0.5 {
                    2.0 * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(2) / 2.0
                }
            }
            // Cubic
            Ease::CubicIn => t * t * t,
            Ease::CubicOut => 1.0 - (1.0 - t).powi(3),
            Ease::CubicInOut => {
                if t < 0.5 {
                    4.0 * t * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
                }
            }
            // Quartic
            Ease::QuartIn => t * t * t * t,
            Ease::QuartOut => 1.0 - (1.0 - t).powi(4),
            Ease::QuartInOut => {
                if t < 0.5 {
                    8.0 * t * t * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(4) / 2.0
                }
            }
            // Quintic
            Ease::QuintIn => t * t * t * t * t,
            Ease::QuintOut => 1.0 - (1.0 - t).powi(5),
            Ease::QuintInOut => {
                if t < 0.5 {
                    16.0 * t * t * t * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(5) / 2.0
                }
            }
            // Sine
            Ease::SineIn => 1.0 - (t * std::f32::consts::FRAC_PI_2).cos(),
            Ease::SineOut => (t * std::f32::consts::FRAC_PI_2).sin(),
            Ease::SineInOut => -(((t * std::f32::consts::PI).cos() - 1.0) / 2.0),
            // Exponential
            Ease::ExpoIn => {
                if t == 0.0 {
                    0.0
                } else {
                    2.0_f32.powf(10.0 * t - 10.0)
                }
            }
            Ease::ExpoOut => {
                if t == 1.0 {
                    1.0
                } else {
                    1.0 - 2.0_f32.powf(-10.0 * t)
                }
            }
            Ease::ExpoInOut => {
                if t == 0.0 {
                    0.0
                } else if t == 1.0 {
                    1.0
                } else if t < 0.5 {
                    2.0_f32.powf(20.0 * t - 10.0) / 2.0
                } else {
                    (2.0 - 2.0_f32.powf(-20.0 * t + 10.0)) / 2.0
                }
            }
            // Circular
            Ease::CircIn => 1.0 - (1.0 - t * t).sqrt(),
            Ease::CircOut => (1.0 - (t - 1.0).powi(2)).sqrt(),
            Ease::CircInOut => {
                if t < 0.5 {
                    (1.0 - (1.0 - (2.0 * t).powi(2)).sqrt()) / 2.0
                } else {
                    ((1.0 - (-2.0 * t + 2.0).powi(2)).sqrt() + 1.0) / 2.0
                }
            }
            // Bounce
            Ease::BounceIn => 1.0 - Self::bounce_out(1.0 - t),
            Ease::BounceOut => Self::bounce_out(t),
            Ease::BounceInOut => {
                if t < 0.5 {
                    (1.0 - Self::bounce_out(1.0 - 2.0 * t)) / 2.0
                } else {
                    (1.0 + Self::bounce_out(2.0 * t - 1.0)) / 2.0
                }
            }
            // Elastic
            Ease::ElasticIn => Self::elastic_in(t),
            Ease::ElasticOut => Self::elastic_out(t),
            Ease::ElasticInOut => {
                if t < 0.5 {
                    Self::elastic_in(2.0 * t) / 2.0
                } else {
                    (Self::elastic_out(2.0 * t - 1.0) + 1.0) / 2.0
                }
            }
            // Back
            Ease::BackIn => {
                let c1 = 1.70158;
                let c3 = c1 + 1.0;
                c3 * t * t * t - c1 * t * t
            }
            Ease::BackOut => {
                let c1 = 1.70158;
                let c3 = c1 + 1.0;
                1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
            }
            Ease::BackInOut => {
                let c1 = 1.70158;
                let c2 = c1 * 1.525;
                if t < 0.5 {
                    ((2.0 * t).powi(2) * ((c2 + 1.0) * 2.0 * t - c2)) / 2.0
                } else {
                    ((2.0 * t - 2.0).powi(2) * ((c2 + 1.0) * (t * 2.0 - 2.0) + c2) + 2.0) / 2.0
                }
            }
        }
    }

    fn bounce_out(t: f32) -> f32 {
        let n1 = 7.5625;
        let d1 = 2.75;

        if t < 1.0 / d1 {
            n1 * t * t
        } else if t < 2.0 / d1 {
            let t = t - 1.5 / d1;
            n1 * t * t + 0.75
        } else if t < 2.5 / d1 {
            let t = t - 2.25 / d1;
            n1 * t * t + 0.9375
        } else {
            let t = t - 2.625 / d1;
            n1 * t * t + 0.984375
        }
    }

    fn elastic_in(t: f32) -> f32 {
        if t == 0.0 {
            0.0
        } else if t == 1.0 {
            1.0
        } else {
            let c4 = (2.0 * std::f32::consts::PI) / 3.0;
            -(2.0_f32.powf(10.0 * t - 10.0) * ((t * 10.0 - 10.75) * c4).sin())
        }
    }

    fn elastic_out(t: f32) -> f32 {
        if t == 0.0 {
            0.0
        } else if t == 1.0 {
            1.0
        } else {
            let c4 = (2.0 * std::f32::consts::PI) / 3.0;
            2.0_f32.powf(-10.0 * t) * ((t * 10.0 - 0.75) * c4).sin() + 1.0
        }
    }
}

// ============================================================================
// TWEEN COMPONENTS
// ============================================================================

/// What property to tween
#[derive(Clone, Debug)]
pub enum TweenTarget {
    // Transform
    PositionX,
    PositionY,
    PositionZ,
    Position(Vec3),
    RotationX,
    RotationY,
    RotationZ,
    Rotation(Quat),
    ScaleX,
    ScaleY,
    ScaleZ,
    ScaleUniform,
    Scale(Vec3),
    // Sprite
    SpriteColorR,
    SpriteColorG,
    SpriteColorB,
    SpriteColorA,
    SpriteColor(Color),
    // Custom float property (for user scripts)
    Custom(String),
}

/// A single tween operation
#[derive(Clone, Debug)]
pub struct TweenData {
    /// Target property
    pub target: TweenTarget,
    /// Starting value (if None, uses current value)
    pub from: Option<f32>,
    /// Ending value
    pub to: f32,
    /// Duration in seconds
    pub duration: f32,
    /// Easing function
    pub ease: Ease,
    /// Delay before starting
    pub delay: f32,
    /// Number of times to repeat (-1 = infinite)
    pub loops: i32,
    /// Whether to reverse on each loop (ping-pong)
    pub yoyo: bool,
}

impl Default for TweenData {
    fn default() -> Self {
        Self {
            target: TweenTarget::PositionX,
            from: None,
            to: 0.0,
            duration: 1.0,
            ease: Ease::Linear,
            delay: 0.0,
            loops: 0,
            yoyo: false,
        }
    }
}

/// Component that holds active tweens for an entity
#[derive(Component, Default)]
pub struct Tweener {
    /// Queue of tweens to execute
    pub tweens: VecDeque<TweenState>,
    /// Whether to play tweens sequentially or in parallel
    pub sequence_mode: bool,
    /// Callback when a tween completes
    pub on_complete: Option<fn()>,
}

/// State of an active tween
#[derive(Clone, Debug)]
pub struct TweenState {
    pub data: TweenData,
    pub elapsed: f32,
    pub started: bool,
    pub completed: bool,
    pub current_loop: i32,
    pub reversed: bool,
    pub initial_value: f32,
}

impl TweenState {
    pub fn new(data: TweenData) -> Self {
        Self {
            data,
            elapsed: 0.0,
            started: false,
            completed: false,
            current_loop: 0,
            reversed: false,
            initial_value: 0.0,
        }
    }
}

impl Tweener {
    /// Create a new empty tweener
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a tween to the queue
    pub fn add(&mut self, data: TweenData) -> &mut Self {
        self.tweens.push_back(TweenState::new(data));
        self
    }

    /// Clear all tweens
    pub fn clear(&mut self) {
        self.tweens.clear();
    }

    /// Check if any tweens are active
    pub fn is_active(&self) -> bool {
        self.tweens.iter().any(|t| !t.completed)
    }

    // Builder methods for convenience
    pub fn to_position(&mut self, pos: Vec3, duration: f32, ease: Ease) -> &mut Self {
        self.add(TweenData {
            target: TweenTarget::Position(pos),
            duration,
            ease,
            ..default()
        })
    }

    pub fn to_scale(&mut self, scale: f32, duration: f32, ease: Ease) -> &mut Self {
        self.add(TweenData {
            target: TweenTarget::ScaleUniform,
            to: scale,
            duration,
            ease,
            ..default()
        })
    }

    pub fn to_alpha(&mut self, alpha: f32, duration: f32, ease: Ease) -> &mut Self {
        self.add(TweenData {
            target: TweenTarget::SpriteColorA,
            to: alpha,
            duration,
            ease,
            ..default()
        })
    }

    pub fn with_delay(&mut self, delay: f32) -> &mut Self {
        if let Some(tween) = self.tweens.back_mut() {
            tween.data.delay = delay;
        }
        self
    }

    pub fn with_loops(&mut self, loops: i32, yoyo: bool) -> &mut Self {
        if let Some(tween) = self.tweens.back_mut() {
            tween.data.loops = loops;
            tween.data.yoyo = yoyo;
        }
        self
    }
}

// ============================================================================
// TWEEN SYSTEM
// ============================================================================

/// System that updates all tweens
pub fn tween_system(
    time: Res<Time>,
    mut query: Query<(&mut Tweener, &mut Transform, Option<&mut Sprite>)>,
) {
    let dt = time.delta_seconds();

    for (mut tweener, mut transform, mut sprite_opt) in query.iter_mut() {
        // Process tweens
        for tween in tweener.tweens.iter_mut() {
            if tween.completed {
                continue;
            }

            // Handle delay
            if tween.elapsed < tween.data.delay {
                tween.elapsed += dt;
                continue;
            }

            // Initialize on first frame after delay
            if !tween.started {
                tween.started = true;
                tween.initial_value =
                    get_current_value(&tween.data.target, &transform, sprite_opt.as_deref());
            }

            // Calculate progress
            let time_in_tween = tween.elapsed - tween.data.delay;
            let progress = (time_in_tween / tween.data.duration).clamp(0.0, 1.0);

            // Apply easing
            let eased = if tween.reversed {
                tween.data.ease.apply(1.0 - progress)
            } else {
                tween.data.ease.apply(progress)
            };

            // Calculate value
            let from = tween.data.from.unwrap_or(tween.initial_value);
            let to = tween.data.to;
            let value = from + (to - from) * eased;

            // Apply value
            apply_tween_value(
                &tween.data.target,
                value,
                &mut transform,
                sprite_opt.as_deref_mut(),
            );

            // Update elapsed time
            tween.elapsed += dt;

            // Check completion
            if time_in_tween >= tween.data.duration {
                if tween.data.loops == 0 {
                    // No loops, complete
                    tween.completed = true;
                } else if tween.data.loops < 0 || tween.current_loop < tween.data.loops {
                    // Loop
                    tween.current_loop += 1;
                    tween.elapsed = tween.data.delay;
                    tween.started = false;

                    if tween.data.yoyo {
                        tween.reversed = !tween.reversed;
                    }
                } else {
                    tween.completed = true;
                }
            }
        }

        // Remove completed tweens
        tweener.tweens.retain(|t| !t.completed);
    }
}

fn get_current_value(target: &TweenTarget, transform: &Transform, sprite: Option<&Sprite>) -> f32 {
    match target {
        TweenTarget::PositionX => transform.translation.x,
        TweenTarget::PositionY => transform.translation.y,
        TweenTarget::PositionZ => transform.translation.z,
        TweenTarget::ScaleX => transform.scale.x,
        TweenTarget::ScaleY => transform.scale.y,
        TweenTarget::ScaleZ => transform.scale.z,
        TweenTarget::ScaleUniform => transform.scale.x,
        TweenTarget::SpriteColorA => sprite
            .map(|s| {
                let rgba = LinearRgba::from(s.color);
                rgba.alpha
            })
            .unwrap_or(1.0),
        TweenTarget::SpriteColorR => sprite
            .map(|s| {
                let rgba = LinearRgba::from(s.color);
                rgba.red
            })
            .unwrap_or(1.0),
        TweenTarget::SpriteColorG => sprite
            .map(|s| {
                let rgba = LinearRgba::from(s.color);
                rgba.green
            })
            .unwrap_or(1.0),
        TweenTarget::SpriteColorB => sprite
            .map(|s| {
                let rgba = LinearRgba::from(s.color);
                rgba.blue
            })
            .unwrap_or(1.0),
        _ => 0.0,
    }
}

fn apply_tween_value(
    target: &TweenTarget,
    value: f32,
    transform: &mut Transform,
    sprite: Option<&mut Sprite>,
) {
    match target {
        TweenTarget::PositionX => transform.translation.x = value,
        TweenTarget::PositionY => transform.translation.y = value,
        TweenTarget::PositionZ => transform.translation.z = value,
        TweenTarget::Position(pos) => {
            // Interpolate towards target position (value is 0-1 progress)
            transform.translation = transform.translation.lerp(*pos, value);
        }
        TweenTarget::ScaleX => transform.scale.x = value,
        TweenTarget::ScaleY => transform.scale.y = value,
        TweenTarget::ScaleZ => transform.scale.z = value,
        TweenTarget::ScaleUniform => transform.scale = Vec3::splat(value),
        TweenTarget::Scale(scale) => {
            transform.scale = transform.scale.lerp(*scale, value);
        }
        TweenTarget::RotationY => {
            transform.rotation = Quat::from_rotation_y(value);
        }
        TweenTarget::SpriteColorA => {
            if let Some(sprite) = sprite {
                let mut rgba = LinearRgba::from(sprite.color);
                rgba.alpha = value;
                sprite.color = rgba.into();
            }
        }
        TweenTarget::SpriteColorR => {
            if let Some(sprite) = sprite {
                let mut rgba = LinearRgba::from(sprite.color);
                rgba.red = value;
                sprite.color = rgba.into();
            }
        }
        TweenTarget::SpriteColorG => {
            if let Some(sprite) = sprite {
                let mut rgba = LinearRgba::from(sprite.color);
                rgba.green = value;
                sprite.color = rgba.into();
            }
        }
        TweenTarget::SpriteColorB => {
            if let Some(sprite) = sprite {
                let mut rgba = LinearRgba::from(sprite.color);
                rgba.blue = value;
                sprite.color = rgba.into();
            }
        }
        TweenTarget::SpriteColor(color) => {
            if let Some(sprite) = sprite {
                let current = LinearRgba::from(sprite.color);
                let target = LinearRgba::from(*color);
                let lerped = LinearRgba::new(
                    current.red + (target.red - current.red) * value,
                    current.green + (target.green - current.green) * value,
                    current.blue + (target.blue - current.blue) * value,
                    current.alpha + (target.alpha - current.alpha) * value,
                );
                sprite.color = lerped.into();
            }
        }
        _ => {}
    }
}

// ============================================================================
// PLUGIN
// ============================================================================

pub struct TweenPlugin;

impl Plugin for TweenPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, tween_system);
    }
}
