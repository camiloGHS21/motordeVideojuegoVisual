// Animation System - Timeline-based keyframe animation
// Similar to Unity Animation Window / Godot AnimationPlayer

use bevy::prelude::*;
use bevy_egui::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ============================================================================
// ANIMATION DATA STRUCTURES
// ============================================================================

/// Component that plays animations on an entity
#[derive(Component)]
pub struct AnimationPlayer {
    pub current_clip: Option<String>,
    pub playing: bool,
    pub looping: bool,
    pub speed: f32,
    pub current_time: f32,
    pub clips: HashMap<String, AnimationClip>,
}

impl Default for AnimationPlayer {
    fn default() -> Self {
        Self {
            current_clip: None,
            playing: false,
            looping: true,
            speed: 1.0,
            current_time: 0.0,
            clips: HashMap::new(),
        }
    }
}

/// A single animation clip containing multiple tracks
#[derive(Clone, Serialize, Deserialize)]
pub struct AnimationClip {
    pub name: String,
    pub duration: f32,
    pub tracks: Vec<AnimationTrack>,
}

impl Default for AnimationClip {
    fn default() -> Self {
        Self {
            name: "New Animation".to_string(),
            duration: 1.0,
            tracks: Vec::new(),
        }
    }
}

/// A track animates a single property
#[derive(Clone, Serialize, Deserialize)]
pub struct AnimationTrack {
    pub property: AnimatableProperty,
    pub keyframes: Vec<Keyframe>,
}

/// Properties that can be animated
#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub enum AnimatableProperty {
    PositionX,
    PositionY,
    PositionZ,
    RotationX,
    RotationY,
    RotationZ,
    ScaleX,
    ScaleY,
    ScaleZ,
    ColorR,
    ColorG,
    ColorB,
    ColorA,
    SpriteFrame,
    Visibility,
}

impl AnimatableProperty {
    pub fn name(&self) -> &str {
        match self {
            Self::PositionX => "Position.X",
            Self::PositionY => "Position.Y",
            Self::PositionZ => "Position.Z",
            Self::RotationX => "Rotation.X",
            Self::RotationY => "Rotation.Y",
            Self::RotationZ => "Rotation.Z",
            Self::ScaleX => "Scale.X",
            Self::ScaleY => "Scale.Y",
            Self::ScaleZ => "Scale.Z",
            Self::ColorR => "Color.R",
            Self::ColorG => "Color.G",
            Self::ColorB => "Color.B",
            Self::ColorA => "Color.A",
            Self::SpriteFrame => "Sprite Frame",
            Self::Visibility => "Visibility",
        }
    }
}

/// A single keyframe with time and value
#[derive(Clone, Serialize, Deserialize)]
pub struct Keyframe {
    pub time: f32,
    pub value: f32,
    pub easing: EasingType,
}

/// Easing functions for interpolation
#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Default)]
pub enum EasingType {
    #[default]
    Linear,
    EaseIn,
    EaseOut,
    EaseInOut,
    Bounce,
    Elastic,
}

impl EasingType {
    pub fn apply(&self, t: f32) -> f32 {
        match self {
            Self::Linear => t,
            Self::EaseIn => t * t,
            Self::EaseOut => 1.0 - (1.0 - t) * (1.0 - t),
            Self::EaseInOut => {
                if t < 0.5 {
                    2.0 * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(2) / 2.0
                }
            }
            Self::Bounce => {
                let n1 = 7.5625;
                let d1 = 2.75;
                let mut t = t;
                if t < 1.0 / d1 {
                    n1 * t * t
                } else if t < 2.0 / d1 {
                    t -= 1.5 / d1;
                    n1 * t * t + 0.75
                } else if t < 2.5 / d1 {
                    t -= 2.25 / d1;
                    n1 * t * t + 0.9375
                } else {
                    t -= 2.625 / d1;
                    n1 * t * t + 0.984375
                }
            }
            Self::Elastic => {
                if t == 0.0 || t == 1.0 {
                    t
                } else {
                    let p = 0.3;
                    let s = p / 4.0;
                    (2.0_f32).powf(-10.0 * t) * ((t - s) * std::f32::consts::TAU / p).sin() + 1.0
                }
            }
        }
    }
}

// ============================================================================
// ANIMATION PLAYER HELPERS
// ============================================================================

impl AnimationPlayer {
    pub fn play(&mut self, clip_name: &str) {
        if self.clips.contains_key(clip_name) {
            self.current_clip = Some(clip_name.to_string());
            self.playing = true;
            self.current_time = 0.0;
        }
    }

    pub fn stop(&mut self) {
        self.playing = false;
        self.current_time = 0.0;
    }

    pub fn pause(&mut self) {
        self.playing = false;
    }

    pub fn resume(&mut self) {
        self.playing = true;
    }

    pub fn add_clip(&mut self, clip: AnimationClip) {
        self.clips.insert(clip.name.clone(), clip);
    }

    /// Get interpolated value for a property at current time
    pub fn get_value(&self, property: &AnimatableProperty) -> Option<f32> {
        let clip_name = self.current_clip.as_ref()?;
        let clip = self.clips.get(clip_name)?;

        for track in &clip.tracks {
            if &track.property == property {
                return Some(interpolate_track(track, self.current_time));
            }
        }
        None
    }
}

fn interpolate_track(track: &AnimationTrack, time: f32) -> f32 {
    if track.keyframes.is_empty() {
        return 0.0;
    }

    if track.keyframes.len() == 1 {
        return track.keyframes[0].value;
    }

    // Find surrounding keyframes
    let mut prev_kf = &track.keyframes[0];
    let mut next_kf = &track.keyframes[0];

    for (i, kf) in track.keyframes.iter().enumerate() {
        if kf.time <= time {
            prev_kf = kf;
            next_kf = track.keyframes.get(i + 1).unwrap_or(kf);
        }
    }

    if prev_kf.time == next_kf.time {
        return prev_kf.value;
    }

    // Interpolate
    let duration = next_kf.time - prev_kf.time;
    let local_t = (time - prev_kf.time) / duration;
    let eased_t = next_kf.easing.apply(local_t.clamp(0.0, 1.0));

    prev_kf.value + (next_kf.value - prev_kf.value) * eased_t
}

// ============================================================================
// ANIMATION PLAYBACK SYSTEM
// ============================================================================

pub fn animation_playback_system(
    time: Res<Time>,
    mut query: Query<(
        &mut AnimationPlayer,
        &mut Transform,
        Option<&mut super::sprite2d::SpriteRenderer>,
    )>,
) {
    for (mut player, mut transform, mut renderer_opt) in query.iter_mut() {
        if !player.playing {
            continue;
        }

        // Advance time
        player.current_time += time.delta_seconds() * player.speed;

        // Get clip duration
        let duration = player
            .current_clip
            .as_ref()
            .and_then(|name| player.clips.get(name))
            .map(|c| c.duration)
            .unwrap_or(1.0);

        // Handle looping
        if player.current_time > duration {
            if player.looping {
                player.current_time = player.current_time % duration;
            } else {
                player.current_time = duration;
                player.playing = false;
            }
        }

        // Apply animated values
        if let Some(x) = player.get_value(&AnimatableProperty::PositionX) {
            transform.translation.x = x;
        }
        if let Some(y) = player.get_value(&AnimatableProperty::PositionY) {
            transform.translation.y = y;
        }
        if let Some(z) = player.get_value(&AnimatableProperty::PositionZ) {
            transform.translation.z = z;
        }

        // Rotation (in degrees, convert to radians)
        if let Some(rx) = player.get_value(&AnimatableProperty::RotationX) {
            transform.rotation = Quat::from_rotation_x(rx.to_radians())
                * Quat::from_rotation_y(transform.rotation.to_euler(EulerRot::XYZ).1)
                * Quat::from_rotation_z(transform.rotation.to_euler(EulerRot::XYZ).2);
        }
        if let Some(ry) = player.get_value(&AnimatableProperty::RotationY) {
            let euler = transform.rotation.to_euler(EulerRot::XYZ);
            transform.rotation = Quat::from_euler(EulerRot::XYZ, euler.0, ry.to_radians(), euler.2);
        }
        if let Some(rz) = player.get_value(&AnimatableProperty::RotationZ) {
            let euler = transform.rotation.to_euler(EulerRot::XYZ);
            transform.rotation = Quat::from_euler(EulerRot::XYZ, euler.0, euler.1, rz.to_radians());
        }

        // Scale
        if let Some(sx) = player.get_value(&AnimatableProperty::ScaleX) {
            transform.scale.x = sx;
        }
        if let Some(sy) = player.get_value(&AnimatableProperty::ScaleY) {
            transform.scale.y = sy;
        }
        if let Some(sz) = player.get_value(&AnimatableProperty::ScaleZ) {
            transform.scale.z = sz;
        }

        // Sprite Frame Animation
        if let Some(frame_idx_float) = player.get_value(&AnimatableProperty::SpriteFrame) {
            if let Some(ref mut renderer) = renderer_opt {
                let frame_idx = frame_idx_float.round() as usize;
                if frame_idx < renderer.animation_frames.len() {
                    // Only update if changed to avoid unnecessary change detection
                    let new_handle = &renderer.animation_frames[frame_idx];
                    if renderer.image_handle.as_ref() != Some(new_handle) {
                        renderer.image_handle = Some(new_handle.clone());
                        // Also update path for inspector consistency (optional, might be confusing)
                        // renderer.image_path = format!("Frame {}", frame_idx);
                    }
                }
            }
        }
    }
}

// ============================================================================
// ANIMATION EDITOR STATE
// ============================================================================

#[derive(Resource, Default)]
pub struct AnimationEditorState {
    pub selected_clip: Option<String>,
    pub selected_track: Option<usize>,
    pub current_time: f32,
    pub zoom: f32,
    pub scroll: f32,
    pub is_playing: bool,
    pub editing_entity: Option<Entity>,
    pub show_editor: bool,
}

impl AnimationEditorState {
    pub fn new() -> Self {
        Self {
            zoom: 100.0, // pixels per second
            ..default()
        }
    }
}

// ============================================================================
// ANIMATION TIMELINE UI
// ============================================================================

pub fn animation_editor_ui(
    ui: &mut egui::Ui,
    state: &mut AnimationEditorState,
    player: Option<&mut AnimationPlayer>,
    transform: Option<&Transform>,
) {
    let mut track_to_add = None;

    // Toolbar
    ui.horizontal(|ui| {
        ui.heading("🎬 Animation");
        ui.separator();

        // Play controls
        if ui
            .button(if state.is_playing { "⏸" } else { "▶" })
            .clicked()
        {
            state.is_playing = !state.is_playing;
        }
        if ui.button("⏹").clicked() {
            state.is_playing = false;
            state.current_time = 0.0;
        }

        ui.separator();

        // Current time
        ui.label(format!("{:.2}s", state.current_time));

        ui.separator();

        // Zoom
        ui.label("Zoom:");
        ui.add(egui::Slider::new(&mut state.zoom, 20.0..=500.0).show_value(false));

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.menu_button("➕ Add Track", |ui| {
                let properties = [
                    AnimatableProperty::PositionX,
                    AnimatableProperty::PositionY,
                    AnimatableProperty::PositionZ,
                    AnimatableProperty::RotationX,
                    AnimatableProperty::RotationY,
                    AnimatableProperty::RotationZ,
                    AnimatableProperty::ScaleX,
                    AnimatableProperty::ScaleY,
                    AnimatableProperty::ScaleZ,
                    AnimatableProperty::ColorR,
                    AnimatableProperty::ColorG,
                    AnimatableProperty::ColorB,
                    AnimatableProperty::ColorA,
                    AnimatableProperty::SpriteFrame,
                    AnimatableProperty::Visibility,
                ];

                for prop in properties {
                    if ui.button(prop.name()).clicked() {
                        track_to_add = Some(prop);
                        ui.close_menu();
                    }
                }
            });
        });
    });

    ui.separator();

    let mut player = match player {
        Some(p) => p,
        None => {
            ui.label("Select an entity with AnimationPlayer");
            return;
        }
    };

    // Sync state -> player
    if state.is_playing != player.playing {
        player.playing = state.is_playing;
    }

    // If playing, sync player -> state (for time)
    if player.playing {
        state.current_time = player.current_time;
    } else {
        // If not playing, sync state -> player (for scrubbing)
        player.current_time = state.current_time;
    }

    if let Some(prop) = track_to_add {
        if let Some(clip_name) = &state.selected_clip {
            if let Some(clip) = player.clips.get_mut(clip_name) {
                // Check if track exists
                if !clip.tracks.iter().any(|t| t.property == prop) {
                    clip.tracks.push(AnimationTrack {
                        property: prop,
                        keyframes: Vec::new(),
                    });
                }
            }
        }
    }

    let clip = match &state.selected_clip {
        Some(name) => player.clips.get_mut(name),
        None => {
            // Show clip selection / creation
            ui.horizontal(|ui| {
                ui.label("Clips:");
                for name in player.clips.keys() {
                    if ui.button(name).clicked() {
                        state.selected_clip = Some(name.clone());
                        player.current_clip = Some(name.clone());
                        player.current_time = 0.0;
                        state.current_time = 0.0;
                    }
                }
                if ui.button("➕ New Clip").clicked() {
                    let clip = AnimationClip::default();
                    let name = clip.name.clone();
                    player.add_clip(clip);
                    state.selected_clip = Some(name.clone());
                    player.current_clip = Some(name);
                }
            });
            return;
        }
    };

    let clip = match clip {
        Some(c) => c,
        None => return,
    };

    // Timeline area
    let timeline_height = 200.0;
    let (response, painter) = ui.allocate_painter(
        egui::Vec2::new(ui.available_width(), timeline_height),
        Sense::click_and_drag(),
    );
    let rect = response.rect;

    // Background
    painter.rect_filled(rect, 4.0, Color32::from_rgb(25, 25, 30));

    // Track labels area
    let label_width = 120.0;
    let timeline_rect =
        Rect::from_min_max(Pos2::new(rect.min.x + label_width, rect.min.y), rect.max);

    // Draw time ruler
    let ruler_height = 20.0;
    painter.rect_filled(
        Rect::from_min_size(
            timeline_rect.min,
            Vec2::new(timeline_rect.width(), ruler_height),
        ),
        0.0,
        Color32::from_rgb(40, 40, 45),
    );

    // Time markers
    let seconds_visible = timeline_rect.width() / state.zoom;
    let step = if state.zoom > 100.0 {
        0.5
    } else if state.zoom > 50.0 {
        1.0
    } else {
        2.0
    };

    let mut t = 0.0;
    while t <= clip.duration {
        let x = timeline_rect.min.x + t * state.zoom;
        if x > timeline_rect.max.x {
            break;
        }

        painter.line_segment(
            [
                Pos2::new(x, timeline_rect.min.y),
                Pos2::new(x, timeline_rect.max.y),
            ],
            Stroke::new(1.0, Color32::from_rgb(50, 50, 55)),
        );

        painter.text(
            Pos2::new(x + 2.0, timeline_rect.min.y + 10.0),
            egui::Align2::LEFT_CENTER,
            format!("{:.1}s", t),
            egui::FontId::proportional(10.0),
            Color32::GRAY,
        );

        t += step;
    }

    // Current time indicator
    let time_x = timeline_rect.min.x + state.current_time * state.zoom;
    if time_x >= timeline_rect.min.x && time_x <= timeline_rect.max.x {
        painter.line_segment(
            [
                Pos2::new(time_x, timeline_rect.min.y),
                Pos2::new(time_x, timeline_rect.max.y),
            ],
            Stroke::new(2.0, Color32::from_rgb(255, 100, 100)),
        );
    }

    // Draw tracks
    let track_height = 25.0;
    for (i, track) in clip.tracks.iter_mut().enumerate() {
        let track_y = rect.min.y + ruler_height + i as f32 * track_height;

        // Track label background
        painter.rect_filled(
            Rect::from_min_size(
                Pos2::new(rect.min.x, track_y),
                Vec2::new(label_width, track_height),
            ),
            0.0,
            Color32::from_rgb(35, 35, 40),
        );

        // Track label
        painter.text(
            Pos2::new(rect.min.x + 8.0, track_y + track_height / 2.0),
            egui::Align2::LEFT_CENTER,
            track.property.name(),
            egui::FontId::proportional(11.0),
            Color32::WHITE,
        );

        // Track row background
        let is_selected = state.selected_track == Some(i);
        painter.rect_filled(
            Rect::from_min_size(
                Pos2::new(timeline_rect.min.x, track_y),
                Vec2::new(timeline_rect.width(), track_height),
            ),
            0.0,
            if is_selected {
                Color32::from_rgb(45, 45, 55)
            } else {
                Color32::from_rgb(30, 30, 35)
            },
        );

        // Interaction
        let track_response = ui.interact(
            Rect::from_min_size(
                Pos2::new(timeline_rect.min.x, track_y),
                Vec2::new(timeline_rect.width(), track_height),
            ),
            ui.id().with(format!("track_{}", i)),
            Sense::click(),
        );

        let current_time = state.current_time;
        track_response.context_menu(|ui| {
            if ui.button("Add Keyframe").clicked() {
                let mut value = interpolate_track(track, current_time);

                // Try to capture current value from transform if available
                if let Some(transform) = transform {
                    match track.property {
                        AnimatableProperty::PositionX => value = transform.translation.x,
                        AnimatableProperty::PositionY => value = transform.translation.y,
                        AnimatableProperty::PositionZ => value = transform.translation.z,
                        AnimatableProperty::RotationX => {
                            value = transform.rotation.to_euler(EulerRot::XYZ).0.to_degrees()
                        }
                        AnimatableProperty::RotationY => {
                            value = transform.rotation.to_euler(EulerRot::XYZ).1.to_degrees()
                        }
                        AnimatableProperty::RotationZ => {
                            value = transform.rotation.to_euler(EulerRot::XYZ).2.to_degrees()
                        }
                        AnimatableProperty::ScaleX => value = transform.scale.x,
                        AnimatableProperty::ScaleY => value = transform.scale.y,
                        AnimatableProperty::ScaleZ => value = transform.scale.z,
                        _ => {} // Other properties not yet supported for capture
                    }
                }

                track.keyframes.push(Keyframe {
                    time: current_time,
                    value,
                    easing: EasingType::Linear,
                });
                // Sort keyframes
                track
                    .keyframes
                    .sort_by(|a, b| a.time.partial_cmp(&b.time).unwrap());
                ui.close_menu();
            }
        });

        // Draw keyframes
        for kf in &track.keyframes {
            let kf_x = timeline_rect.min.x + kf.time * state.zoom;
            if kf_x >= timeline_rect.min.x && kf_x <= timeline_rect.max.x {
                let kf_rect = Rect::from_center_size(
                    Pos2::new(kf_x, track_y + track_height / 2.0),
                    Vec2::splat(10.0),
                );

                painter.rect_filled(kf_rect, 2.0, Color32::from_rgb(100, 180, 255));
                painter.rect_stroke(kf_rect, 2.0, Stroke::new(1.0, Color32::WHITE));
            }
        }
    }

    // Handle click to set time
    if response.clicked() {
        if let Some(pos) = response.interact_pointer_pos() {
            if timeline_rect.contains(pos) {
                state.current_time = ((pos.x - timeline_rect.min.x) / state.zoom).max(0.0);
            }
        }
    }

    // Handle drag to scrub
    if response.dragged() {
        if let Some(pos) = response.interact_pointer_pos() {
            if pos.x > timeline_rect.min.x {
                state.current_time = ((pos.x - timeline_rect.min.x) / state.zoom).max(0.0);
            }
        }
    }
}

// ============================================================================
// ANIMATION EDITOR PLUGIN
// ============================================================================

pub struct AnimationPlugin;

impl Plugin for AnimationPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AnimationEditorState>()
            .add_systems(Update, animation_playback_system);
    }
}
