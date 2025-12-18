// Animator Controller - Unity-style visual state machine for animations
// With node graph canvas, parameters panel, and transition inspector

use bevy::animation::AnimationPlayer;
use bevy::prelude::*;
use bevy_egui::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2 as EguiVec2};
use std::collections::HashMap;

// ============================================================================
// CONDITION TYPES
// ============================================================================

#[derive(Clone, Debug, PartialEq)]
pub enum ComparisonOperator {
    Greater,
    Less,
    Equals,
    NotEquals,
}

impl Default for ComparisonOperator {
    fn default() -> Self {
        Self::Greater
    }
}

impl ComparisonOperator {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Greater => ">",
            Self::Less => "<",
            Self::Equals => "==",
            Self::NotEquals => "!=",
        }
    }

    pub fn all() -> &'static [ComparisonOperator] {
        &[
            ComparisonOperator::Greater,
            ComparisonOperator::Less,
            ComparisonOperator::Equals,
            ComparisonOperator::NotEquals,
        ]
    }
}

#[derive(Clone, Debug)]
pub struct TransitionCondition {
    pub param_name: String,
    pub operator: ComparisonOperator,
    pub value: f32,
}

impl Default for TransitionCondition {
    fn default() -> Self {
        Self {
            param_name: String::new(),
            operator: ComparisonOperator::Greater,
            value: 0.0,
        }
    }
}

// ============================================================================
// ANIMATOR STATE MACHINE
// ============================================================================

/// A single animation state (e.g., "Idle", "Walk", "Jump")
#[derive(Clone, Debug)]
pub struct AnimatorState {
    /// Name of the state
    pub name: String,
    /// Name of the animation clip to play
    pub clip_name: String,
    /// Playback speed for this state
    pub speed: f32,
    /// Whether to loop
    pub looping: bool,
    /// Position on the node canvas [x, y]
    pub position: [f32; 2],
    /// Color for the node
    pub color: [f32; 3],
}

impl Default for AnimatorState {
    fn default() -> Self {
        Self {
            name: "New State".to_string(),
            clip_name: String::new(),
            speed: 1.0,
            looping: true,
            position: [200.0, 200.0],
            color: [0.2, 0.6, 0.8],
        }
    }
}

/// A transition between states
#[derive(Clone, Debug)]
pub struct AnimatorTransition {
    /// Source state name
    pub from: String,
    /// Target state name
    pub to: String,
    /// Conditions for this transition
    pub conditions: Vec<TransitionCondition>,
    /// Has exit time (wait for animation to finish before transitioning)
    pub has_exit_time: bool,
    /// Exit time (0-1, when to allow transition)
    pub exit_time: f32,
    /// Transition duration in seconds
    pub duration: f32,
}

impl Default for AnimatorTransition {
    fn default() -> Self {
        Self {
            from: String::new(),
            to: String::new(),
            conditions: Vec::new(),
            has_exit_time: false,
            exit_time: 0.85,
            duration: 0.25,
        }
    }
}

/// Parameter types
#[derive(Clone, Debug, PartialEq)]
pub enum ParameterType {
    Float,
    Bool,
    Trigger,
}

#[derive(Clone, Debug)]
pub struct AnimatorParameter {
    pub name: String,
    pub param_type: ParameterType,
    pub float_value: f32,
    pub bool_value: bool,
}

impl Default for AnimatorParameter {
    fn default() -> Self {
        Self {
            name: "NewParam".to_string(),
            param_type: ParameterType::Float,
            float_value: 0.0,
            bool_value: false,
        }
    }
}

/// Component that controls animation state transitions
#[derive(Component, Default)]
pub struct AnimatorController {
    /// All states in the controller
    pub states: HashMap<String, AnimatorState>,
    /// Transitions between states
    pub transitions: Vec<AnimatorTransition>,
    /// Current active state name
    pub current_state: Option<String>,
    /// Default state to start with
    pub default_state: Option<String>,
    /// Parameters for transitions
    pub parameters: Vec<AnimatorParameter>,
    /// Entry node position
    pub entry_position: [f32; 2],
    /// Any State node position
    pub any_state_position: [f32; 2],
    /// Exit node position
    pub exit_position: [f32; 2],
}

impl AnimatorController {
    pub fn new() -> Self {
        Self {
            entry_position: [100.0, 100.0],
            any_state_position: [100.0, 250.0],
            exit_position: [100.0, 350.0],
            ..default()
        }
    }

    /// Add a new state
    pub fn add_state(&mut self, mut state: AnimatorState) {
        if self.states.is_empty() {
            self.default_state = Some(state.name.clone());
            self.current_state = Some(state.name.clone());
            state.color = [0.9, 0.5, 0.2]; // Orange for default
        }
        self.states.insert(state.name.clone(), state);
    }

    /// Get parameter value as float
    pub fn get_param_float(&self, name: &str) -> f32 {
        self.parameters
            .iter()
            .find(|p| p.name == name)
            .map(|p| p.float_value)
            .unwrap_or(0.0)
    }

    /// Get parameter value as bool
    pub fn get_param_bool(&self, name: &str) -> bool {
        self.parameters
            .iter()
            .find(|p| p.name == name)
            .map(|p| p.bool_value)
            .unwrap_or(false)
    }

    /// Set parameter
    pub fn set_param(&mut self, name: &str, float_value: f32, bool_value: bool) {
        if let Some(param) = self.parameters.iter_mut().find(|p| p.name == name) {
            param.float_value = float_value;
            param.bool_value = bool_value;
        }
    }

    pub fn set_float(&mut self, name: &str, value: f32) {
        self.set_param(name, value, false);
    }

    pub fn set_bool(&mut self, name: &str, value: bool) {
        self.set_param(name, 0.0, value);
    }

    pub fn get_float(&self, name: &str) -> f32 {
        self.get_param_float(name)
    }

    pub fn get_bool(&self, name: &str) -> bool {
        self.get_param_bool(name)
    }

    /// Set a trigger
    pub fn set_trigger(&mut self, name: &str) {
        if let Some(param) = self.parameters.iter_mut().find(|p| p.name == name) {
            if param.param_type == ParameterType::Trigger {
                param.bool_value = true;
            }
        }
    }

    /// Check if a condition is met
    pub fn check_condition(&self, condition: &TransitionCondition) -> bool {
        let param = self
            .parameters
            .iter()
            .find(|p| p.name == condition.param_name);
        match param {
            Some(p) => {
                let value = if p.param_type == ParameterType::Bool
                    || p.param_type == ParameterType::Trigger
                {
                    if p.bool_value {
                        1.0
                    } else {
                        0.0
                    }
                } else {
                    p.float_value
                };

                match condition.operator {
                    ComparisonOperator::Greater => value > condition.value,
                    ComparisonOperator::Less => value < condition.value,
                    ComparisonOperator::Equals => (value - condition.value).abs() < 0.001,
                    ComparisonOperator::NotEquals => (value - condition.value).abs() >= 0.001,
                }
            }
            None => false,
        }
    }

    /// Force transition to a state
    pub fn play(&mut self, state_name: &str) {
        if self.states.contains_key(state_name) {
            self.current_state = Some(state_name.to_string());
        }
    }
}

// ============================================================================
// ANIMATOR EDITOR STATE
// ============================================================================

#[derive(Resource)]
pub struct AnimatorEditorState {
    pub is_open: bool,
    pub selected_state: Option<String>,
    pub selected_transition: Option<usize>,
    pub creating_transition_from: Option<String>,
    pub editing_param_index: Option<usize>,
    pub editing_state_name: Option<String>,
    pub state_name_buffer: String,
    pub canvas_offset: [f32; 2],
    pub canvas_zoom: f32,
    pub dragging_node: Option<String>,
    pub drag_start: [f32; 2],
    pub new_param_name: String,
}

impl Default for AnimatorEditorState {
    fn default() -> Self {
        Self {
            is_open: false,
            selected_state: None,
            selected_transition: None,
            creating_transition_from: None,
            editing_param_index: None,
            editing_state_name: None,
            state_name_buffer: String::new(),
            canvas_offset: [0.0, 0.0],
            canvas_zoom: 1.0,
            dragging_node: None,
            drag_start: [0.0, 0.0],
            new_param_name: String::new(),
        }
    }
}

// ============================================================================
// ANIMATOR SYSTEM
// ============================================================================

/// System that manages animator state transitions
/// System that manages animator state transitions
pub fn animator_system(_query: Query<(&mut AnimatorController, Option<&mut AnimationPlayer>)>) {
    // Logic disabled for WASM fix
}

// ============================================================================
// PLUGIN
// ============================================================================

pub struct AnimatorPlugin;

impl Plugin for AnimatorPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AnimatorEditorState>();

        app.add_systems(Update, animator_system);
    }
}

// ============================================================================
// ANIMATOR UI
// ============================================================================

pub fn animator_inspector(
    ui: &mut egui::Ui,
    controller: &mut AnimatorController,
    player: Option<&super::animation::AnimationPlayer>,
) {
    ui.label("Animator Controller Inspector");
    ui.label(format!("States: {}", controller.states.len()));
    ui.label(format!("Transitions: {}", controller.transitions.len()));
    ui.label(format!("Parameters: {}", controller.parameters.len()));

    if let Some(current) = &controller.current_state {
        ui.label(format!("Current State: {}", current));
    }
}

pub fn animator_editor_ui(
    ctx: &egui::Context,
    state: &mut AnimatorEditorState,
    controller: &mut AnimatorController,
    available_clips: &[String],
) {
    egui::Window::new("Animator Editor")
        .open(&mut state.is_open)
        .show(ctx, |ui| {
            ui.label("Animator Editor Placeholder");
            ui.label("The full animator editor implementation was lost or is missing.");
            ui.label("Please restore it from a previous version if possible.");
        });
}
