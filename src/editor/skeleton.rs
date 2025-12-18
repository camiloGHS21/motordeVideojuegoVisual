// Skeletal Animation System - 2D Bone-based animation
// Similar to Spine / DragonBones / Godot Skeleton2D

use bevy::prelude::*;
use bevy_egui::egui;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ============================================================================
// BONE DATA STRUCTURES
// ============================================================================

/// A single bone in a skeleton
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Bone {
    /// Unique name for this bone
    pub name: String,
    /// Parent bone name (None for root)
    pub parent: Option<String>,
    /// Local position relative to parent
    pub position: Vec2,
    /// Local rotation in radians
    pub rotation: f32,
    /// Local scale
    pub scale: Vec2,
    /// Length of the bone (for visualization)
    pub length: f32,
    /// Z-order for rendering attached sprites
    pub z_order: i32,
}

impl Default for Bone {
    fn default() -> Self {
        Self {
            name: "Bone".to_string(),
            parent: None,
            position: Vec2::ZERO,
            rotation: 0.0,
            scale: Vec2::ONE,
            length: 50.0,
            z_order: 0,
        }
    }
}

/// A complete skeleton definition
#[derive(Clone, Serialize, Deserialize, Debug, Asset, TypePath, Default)]
pub struct Skeleton {
    pub name: String,
    pub bones: Vec<Bone>,
    /// Mapping from bone name to index
    #[serde(skip)]
    pub bone_indices: HashMap<String, usize>,
}

impl Skeleton {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            bones: Vec::new(),
            bone_indices: HashMap::new(),
        }
    }

    /// Add a bone to the skeleton
    pub fn add_bone(&mut self, bone: Bone) {
        let index = self.bones.len();
        self.bone_indices.insert(bone.name.clone(), index);
        self.bones.push(bone);
    }

    /// Get a bone by name
    pub fn get_bone(&self, name: &str) -> Option<&Bone> {
        self.bone_indices.get(name).and_then(|&i| self.bones.get(i))
    }

    /// Get a bone by name mutably
    pub fn get_bone_mut(&mut self, name: &str) -> Option<&mut Bone> {
        self.bone_indices
            .get(name)
            .cloned()
            .and_then(move |i| self.bones.get_mut(i))
    }

    /// Get the parent bone index for a bone
    pub fn get_parent_index(&self, bone_index: usize) -> Option<usize> {
        self.bones
            .get(bone_index)
            .and_then(|b| b.parent.as_ref())
            .and_then(|parent_name| self.bone_indices.get(parent_name))
            .cloned()
    }

    /// Calculate world transform for a bone
    pub fn get_world_transform(&self, bone_index: usize) -> Transform {
        let mut transform = Transform::IDENTITY;
        let mut chain = Vec::new();

        // Build chain from bone to root
        let mut current = Some(bone_index);
        while let Some(idx) = current {
            chain.push(idx);
            current = self.get_parent_index(idx);
        }

        // Apply transforms from root to bone
        for &idx in chain.iter().rev() {
            if let Some(bone) = self.bones.get(idx) {
                let bone_transform = Transform {
                    translation: bone.position.extend(0.0),
                    rotation: Quat::from_rotation_z(bone.rotation),
                    scale: bone.scale.extend(1.0),
                };
                transform = transform * bone_transform;
            }
        }

        transform
    }

    /// Rebuild the bone indices map
    pub fn rebuild_indices(&mut self) {
        self.bone_indices.clear();
        for (i, bone) in self.bones.iter().enumerate() {
            self.bone_indices.insert(bone.name.clone(), i);
        }
    }
}

// ============================================================================
// SKIN (SPRITE ATTACHMENT)
// ============================================================================

/// Defines how a sprite is attached to a bone
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct SkinSlot {
    /// Name of this slot
    pub name: String,
    /// Bone this slot is attached to
    pub bone: String,
    /// Local offset from bone
    pub offset: Vec2,
    /// Local rotation offset
    pub rotation: f32,
    /// Local scale
    pub scale: Vec2,
    /// Path to sprite/texture
    pub sprite_path: Option<String>,
}

impl Default for SkinSlot {
    fn default() -> Self {
        Self {
            name: "Slot".to_string(),
            bone: String::new(),
            offset: Vec2::ZERO,
            rotation: 0.0,
            scale: Vec2::ONE,
            sprite_path: None,
        }
    }
}

/// A skin defines a set of sprite attachments for a skeleton
#[derive(Clone, Serialize, Deserialize, Debug, Default)]
pub struct Skin {
    pub name: String,
    pub slots: Vec<SkinSlot>,
}

// ============================================================================
// SKELETAL ANIMATION
// ============================================================================

/// A keyframe for bone animation
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct BoneKeyframe {
    pub time: f32,
    pub position: Option<Vec2>,
    pub rotation: Option<f32>,
    pub scale: Option<Vec2>,
    pub easing: super::tween::Ease,
}

impl Default for BoneKeyframe {
    fn default() -> Self {
        Self {
            time: 0.0,
            position: None,
            rotation: None,
            scale: None,
            easing: super::tween::Ease::Linear,
        }
    }
}

/// Animation track for a single bone
#[derive(Clone, Serialize, Deserialize, Debug, Default)]
pub struct BoneTrack {
    pub bone_name: String,
    pub keyframes: Vec<BoneKeyframe>,
}

impl BoneTrack {
    /// Get interpolated transform at a given time
    pub fn sample(&self, time: f32) -> (Option<Vec2>, Option<f32>, Option<Vec2>) {
        if self.keyframes.is_empty() {
            return (None, None, None);
        }

        // Find the two keyframes to interpolate between
        let mut prev_kf = &self.keyframes[0];
        let mut next_kf = &self.keyframes[0];

        for kf in &self.keyframes {
            if kf.time <= time {
                prev_kf = kf;
            }
            if kf.time >= time && next_kf.time <= time {
                next_kf = kf;
                break;
            }
        }

        // Calculate interpolation factor
        let t = if prev_kf.time == next_kf.time {
            0.0
        } else {
            ((time - prev_kf.time) / (next_kf.time - prev_kf.time)).clamp(0.0, 1.0)
        };

        // Apply easing
        let t = next_kf.easing.apply(t);

        // Interpolate values
        let position = match (prev_kf.position, next_kf.position) {
            (Some(p1), Some(p2)) => Some(p1.lerp(p2, t)),
            (Some(p), None) | (None, Some(p)) => Some(p),
            _ => None,
        };

        let rotation = match (prev_kf.rotation, next_kf.rotation) {
            (Some(r1), Some(r2)) => {
                // Lerp angles properly
                let diff =
                    (r2 - r1 + std::f32::consts::PI) % std::f32::consts::TAU - std::f32::consts::PI;
                Some(r1 + diff * t)
            }
            (Some(r), None) | (None, Some(r)) => Some(r),
            _ => None,
        };

        let scale = match (prev_kf.scale, next_kf.scale) {
            (Some(s1), Some(s2)) => Some(s1.lerp(s2, t)),
            (Some(s), None) | (None, Some(s)) => Some(s),
            _ => None,
        };

        (position, rotation, scale)
    }
}

/// A complete skeletal animation clip
#[derive(Clone, Serialize, Deserialize, Debug, Default)]
pub struct SkeletalAnimationClip {
    pub name: String,
    pub duration: f32,
    pub looping: bool,
    pub tracks: Vec<BoneTrack>,
}

// ============================================================================
// SKELETON COMPONENT
// ============================================================================

/// Component for entities with skeletal animation
#[derive(Component)]
pub struct SkeletonInstance {
    /// Reference to the skeleton data
    pub skeleton: Skeleton,
    /// Current skin
    pub skin: Option<Skin>,
    /// All available animations
    pub animations: HashMap<String, SkeletalAnimationClip>,
    /// Currently playing animation
    pub current_animation: Option<String>,
    /// Current playback time
    pub time: f32,
    /// Playback speed
    pub speed: f32,
    /// Is playing?
    pub is_playing: bool,
    /// Current bone transforms (local space)
    pub bone_transforms: Vec<Transform>,
    /// Cached world transforms
    pub world_transforms: Vec<Transform>,
}

impl Default for SkeletonInstance {
    fn default() -> Self {
        Self {
            skeleton: Skeleton::default(),
            skin: None,
            animations: HashMap::new(),
            current_animation: None,
            time: 0.0,
            speed: 1.0,
            is_playing: false,
            bone_transforms: Vec::new(),
            world_transforms: Vec::new(),
        }
    }
}

impl SkeletonInstance {
    pub fn new(skeleton: Skeleton) -> Self {
        let bone_count = skeleton.bones.len();
        let mut instance = Self {
            skeleton,
            bone_transforms: Vec::with_capacity(bone_count),
            world_transforms: Vec::with_capacity(bone_count),
            ..default()
        };
        instance.reset_pose();
        instance
    }

    /// Reset to bind pose
    pub fn reset_pose(&mut self) {
        self.bone_transforms.clear();
        self.world_transforms.clear();

        for bone in &self.skeleton.bones {
            self.bone_transforms.push(Transform {
                translation: bone.position.extend(0.0),
                rotation: Quat::from_rotation_z(bone.rotation),
                scale: bone.scale.extend(1.0),
            });
        }

        self.update_world_transforms();
    }

    /// Update world transforms from local transforms
    pub fn update_world_transforms(&mut self) {
        self.world_transforms.clear();

        for i in 0..self.skeleton.bones.len() {
            let world = if let Some(parent_idx) = self.skeleton.get_parent_index(i) {
                if parent_idx < self.world_transforms.len() {
                    self.world_transforms[parent_idx] * self.bone_transforms[i]
                } else {
                    self.bone_transforms[i]
                }
            } else {
                self.bone_transforms[i]
            };
            self.world_transforms.push(world);
        }
    }

    /// Play an animation
    pub fn play(&mut self, animation_name: &str) {
        if self.animations.contains_key(animation_name) {
            self.current_animation = Some(animation_name.to_string());
            self.time = 0.0;
            self.is_playing = true;
        }
    }

    /// Stop animation
    pub fn stop(&mut self) {
        self.is_playing = false;
        self.time = 0.0;
    }

    /// Add an animation
    pub fn add_animation(&mut self, clip: SkeletalAnimationClip) {
        self.animations.insert(clip.name.clone(), clip);
    }
}

// ============================================================================
// SKELETAL ANIMATION SYSTEM
// ============================================================================

/// System that updates skeletal animations
pub fn skeletal_animation_system(time: Res<Time>, mut query: Query<&mut SkeletonInstance>) {
    let dt = time.delta_seconds();

    for mut instance in query.iter_mut() {
        if !instance.is_playing {
            continue;
        }

        let Some(anim_name) = instance.current_animation.clone() else {
            continue;
        };

        let Some(animation) = instance.animations.get(&anim_name).cloned() else {
            continue;
        };

        // Update time
        instance.time += dt * instance.speed;

        // Handle looping
        if instance.time >= animation.duration {
            if animation.looping {
                instance.time %= animation.duration;
            } else {
                instance.time = animation.duration;
                instance.is_playing = false;
            }
        }

        // Sample animation tracks
        for track in &animation.tracks {
            let (pos, rot, scale) = track.sample(instance.time);

            // Find bone index
            if let Some(&bone_idx) = instance.skeleton.bone_indices.get(&track.bone_name) {
                if bone_idx < instance.bone_transforms.len() {
                    if let Some(pos) = pos {
                        instance.bone_transforms[bone_idx].translation = pos.extend(0.0);
                    }
                    if let Some(rot) = rot {
                        instance.bone_transforms[bone_idx].rotation = Quat::from_rotation_z(rot);
                    }
                    if let Some(scale) = scale {
                        instance.bone_transforms[bone_idx].scale = scale.extend(1.0);
                    }
                }
            }
        }

        // Update world transforms
        instance.update_world_transforms();
    }
}

// ============================================================================
// SKELETON EDITOR STATE
// ============================================================================

#[derive(Resource, Default)]
pub struct SkeletonEditorState {
    pub is_open: bool,
    /// Currently editing skeleton
    pub skeleton: Option<Skeleton>,
    /// Selected bone
    pub selected_bone: Option<String>,
    /// Current animation being edited
    pub current_animation: Option<SkeletalAnimationClip>,
    /// Selected keyframe index
    pub selected_keyframe: Option<usize>,
    /// Animation preview time
    pub preview_time: f32,
    /// Is previewing?
    pub is_previewing: bool,
    /// Editor mode
    pub mode: SkeletonEditorMode,
    /// Zoom level
    pub zoom: f32,
    /// Pan offset
    pub pan: Vec2,
    /// New bone name input
    pub new_bone_name: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum SkeletonEditorMode {
    #[default]
    Setup,
    Pose,
    Animate,
}

// ============================================================================
// SKELETON EDITOR UI
// ============================================================================

pub fn skeleton_editor_ui(
    ui: &mut egui::Ui,
    state: &mut SkeletonEditorState,
    _commands: &mut Commands,
) {
    ui.heading("🦴 Skeleton Editor");
    ui.separator();

    // Mode selector
    ui.horizontal(|ui| {
        ui.selectable_value(&mut state.mode, SkeletonEditorMode::Setup, "🔧 Setup");
        ui.selectable_value(&mut state.mode, SkeletonEditorMode::Pose, "🎭 Pose");
        ui.selectable_value(&mut state.mode, SkeletonEditorMode::Animate, "🎬 Animate");
    });

    ui.separator();

    match state.mode {
        SkeletonEditorMode::Setup => setup_mode_ui(ui, state),
        SkeletonEditorMode::Pose => pose_mode_ui(ui, state),
        SkeletonEditorMode::Animate => animate_mode_ui(ui, state),
    }
}

fn setup_mode_ui(ui: &mut egui::Ui, state: &mut SkeletonEditorState) {
    ui.label("📋 Bone Hierarchy");

    // Create new skeleton if none exists
    if state.skeleton.is_none() {
        if ui.button("➕ New Skeleton").clicked() {
            state.skeleton = Some(Skeleton::new("New Skeleton"));
        }
        return;
    }

    let skeleton = state.skeleton.as_mut().unwrap();

    // Add bone controls
    ui.horizontal(|ui| {
        ui.text_edit_singleline(&mut state.new_bone_name);
        if ui.button("➕ Add Bone").clicked() && !state.new_bone_name.is_empty() {
            let parent = state.selected_bone.clone();
            skeleton.add_bone(Bone {
                name: state.new_bone_name.clone(),
                parent,
                ..default()
            });
            state.new_bone_name.clear();
        }
    });

    ui.separator();

    // Bone list
    egui::ScrollArea::vertical()
        .max_height(200.0)
        .id_source("bone_list")
        .show(ui, |ui| {
            for bone in &skeleton.bones {
                let is_selected = state.selected_bone.as_ref() == Some(&bone.name);
                let indent = if bone.parent.is_some() { "  └ " } else { "" };
                let label = format!("{}{}", indent, bone.name);

                if ui.selectable_label(is_selected, label).clicked() {
                    state.selected_bone = Some(bone.name.clone());
                }
            }
        });

    ui.separator();

    // Selected bone properties
    if let Some(bone_name) = &state.selected_bone.clone() {
        if let Some(bone) = skeleton.get_bone_mut(bone_name) {
            ui.label(format!("📍 Editing: {}", bone.name));

            ui.horizontal(|ui| {
                ui.label("Position:");
                ui.add(
                    egui::DragValue::new(&mut bone.position.x)
                        .prefix("X:")
                        .speed(1.0),
                );
                ui.add(
                    egui::DragValue::new(&mut bone.position.y)
                        .prefix("Y:")
                        .speed(1.0),
                );
            });

            ui.horizontal(|ui| {
                ui.label("Rotation:");
                let mut deg = bone.rotation.to_degrees();
                if ui
                    .add(egui::DragValue::new(&mut deg).suffix("°").speed(1.0))
                    .changed()
                {
                    bone.rotation = deg.to_radians();
                }
            });

            ui.horizontal(|ui| {
                ui.label("Length:");
                ui.add(
                    egui::DragValue::new(&mut bone.length)
                        .speed(1.0)
                        .clamp_range(1.0..=500.0),
                );
            });

            ui.horizontal(|ui| {
                ui.label("Z-Order:");
                ui.add(egui::DragValue::new(&mut bone.z_order).speed(1));
            });

            if ui.button("🗑️ Delete Bone").clicked() {
                // Note: This would need proper deletion logic handling children
                info!("Delete bone: {}", bone_name);
            }
        }
    }
}

fn pose_mode_ui(ui: &mut egui::Ui, state: &mut SkeletonEditorState) {
    ui.label("🎭 Pose Mode");
    ui.label("Drag bones to create poses.");

    if state.skeleton.is_none() {
        ui.label("No skeleton loaded.");
        return;
    }

    let skeleton = state.skeleton.as_mut().unwrap();

    // Bone selector
    ui.horizontal(|ui| {
        ui.label("Selected:");
        egui::ComboBox::from_id_source("bone_selector")
            .selected_text(state.selected_bone.as_ref().unwrap_or(&"None".to_string()))
            .show_ui(ui, |ui| {
                for bone in &skeleton.bones {
                    ui.selectable_value(
                        &mut state.selected_bone,
                        Some(bone.name.clone()),
                        &bone.name,
                    );
                }
            });
    });

    // Pose controls for selected bone
    if let Some(bone_name) = &state.selected_bone.clone() {
        if let Some(bone) = skeleton.get_bone_mut(bone_name) {
            ui.separator();

            ui.horizontal(|ui| {
                ui.label("Rotation:");
                let mut deg = bone.rotation.to_degrees();
                ui.add(egui::Slider::new(&mut deg, -180.0..=180.0).suffix("°"));
                bone.rotation = deg.to_radians();
            });

            ui.horizontal(|ui| {
                ui.label("Scale:");
                ui.add(
                    egui::DragValue::new(&mut bone.scale.x)
                        .prefix("X:")
                        .speed(0.01),
                );
                ui.add(
                    egui::DragValue::new(&mut bone.scale.y)
                        .prefix("Y:")
                        .speed(0.01),
                );
            });
        }
    }

    ui.separator();

    ui.horizontal(|ui| {
        if ui.button("📷 Save as Pose").clicked() {
            info!("Save current pose");
        }
        if ui.button("🔄 Reset Pose").clicked() {
            info!("Reset to bind pose");
        }
    });
}

fn animate_mode_ui(ui: &mut egui::Ui, state: &mut SkeletonEditorState) {
    ui.label("🎬 Animation Mode");

    // Animation controls
    ui.horizontal(|ui| {
        if ui
            .button(if state.is_previewing { "⏸" } else { "▶" })
            .clicked()
        {
            state.is_previewing = !state.is_previewing;
        }
        if ui.button("⏹").clicked() {
            state.is_previewing = false;
            state.preview_time = 0.0;
        }
    });

    // Timeline
    if let Some(animation) = &mut state.current_animation {
        ui.horizontal(|ui| {
            ui.label("Time:");
            ui.add(
                egui::Slider::new(&mut state.preview_time, 0.0..=animation.duration).suffix("s"),
            );
        });

        ui.separator();

        ui.label(format!("Animation: {}", animation.name));
        ui.horizontal(|ui| {
            ui.label("Duration:");
            ui.add(
                egui::DragValue::new(&mut animation.duration)
                    .speed(0.1)
                    .suffix("s"),
            );
        });
        ui.checkbox(&mut animation.looping, "Loop");

        ui.separator();

        // Track list
        ui.label("🎚️ Tracks:");
        for track in &animation.tracks {
            ui.horizontal(|ui| {
                ui.label(format!(
                    "  {} ({} keyframes)",
                    track.bone_name,
                    track.keyframes.len()
                ));
            });
        }

        if ui.button("➕ Add Keyframe").clicked() {
            info!("Add keyframe at time {}", state.preview_time);
        }
    } else {
        if ui.button("➕ New Animation").clicked() {
            state.current_animation = Some(SkeletalAnimationClip {
                name: "New Animation".to_string(),
                duration: 1.0,
                looping: true,
                tracks: Vec::new(),
            });
        }
    }
}

// ============================================================================
// SKELETON GIZMOS (for visualization)
// ============================================================================

/// Draw skeleton bones as gizmos
pub fn skeleton_gizmos(query: Query<(&SkeletonInstance, &GlobalTransform)>, mut gizmos: Gizmos) {
    for (instance, global_transform) in query.iter() {
        let base_pos = global_transform.translation().truncate();

        for (i, bone) in instance.skeleton.bones.iter().enumerate() {
            if i >= instance.world_transforms.len() {
                continue;
            }

            let world = &instance.world_transforms[i];
            let bone_pos = base_pos + world.translation.truncate();

            // Calculate bone end position
            let bone_end = bone_pos
                + Vec2::new(bone.length, 0.0)
                    .rotate(Vec2::from_angle(world.rotation.to_euler(EulerRot::ZYX).0));

            // Draw bone line
            gizmos.line_2d(bone_pos, bone_end, Color::srgb(0.8, 0.8, 0.2));

            // Draw joint circle
            gizmos.circle_2d(bone_pos, 3.0, Color::srgb(1.0, 0.5, 0.0));
        }
    }
}

// ============================================================================
// PLUGIN
// ============================================================================

pub struct SkeletonPlugin;

impl Plugin for SkeletonPlugin {
    fn build(&self, app: &mut App) {
        app.init_asset::<Skeleton>()
            .init_resource::<SkeletonEditorState>()
            .add_systems(Update, (skeletal_animation_system, skeleton_gizmos));
    }
}
