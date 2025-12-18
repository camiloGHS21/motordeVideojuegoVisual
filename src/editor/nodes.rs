use bevy::prelude::*;
use bevy_egui::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub enum PinType {
    Flow,    // Execution flow (white)
    Number,  // Float numbers (green)
    Bool,    // True/False (red)
    Vector3, // 3D vector (blue)
    String,  // Text (yellow)
    Entity,  // Entity reference (purple)
    Any,     // Any type (gray)
}

#[derive(Clone, Debug)]
pub struct Pin {
    pub name: String,
    pub data_type: PinType,
}

// ============================================================================
// NODE TYPES - All available node categories
// ============================================================================

#[derive(Clone, Debug, PartialEq)]
pub enum NodeType {
    // === EVENTS ===
    EventStart,
    EventUpdate,
    EventFixedUpdate,
    EventKeyPressed,
    EventKeyReleased,
    EventMouseClick,
    EventCollisionEnter,
    EventCollisionExit,
    EventTriggerEnter,
    EventTimer,
    EventCustom,

    // === FLOW CONTROL ===
    FlowBranch,
    FlowSequence,
    FlowForLoop,
    FlowWhileLoop,
    FlowDelay,
    FlowDoOnce,
    FlowFlipFlop,
    FlowGate,

    // === VARIABLES ===
    VarGet,
    VarSet,
    VarNumber,
    VarBool,
    VarString,
    VarVector3,

    // === INPUT ===
    InputGetKey,
    InputGetKeyDown,
    InputGetKeyUp,
    InputGetAxis,
    InputGetMousePosition,
    InputGetMouseButton,

    // === MATH ===
    MathAdd,
    MathSubtract,
    MathMultiply,
    MathDivide,
    MathPower,
    MathSqrt,
    MathAbs,
    MathSin,
    MathCos,
    MathRandom,
    MathRandomRange,
    MathClamp,
    MathLerp,
    MathMin,
    MathMax,

    // === LOGIC ===
    LogicAnd,
    LogicOr,
    LogicNot,
    LogicEquals,
    LogicNotEquals,
    LogicGreater,
    LogicLess,
    LogicGreaterEqual,
    LogicLessEqual,

    // === VECTORS ===
    VectorMake,
    VectorBreak,
    VectorAdd,
    VectorSubtract,
    VectorMultiply,
    VectorNormalize,
    VectorDistance,
    VectorDot,
    VectorCross,
    VectorLerp,

    // === TRANSFORM ===
    TransformGetPosition,
    TransformSetPosition,
    TransformGetRotation,
    TransformSetRotation,
    TransformGetScale,
    TransformSetScale,
    TransformTranslate,
    TransformRotate,
    TransformLookAt,

    // === PHYSICS ===
    PhysicsAddForce,
    PhysicsAddImpulse,
    PhysicsSetVelocity,
    PhysicsGetVelocity,
    PhysicsRaycast,
    PhysicsOverlapSphere,

    // === ENTITY ===
    EntityGetSelf,
    EntityFindByName,
    EntityFindByTag,
    EntitySpawn,
    EntityDestroy,
    EntityGetComponent,
    EntitySetActive,

    // === AUDIO ===
    AudioPlaySound,
    AudioPlayMusic,
    AudioStopMusic,
    AudioSetVolume,

    // === ANIMATION ===
    AnimPlay,
    AnimStop,
    AnimSetSpeed,
    AnimIsPlaying,
    AnimSetFloat,
    AnimSetBool,
    AnimSetTrigger,
    AnimGetFloat,
    AnimGetBool,

    // === TIME ===
    TimeGetDelta,
    TimeGetElapsed,
    TimeGetScale,
    TimeSetScale,

    // === DEBUG ===
    DebugPrint,
    DebugLog,
    DebugDrawLine,
    DebugDrawSphere,

    // === GAME ===
    GameLoadScene,
    GameQuit,
    GamePause,
    GameResume,

    // === UI ===
    UIShowText,
    UIHideText,
    UISetHealth,
    UISetScore,
}

// ============================================================================
// NODE STRUCTURE
// ============================================================================

#[derive(Clone, Debug)]
pub struct Node {
    pub id: usize,
    pub name: String,
    pub pos: Pos2,
    pub node_type: NodeType,
    pub inputs: Vec<Pin>,
    pub outputs: Vec<Pin>,
    pub values: HashMap<String, String>, // Editable values in the node
}

// ============================================================================
// NODE GRAPH RESOURCE
// ============================================================================

#[derive(Resource, Clone)]
pub struct NodeGraph {
    pub nodes: Vec<Node>,
    pub connections: Vec<(usize, usize, usize, usize)>,
    pub next_id: usize,
    pub dragging_node: Option<usize>,
    pub connecting_start: Option<(usize, usize, bool)>, // (node_id, pin_idx, is_output)
    pub context_menu_pos: Option<Pos2>,
    pub variables: HashMap<String, ScriptValue>,
    pub pan_offset: Vec2,
    pub selected_node: Option<usize>,
}

impl Default for NodeGraph {
    fn default() -> Self {
        Self {
            nodes: Vec::new(),
            connections: Vec::new(),
            next_id: 0,
            dragging_node: None,
            connecting_start: None,
            context_menu_pos: None,
            variables: HashMap::new(),
            pan_offset: Vec2::ZERO,
            selected_node: None,
        }
    }
}

#[derive(Clone, Debug)]
pub enum ScriptValue {
    Number(f32),
    Bool(bool),
    String(String),
    Vector3(f32, f32, f32),
    Entity(Option<Entity>),
}

impl NodeGraph {
    pub fn add_node(&mut self, name: &str, pos: Pos2, node_type: NodeType) {
        let (inputs, outputs) = get_node_pins(&node_type);
        let values = get_default_values(&node_type);

        self.nodes.push(Node {
            id: self.next_id,
            name: name.to_string(),
            pos: pos + self.pan_offset,
            node_type,
            inputs,
            outputs,
            values,
        });
        self.next_id += 1;
    }

    pub fn delete_selected(&mut self) {
        if let Some(id) = self.selected_node {
            self.nodes.retain(|n| n.id != id);
            self.connections.retain(|(s, _, e, _)| *s != id && *e != id);
            self.selected_node = None;
        }
    }
}

// ============================================================================
// SCRIPT SERIALIZATION
// ============================================================================

#[derive(Serialize, Deserialize)]
pub struct ScriptData {
    pub nodes: Vec<SerializedNode>,
    pub connections: Vec<(usize, usize, usize, usize)>,
}

#[derive(Serialize, Deserialize)]
pub struct SerializedNode {
    pub id: usize,
    pub name: String,
    pub pos_x: f32,
    pub pos_y: f32,
    pub node_type: String,
    pub values: HashMap<String, String>,
}

impl ScriptData {
    pub fn from_graph(graph: &NodeGraph) -> Self {
        Self {
            nodes: graph
                .nodes
                .iter()
                .map(|n| SerializedNode {
                    id: n.id,
                    name: n.name.clone(),
                    pos_x: n.pos.x,
                    pos_y: n.pos.y,
                    node_type: format!("{:?}", n.node_type),
                    values: n.values.clone(),
                })
                .collect(),
            connections: graph.connections.clone(),
        }
    }

    pub fn apply_to_graph(&self, graph: &mut NodeGraph) {
        graph.nodes.clear();
        graph.connections = self.connections.clone();
        graph.next_id = 0;

        for sn in &self.nodes {
            let node_type = string_to_node_type(&sn.node_type);
            let (inputs, outputs) = get_node_pins(&node_type);

            graph.nodes.push(Node {
                id: sn.id,
                name: sn.name.clone(),
                pos: Pos2::new(sn.pos_x, sn.pos_y),
                node_type,
                inputs,
                outputs,
                values: sn.values.clone(),
            });

            if sn.id >= graph.next_id {
                graph.next_id = sn.id + 1;
            }
        }
    }
}

fn string_to_node_type(s: &str) -> NodeType {
    match s {
        "EventStart" => NodeType::EventStart,
        "EventUpdate" => NodeType::EventUpdate,
        "EventFixedUpdate" => NodeType::EventFixedUpdate,
        "EventKeyPressed" => NodeType::EventKeyPressed,
        "EventKeyReleased" => NodeType::EventKeyReleased,
        "EventMouseClick" => NodeType::EventMouseClick,
        "EventCollisionEnter" => NodeType::EventCollisionEnter,
        "EventTimer" => NodeType::EventTimer,
        "EventCustom" => NodeType::EventCustom,
        "FlowBranch" => NodeType::FlowBranch,
        "FlowSequence" => NodeType::FlowSequence,
        "FlowForLoop" => NodeType::FlowForLoop,
        "FlowWhileLoop" => NodeType::FlowWhileLoop,
        "FlowDelay" => NodeType::FlowDelay,
        "FlowDoOnce" => NodeType::FlowDoOnce,
        "FlowFlipFlop" => NodeType::FlowFlipFlop,
        "VarGet" => NodeType::VarGet,
        "VarSet" => NodeType::VarSet,
        "VarNumber" => NodeType::VarNumber,
        "VarBool" => NodeType::VarBool,
        "VarString" => NodeType::VarString,
        "VarVector3" => NodeType::VarVector3,
        "InputGetKey" => NodeType::InputGetKey,
        "InputGetKeyDown" => NodeType::InputGetKeyDown,
        "InputGetAxis" => NodeType::InputGetAxis,
        "MathAdd" => NodeType::MathAdd,
        "MathSubtract" => NodeType::MathSubtract,
        "MathMultiply" => NodeType::MathMultiply,
        "MathDivide" => NodeType::MathDivide,
        "MathRandom" => NodeType::MathRandom,
        "MathRandomRange" => NodeType::MathRandomRange,
        "LogicAnd" => NodeType::LogicAnd,
        "LogicOr" => NodeType::LogicOr,
        "LogicNot" => NodeType::LogicNot,
        "LogicEquals" => NodeType::LogicEquals,
        "LogicGreater" => NodeType::LogicGreater,
        "LogicLess" => NodeType::LogicLess,
        "TransformTranslate" => NodeType::TransformTranslate,
        "TransformRotate" => NodeType::TransformRotate,
        "TransformSetPosition" => NodeType::TransformSetPosition,
        "TransformGetPosition" => NodeType::TransformGetPosition,
        "PhysicsAddForce" => NodeType::PhysicsAddForce,
        "PhysicsAddImpulse" => NodeType::PhysicsAddImpulse,
        "PhysicsSetVelocity" => NodeType::PhysicsSetVelocity,
        "EntitySpawn" => NodeType::EntitySpawn,
        "EntityDestroy" => NodeType::EntityDestroy,
        "EntityFindByName" => NodeType::EntityFindByName,
        "AudioPlaySound" => NodeType::AudioPlaySound,
        "AudioPlayMusic" => NodeType::AudioPlayMusic,
        "TimeGetDelta" => NodeType::TimeGetDelta,
        "TimeGetElapsed" => NodeType::TimeGetElapsed,
        "DebugPrint" => NodeType::DebugPrint,
        "DebugLog" => NodeType::DebugLog,
        "GamePause" => NodeType::GamePause,
        "GameResume" => NodeType::GameResume,
        "GameLoadScene" => NodeType::GameLoadScene,
        "UISetScore" => NodeType::UISetScore,
        "UISetHealth" => NodeType::UISetHealth,
        "AnimSetSpeed" => NodeType::AnimSetSpeed,
        "AnimIsPlaying" => NodeType::AnimIsPlaying,
        "AnimSetFloat" => NodeType::AnimSetFloat,
        "AnimSetBool" => NodeType::AnimSetBool,
        "AnimSetTrigger" => NodeType::AnimSetTrigger,
        "AnimGetFloat" => NodeType::AnimGetFloat,
        "AnimGetBool" => NodeType::AnimGetBool,
        _ => NodeType::DebugPrint,
    }
}

// ============================================================================
// NODE PIN DEFINITIONS
// ============================================================================

fn get_node_pins(node_type: &NodeType) -> (Vec<Pin>, Vec<Pin>) {
    match node_type {
        // === EVENTS ===
        NodeType::EventStart | NodeType::EventUpdate | NodeType::EventFixedUpdate => {
            (vec![], vec![flow_pin("▶")])
        }
        NodeType::EventKeyPressed | NodeType::EventKeyReleased => {
            (vec![], vec![flow_pin("▶"), string_pin("Key")])
        }
        NodeType::EventMouseClick => (
            vec![],
            vec![flow_pin("▶"), num_pin("Button"), vec3_pin("Position")],
        ),
        NodeType::EventCollisionEnter
        | NodeType::EventCollisionExit
        | NodeType::EventTriggerEnter => (vec![], vec![flow_pin("▶"), entity_pin("Other")]),
        NodeType::EventTimer => (vec![num_pin("Interval")], vec![flow_pin("▶")]),
        NodeType::EventCustom => (vec![], vec![flow_pin("▶")]),

        // === FLOW CONTROL ===
        NodeType::FlowBranch => (
            vec![flow_pin("▶"), bool_pin("Condition")],
            vec![flow_pin("True"), flow_pin("False")],
        ),
        NodeType::FlowSequence => (
            vec![flow_pin("▶")],
            vec![flow_pin("1"), flow_pin("2"), flow_pin("3")],
        ),
        NodeType::FlowForLoop => (
            vec![flow_pin("▶"), num_pin("Start"), num_pin("End")],
            vec![flow_pin("Loop"), num_pin("Index"), flow_pin("Done")],
        ),
        NodeType::FlowWhileLoop => (
            vec![flow_pin("▶"), bool_pin("Condition")],
            vec![flow_pin("Loop"), flow_pin("Done")],
        ),
        NodeType::FlowDelay => (vec![flow_pin("▶"), num_pin("Seconds")], vec![flow_pin("▶")]),
        NodeType::FlowDoOnce => (vec![flow_pin("▶"), flow_pin("Reset")], vec![flow_pin("▶")]),
        NodeType::FlowFlipFlop => (
            vec![flow_pin("▶")],
            vec![flow_pin("A"), flow_pin("B"), bool_pin("IsA")],
        ),
        NodeType::FlowGate => (
            vec![
                flow_pin("▶"),
                flow_pin("Open"),
                flow_pin("Close"),
                bool_pin("Start"),
            ],
            vec![flow_pin("▶")],
        ),

        // === VARIABLES ===
        NodeType::VarGet => (vec![string_pin("Name")], vec![any_pin("Value")]),
        NodeType::VarSet => (
            vec![flow_pin("▶"), string_pin("Name"), any_pin("Value")],
            vec![flow_pin("▶")],
        ),
        NodeType::VarNumber => (vec![], vec![num_pin("Value")]),
        NodeType::VarBool => (vec![], vec![bool_pin("Value")]),
        NodeType::VarString => (vec![], vec![string_pin("Value")]),
        NodeType::VarVector3 => (vec![], vec![vec3_pin("Value")]),

        // === INPUT ===
        NodeType::InputGetKey | NodeType::InputGetKeyDown | NodeType::InputGetKeyUp => {
            (vec![string_pin("Key")], vec![bool_pin("Pressed")])
        }
        NodeType::InputGetAxis => (
            vec![string_pin("Axis")],
            vec![num_pin("Horizontal"), num_pin("Vertical")],
        ),
        NodeType::InputGetMousePosition => (
            vec![],
            vec![vec3_pin("Position"), num_pin("X"), num_pin("Y")],
        ),
        NodeType::InputGetMouseButton => (vec![num_pin("Button")], vec![bool_pin("Pressed")]),

        // === MATH ===
        NodeType::MathAdd
        | NodeType::MathSubtract
        | NodeType::MathMultiply
        | NodeType::MathDivide
        | NodeType::MathPower
        | NodeType::MathMin
        | NodeType::MathMax => (vec![num_pin("A"), num_pin("B")], vec![num_pin("Result")]),
        NodeType::MathSqrt | NodeType::MathAbs | NodeType::MathSin | NodeType::MathCos => {
            (vec![num_pin("Value")], vec![num_pin("Result")])
        }
        NodeType::MathRandom => (vec![], vec![num_pin("Value")]),
        NodeType::MathRandomRange => (vec![num_pin("Min"), num_pin("Max")], vec![num_pin("Value")]),
        NodeType::MathClamp => (
            vec![num_pin("Value"), num_pin("Min"), num_pin("Max")],
            vec![num_pin("Result")],
        ),
        NodeType::MathLerp => (
            vec![num_pin("A"), num_pin("B"), num_pin("T")],
            vec![num_pin("Result")],
        ),

        // === LOGIC ===
        NodeType::LogicAnd | NodeType::LogicOr => {
            (vec![bool_pin("A"), bool_pin("B")], vec![bool_pin("Result")])
        }
        NodeType::LogicNot => (vec![bool_pin("Value")], vec![bool_pin("Result")]),
        NodeType::LogicEquals
        | NodeType::LogicNotEquals
        | NodeType::LogicGreater
        | NodeType::LogicLess
        | NodeType::LogicGreaterEqual
        | NodeType::LogicLessEqual => (vec![num_pin("A"), num_pin("B")], vec![bool_pin("Result")]),

        // === VECTORS ===
        NodeType::VectorMake => (
            vec![num_pin("X"), num_pin("Y"), num_pin("Z")],
            vec![vec3_pin("Vector")],
        ),
        NodeType::VectorBreak => (
            vec![vec3_pin("Vector")],
            vec![num_pin("X"), num_pin("Y"), num_pin("Z")],
        ),
        NodeType::VectorAdd | NodeType::VectorSubtract => {
            (vec![vec3_pin("A"), vec3_pin("B")], vec![vec3_pin("Result")])
        }
        NodeType::VectorMultiply => (
            vec![vec3_pin("Vector"), num_pin("Scalar")],
            vec![vec3_pin("Result")],
        ),
        NodeType::VectorNormalize => (vec![vec3_pin("Vector")], vec![vec3_pin("Result")]),
        NodeType::VectorDistance | NodeType::VectorDot => {
            (vec![vec3_pin("A"), vec3_pin("B")], vec![num_pin("Result")])
        }
        NodeType::VectorCross => (vec![vec3_pin("A"), vec3_pin("B")], vec![vec3_pin("Result")]),
        NodeType::VectorLerp => (
            vec![vec3_pin("A"), vec3_pin("B"), num_pin("T")],
            vec![vec3_pin("Result")],
        ),

        // === TRANSFORM ===
        NodeType::TransformGetPosition
        | NodeType::TransformGetRotation
        | NodeType::TransformGetScale => (vec![entity_pin("Target")], vec![vec3_pin("Value")]),
        NodeType::TransformSetPosition
        | NodeType::TransformSetRotation
        | NodeType::TransformSetScale => (
            vec![flow_pin("▶"), entity_pin("Target"), vec3_pin("Value")],
            vec![flow_pin("▶")],
        ),
        NodeType::TransformTranslate | NodeType::TransformRotate => (
            vec![flow_pin("▶"), entity_pin("Target"), vec3_pin("Amount")],
            vec![flow_pin("▶")],
        ),
        NodeType::TransformLookAt => (
            vec![flow_pin("▶"), entity_pin("Target"), vec3_pin("Position")],
            vec![flow_pin("▶")],
        ),

        // === PHYSICS ===
        NodeType::PhysicsAddForce | NodeType::PhysicsAddImpulse | NodeType::PhysicsSetVelocity => (
            vec![flow_pin("▶"), entity_pin("Target"), vec3_pin("Force")],
            vec![flow_pin("▶")],
        ),
        NodeType::PhysicsGetVelocity => (vec![entity_pin("Target")], vec![vec3_pin("Velocity")]),
        NodeType::PhysicsRaycast => (
            vec![
                vec3_pin("Origin"),
                vec3_pin("Direction"),
                num_pin("Distance"),
            ],
            vec![bool_pin("Hit"), entity_pin("Entity"), vec3_pin("Point")],
        ),
        NodeType::PhysicsOverlapSphere => (
            vec![vec3_pin("Center"), num_pin("Radius")],
            vec![bool_pin("Found"), entity_pin("Entities")],
        ),

        // === ENTITY ===
        NodeType::EntityGetSelf => (vec![], vec![entity_pin("Self")]),
        NodeType::EntityFindByName => (
            vec![string_pin("Name")],
            vec![entity_pin("Entity"), bool_pin("Found")],
        ),
        NodeType::EntityFindByTag => (vec![string_pin("Tag")], vec![entity_pin("Entities")]),
        NodeType::EntitySpawn => (
            vec![flow_pin("▶"), string_pin("Type"), vec3_pin("Position")],
            vec![flow_pin("▶"), entity_pin("Spawned")],
        ),
        NodeType::EntityDestroy => (
            vec![flow_pin("▶"), entity_pin("Target")],
            vec![flow_pin("▶")],
        ),
        NodeType::EntityGetComponent => (
            vec![entity_pin("Target"), string_pin("Component")],
            vec![any_pin("Component"), bool_pin("Found")],
        ),
        NodeType::EntitySetActive => (
            vec![flow_pin("▶"), entity_pin("Target"), bool_pin("Active")],
            vec![flow_pin("▶")],
        ),

        // === AUDIO ===
        NodeType::AudioPlaySound => (
            vec![flow_pin("▶"), string_pin("Sound"), num_pin("Volume")],
            vec![flow_pin("▶")],
        ),
        NodeType::AudioPlayMusic | NodeType::AudioStopMusic => (
            vec![flow_pin("▶"), string_pin("Music")],
            vec![flow_pin("▶")],
        ),
        NodeType::AudioSetVolume => (vec![flow_pin("▶"), num_pin("Volume")], vec![flow_pin("▶")]),

        // === ANIMATION ===
        NodeType::AnimPlay | NodeType::AnimStop => (
            vec![flow_pin("▶"), entity_pin("Target"), string_pin("Animation")],
            vec![flow_pin("▶")],
        ),
        NodeType::AnimSetSpeed => (
            vec![flow_pin("▶"), entity_pin("Target"), num_pin("Speed")],
            vec![flow_pin("▶")],
        ),
        NodeType::AnimIsPlaying => (
            vec![entity_pin("Target"), string_pin("Animation")],
            vec![bool_pin("Playing")],
        ),
        NodeType::AnimSetFloat => (
            vec![
                flow_pin("▶"),
                entity_pin("Target"),
                string_pin("Name"),
                num_pin("Value"),
            ],
            vec![flow_pin("▶")],
        ),
        NodeType::AnimSetBool => (
            vec![
                flow_pin("▶"),
                entity_pin("Target"),
                string_pin("Name"),
                bool_pin("Value"),
            ],
            vec![flow_pin("▶")],
        ),
        NodeType::AnimSetTrigger => (
            vec![flow_pin("▶"), entity_pin("Target"), string_pin("Name")],
            vec![flow_pin("▶")],
        ),
        NodeType::AnimGetFloat => (
            vec![entity_pin("Target"), string_pin("Name")],
            vec![num_pin("Value")],
        ),
        NodeType::AnimGetBool => (
            vec![entity_pin("Target"), string_pin("Name")],
            vec![bool_pin("Value")],
        ),

        // === TIME ===
        NodeType::TimeGetDelta => (vec![], vec![num_pin("Delta")]),
        NodeType::TimeGetElapsed => (vec![], vec![num_pin("Seconds")]),
        NodeType::TimeGetScale | NodeType::TimeSetScale => {
            (vec![num_pin("Scale")], vec![num_pin("Scale")])
        }

        // === DEBUG ===
        NodeType::DebugPrint | NodeType::DebugLog => (
            vec![flow_pin("▶"), string_pin("Message")],
            vec![flow_pin("▶")],
        ),
        NodeType::DebugDrawLine => (
            vec![
                flow_pin("▶"),
                vec3_pin("Start"),
                vec3_pin("End"),
                num_pin("Duration"),
            ],
            vec![flow_pin("▶")],
        ),
        NodeType::DebugDrawSphere => (
            vec![
                flow_pin("▶"),
                vec3_pin("Center"),
                num_pin("Radius"),
                num_pin("Duration"),
            ],
            vec![flow_pin("▶")],
        ),

        // === GAME ===
        NodeType::GameLoadScene => (vec![flow_pin("▶"), string_pin("Scene")], vec![]),
        NodeType::GameQuit => (vec![flow_pin("▶")], vec![]),
        NodeType::GamePause | NodeType::GameResume => (vec![flow_pin("▶")], vec![flow_pin("▶")]),

        // === UI ===
        NodeType::UIShowText | NodeType::UIHideText => {
            (vec![flow_pin("▶"), string_pin("Text")], vec![flow_pin("▶")])
        }
        NodeType::UISetHealth | NodeType::UISetScore => {
            (vec![flow_pin("▶"), num_pin("Value")], vec![flow_pin("▶")])
        }
    }
}

fn flow_pin(name: &str) -> Pin {
    Pin {
        name: name.to_string(),
        data_type: PinType::Flow,
    }
}
fn num_pin(name: &str) -> Pin {
    Pin {
        name: name.to_string(),
        data_type: PinType::Number,
    }
}
fn bool_pin(name: &str) -> Pin {
    Pin {
        name: name.to_string(),
        data_type: PinType::Bool,
    }
}
fn string_pin(name: &str) -> Pin {
    Pin {
        name: name.to_string(),
        data_type: PinType::String,
    }
}
fn vec3_pin(name: &str) -> Pin {
    Pin {
        name: name.to_string(),
        data_type: PinType::Vector3,
    }
}
fn entity_pin(name: &str) -> Pin {
    Pin {
        name: name.to_string(),
        data_type: PinType::Entity,
    }
}
fn any_pin(name: &str) -> Pin {
    Pin {
        name: name.to_string(),
        data_type: PinType::Any,
    }
}

fn get_default_values(node_type: &NodeType) -> HashMap<String, String> {
    let mut values = HashMap::new();
    match node_type {
        NodeType::VarNumber => {
            values.insert("value".to_string(), "0".to_string());
        }
        NodeType::VarBool => {
            values.insert("value".to_string(), "false".to_string());
        }
        NodeType::VarString => {
            values.insert("value".to_string(), "".to_string());
        }
        NodeType::InputGetKey | NodeType::InputGetKeyDown | NodeType::InputGetKeyUp => {
            values.insert("key".to_string(), "W".to_string());
        }
        NodeType::FlowDelay => {
            values.insert("seconds".to_string(), "1.0".to_string());
        }
        NodeType::EventTimer => {
            values.insert("interval".to_string(), "1.0".to_string());
        }
        NodeType::EventCustom => {
            values.insert("event_name".to_string(), "MyEvent".to_string());
        }
        NodeType::AnimSetFloat => {
            values.insert("param".to_string(), "Speed".to_string());
            values.insert("value".to_string(), "0.0".to_string());
        }
        NodeType::AnimSetBool => {
            values.insert("param".to_string(), "IsMoving".to_string());
            values.insert("value".to_string(), "false".to_string());
        }
        NodeType::AnimSetTrigger => {
            values.insert("param".to_string(), "Jump".to_string());
        }
        NodeType::AnimGetFloat => {
            values.insert("param".to_string(), "Speed".to_string());
        }
        NodeType::AnimGetBool => {
            values.insert("param".to_string(), "IsMoving".to_string());
        }
        NodeType::AnimPlay => {
            values.insert("anim_name".to_string(), "Idle".to_string());
        }
        _ => {}
    }
    values
}

fn get_node_color(node_type: &NodeType) -> Color32 {
    match node_type {
        // Events - Red
        NodeType::EventStart
        | NodeType::EventUpdate
        | NodeType::EventFixedUpdate
        | NodeType::EventKeyPressed
        | NodeType::EventKeyReleased
        | NodeType::EventMouseClick
        | NodeType::EventCollisionEnter
        | NodeType::EventCollisionExit
        | NodeType::EventTriggerEnter
        | NodeType::EventTimer
        | NodeType::EventCustom => Color32::from_rgb(180, 60, 60),

        // Flow Control - Orange
        NodeType::FlowBranch
        | NodeType::FlowSequence
        | NodeType::FlowForLoop
        | NodeType::FlowWhileLoop
        | NodeType::FlowDelay
        | NodeType::FlowDoOnce
        | NodeType::FlowFlipFlop
        | NodeType::FlowGate => Color32::from_rgb(200, 120, 50),

        // Variables - Green
        NodeType::VarGet
        | NodeType::VarSet
        | NodeType::VarNumber
        | NodeType::VarBool
        | NodeType::VarString
        | NodeType::VarVector3 => Color32::from_rgb(60, 160, 60),

        // Input - Yellow
        NodeType::InputGetKey
        | NodeType::InputGetKeyDown
        | NodeType::InputGetKeyUp
        | NodeType::InputGetAxis
        | NodeType::InputGetMousePosition
        | NodeType::InputGetMouseButton => Color32::from_rgb(200, 180, 50),

        // Math - Teal
        NodeType::MathAdd
        | NodeType::MathSubtract
        | NodeType::MathMultiply
        | NodeType::MathDivide
        | NodeType::MathPower
        | NodeType::MathSqrt
        | NodeType::MathAbs
        | NodeType::MathSin
        | NodeType::MathCos
        | NodeType::MathRandom
        | NodeType::MathRandomRange
        | NodeType::MathClamp
        | NodeType::MathLerp
        | NodeType::MathMin
        | NodeType::MathMax => Color32::from_rgb(60, 150, 150),

        // Logic - Purple
        NodeType::LogicAnd
        | NodeType::LogicOr
        | NodeType::LogicNot
        | NodeType::LogicEquals
        | NodeType::LogicNotEquals
        | NodeType::LogicGreater
        | NodeType::LogicLess
        | NodeType::LogicGreaterEqual
        | NodeType::LogicLessEqual => Color32::from_rgb(140, 60, 180),

        // Vectors - Blue
        NodeType::VectorMake
        | NodeType::VectorBreak
        | NodeType::VectorAdd
        | NodeType::VectorSubtract
        | NodeType::VectorMultiply
        | NodeType::VectorNormalize
        | NodeType::VectorDistance
        | NodeType::VectorDot
        | NodeType::VectorCross
        | NodeType::VectorLerp => Color32::from_rgb(60, 100, 200),

        // Transform - Cyan
        NodeType::TransformGetPosition
        | NodeType::TransformSetPosition
        | NodeType::TransformGetRotation
        | NodeType::TransformSetRotation
        | NodeType::TransformGetScale
        | NodeType::TransformSetScale
        | NodeType::TransformTranslate
        | NodeType::TransformRotate
        | NodeType::TransformLookAt => Color32::from_rgb(60, 180, 180),

        // Physics - Light Blue
        NodeType::PhysicsAddForce
        | NodeType::PhysicsAddImpulse
        | NodeType::PhysicsSetVelocity
        | NodeType::PhysicsGetVelocity
        | NodeType::PhysicsRaycast
        | NodeType::PhysicsOverlapSphere => Color32::from_rgb(100, 150, 220),

        // Entity - Pink
        NodeType::EntityGetSelf
        | NodeType::EntityFindByName
        | NodeType::EntityFindByTag
        | NodeType::EntitySpawn
        | NodeType::EntityDestroy
        | NodeType::EntityGetComponent
        | NodeType::EntitySetActive => Color32::from_rgb(200, 100, 150),

        // Audio - Purple
        NodeType::AudioPlaySound
        | NodeType::AudioPlayMusic
        | NodeType::AudioStopMusic
        | NodeType::AudioSetVolume => Color32::from_rgb(150, 80, 180),

        // Animation - Teal/Cyan
        NodeType::AnimPlay
        | NodeType::AnimStop
        | NodeType::AnimSetSpeed
        | NodeType::AnimIsPlaying
        | NodeType::AnimSetFloat
        | NodeType::AnimSetBool
        | NodeType::AnimSetTrigger
        | NodeType::AnimGetFloat
        | NodeType::AnimGetBool => Color32::from_rgb(0, 200, 200),

        // Time - Gold
        NodeType::TimeGetDelta
        | NodeType::TimeGetElapsed
        | NodeType::TimeGetScale
        | NodeType::TimeSetScale => Color32::from_rgb(200, 170, 60),

        // Debug - Gray
        NodeType::DebugPrint
        | NodeType::DebugLog
        | NodeType::DebugDrawLine
        | NodeType::DebugDrawSphere => Color32::from_rgb(120, 120, 120),

        // Game - Dark Red
        NodeType::GameLoadScene
        | NodeType::GameQuit
        | NodeType::GamePause
        | NodeType::GameResume => Color32::from_rgb(150, 50, 80),

        // UI - Light Green
        NodeType::UIShowText
        | NodeType::UIHideText
        | NodeType::UISetHealth
        | NodeType::UISetScore => Color32::from_rgb(120, 200, 120),
    }
}

fn get_pin_color(pin_type: &PinType) -> Color32 {
    match pin_type {
        PinType::Flow => Color32::WHITE,
        PinType::Number => Color32::from_rgb(60, 160, 60),
        PinType::Bool => Color32::from_rgb(180, 60, 60),
        PinType::Vector3 => Color32::from_rgb(60, 100, 200),
        PinType::String => Color32::from_rgb(200, 180, 50),
        PinType::Entity => Color32::from_rgb(200, 100, 150),
        PinType::Any => Color32::GRAY,
    }
}

pub fn nodes_ui(
    ui: &mut egui::Ui,
    script: &mut super::ScriptAsset,
    _project_root: std::path::PathBuf,
) {
    // Top bar for script actions
    ui.horizontal(|ui| {
        ui.label(format!("Script: {}", script.name));
        ui.separator();

        if ui.button("💾 Guardar Script").clicked() {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("Script", &["json"])
                .save_file()
            {
                // TODO: Save ScriptAsset properly (including type and code)
                // For now, we just save the graph for visual scripts
                if script.script_type == super::ScriptType::Visual {
                    if let Ok(json) =
                        serde_json::to_string_pretty(&ScriptData::from_graph(&script.graph))
                    {
                        let _ = std::fs::write(path, json);
                    }
                }
            }
        }
        if ui.button("📂 Cargar Script").clicked() {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("Script", &["json"])
                .pick_file()
            {
                if let Ok(json) = std::fs::read_to_string(path) {
                    if let Ok(loaded_data) = serde_json::from_str::<ScriptData>(&json) {
                        loaded_data.apply_to_graph(&mut script.graph);
                    }
                }
            }
        }
        ui.separator();

        match script.script_type {
            super::ScriptType::Visual => {
                if ui.button("❌ Eliminar Nodo").clicked() {
                    script.graph.delete_selected();
                }
                ui.label(format!("Nodos: {}", script.graph.nodes.len()));
            }
            super::ScriptType::Python => {
                ui.label("Python Mode");
                if ui.button("📖 Documentación").clicked() {
                    script.show_docs_modal = true;
                }
            }
        }
    });

    match script.script_type {
        super::ScriptType::Visual => {
            let graph = &mut script.graph;
            let (response, painter) =
                ui.allocate_painter(ui.available_size(), Sense::click_and_drag());
            let rect = response.rect;

            // Background with grid
            painter.rect_filled(rect, 0.0, Color32::from_rgb(30, 30, 35));
            draw_grid(&painter, rect, 25.0, Color32::from_rgb(40, 40, 45));
            draw_grid(&painter, rect, 100.0, Color32::from_rgb(50, 50, 55));

            // Handle panning with middle mouse
            if response.dragged_by(egui::PointerButton::Middle) {
                graph.pan_offset += response.drag_delta();
            }

            // Context Menu
            if response.clicked_by(egui::PointerButton::Secondary) {
                if let Some(pointer_pos) = response.interact_pointer_pos() {
                    graph.context_menu_pos = Some(pointer_pos);
                }
            }

            // Draw context menu
            if let Some(pos) = graph.context_menu_pos {
                draw_context_menu(ui, graph, pos);
            }

            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                graph.context_menu_pos = None;
            }

            if ui.input(|i| i.key_pressed(egui::Key::Delete)) {
                graph.delete_selected();
            }

            // Draw connections
            for &(start_id, start_pin, end_id, end_pin) in &graph.connections {
                if let (Some(start_node), Some(end_node)) = (
                    graph.nodes.iter().find(|n| n.id == start_id),
                    graph.nodes.iter().find(|n| n.id == end_id),
                ) {
                    let node_width = 170.0;
                    let start_pos =
                        start_node.pos + Vec2::new(node_width, 32.0 + (start_pin as f32 * 24.0));
                    let end_pos = end_node.pos + Vec2::new(0.0, 32.0 + (end_pin as f32 * 24.0));

                    let color = start_node
                        .outputs
                        .get(start_pin)
                        .map(|p| get_pin_color(&p.data_type))
                        .unwrap_or(Color32::GRAY);

                    draw_bezier_connection(&painter, start_pos, end_pos, color);
                }
            }

            // Draw connection being made
            if let Some((start_id, start_pin, is_output)) = graph.connecting_start {
                if let Some(pointer_pos) = response.hover_pos() {
                    if let Some(node) = graph.nodes.iter().find(|n| n.id == start_id) {
                        let node_width = 170.0;
                        let pin_pos = if is_output {
                            node.pos + Vec2::new(node_width, 32.0 + (start_pin as f32 * 24.0))
                        } else {
                            node.pos + Vec2::new(0.0, 32.0 + (start_pin as f32 * 24.0))
                        };
                        painter.line_segment(
                            [pin_pos, pointer_pos],
                            Stroke::new(2.0, Color32::YELLOW),
                        );
                    }
                }
            }

            // Draw nodes
            let mut node_to_move = None;
            let mut delta = Vec2::ZERO;
            let mut connection_event = None;

            if response.dragged_by(egui::PointerButton::Primary) {
                delta = response.drag_delta();
            }

            // Capture state before loop
            let selected_node_id = graph.selected_node;
            let connecting_start = graph.connecting_start;
            let mut new_selected_node = None;
            let mut new_connecting_start = None;

            for node in &mut graph.nodes {
                let node_width = 170.0;
                let node_height = 28.0 + (node.inputs.len().max(node.outputs.len()) as f32 * 24.0);
                let node_rect = Rect::from_min_size(node.pos, Vec2::new(node_width, node_height));
                let is_selected = selected_node_id == Some(node.id);

                // Check interaction
                if let Some(pointer_pos) = response.hover_pos() {
                    if node_rect.contains(pointer_pos) {
                        if response.clicked_by(egui::PointerButton::Primary) {
                            new_selected_node = Some(node.id);
                        }
                        if response.dragged_by(egui::PointerButton::Primary)
                            && !connecting_start.is_some()
                        {
                            node_to_move = Some(node.id);
                        }
                    }

                    // Check pin interactions
                    for (i, _pin) in node.inputs.iter().enumerate() {
                        let pin_pos = node.pos + Vec2::new(0.0, 32.0 + (i as f32 * 24.0));
                        if (pointer_pos - pin_pos).length() < 10.0 {
                            if response.drag_stopped() && connecting_start.is_some() {
                                if let Some((start_id, start_pin, true)) = connecting_start {
                                    connection_event = Some((start_id, start_pin, node.id, i));
                                }
                            }
                        }
                    }

                    for (i, _pin) in node.outputs.iter().enumerate() {
                        let pin_pos = node.pos + Vec2::new(node_width, 32.0 + (i as f32 * 24.0));
                        if (pointer_pos - pin_pos).length() < 10.0 {
                            if response.drag_started() {
                                new_connecting_start = Some((node.id, i, true));
                            }
                        }
                    }
                }

                draw_node(ui, node, is_selected, node_width, node_height, &painter);
            }

            // Apply updates
            if let Some(id) = new_selected_node {
                graph.selected_node = Some(id);
            }

            if let Some(id) = node_to_move {
                if let Some(node) = graph.nodes.iter_mut().find(|n| n.id == id) {
                    node.pos += delta;
                }
            }

            if let Some(conn) = new_connecting_start {
                graph.connecting_start = Some(conn);
            }

            if response.drag_stopped() {
                graph.connecting_start = None;
            }

            if let Some((s_id, s_pin, e_id, e_pin)) = connection_event {
                // Check if connection already exists
                if !graph.connections.contains(&(s_id, s_pin, e_id, e_pin)) {
                    graph.connections.push((s_id, s_pin, e_id, e_pin));
                }
            }
        }
        super::ScriptType::Python => {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut script.python_code)
                        .code_editor()
                        .desired_width(f32::INFINITY)
                        .desired_rows(30)
                        .lock_focus(true)
                        .layouter(&mut |ui, string, _wrap_width| {
                            let layout_job = syntax_highlighting(ui.style(), string);
                            ui.fonts(|f| f.layout_job(layout_job))
                        }),
                );
            });
        }
    }
    
    // Python Documentation Modal
    if script.show_docs_modal {
        egui::Window::new("📖 Documentación de Python Scripting")
            .collapsible(false)
            .resizable(true)
            .default_size([800.0, 600.0])
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    ui.label("🔍 Buscar:");
                    ui.text_edit_singleline(&mut script.docs_search);
                    if ui.button("❌ Cerrar").clicked() {
                        script.show_docs_modal = false;
                    }
                });
                ui.separator();
                
                let search = script.docs_search.to_lowercase();
                
                egui::ScrollArea::vertical().show(ui, |ui| {
                    // Documentation content - organized by category
                    let docs = [
                        // === EVENTS ===
                        ("@start", "📅 Eventos - Ciclo de Vida", 
                         "Se ejecuta UNA VEZ cuando el juego inicia.",
                         "@start\ndef mi_inicio():\n    print(\"Juego iniciado!\")"),
                        
                        ("@update", "📅 Eventos - Ciclo de Vida",
                         "Se ejecuta CADA FRAME del juego. Usa delta_time para movimiento suave.",
                         "@update\ndef mi_update():\n    pos = get_position()\n    pos.x += 5 * delta_time\n    set_position(pos)"),
                        
                        ("@fixed_update", "📅 Eventos - Ciclo de Vida",
                         "Se ejecuta a tasa fija (60 FPS). Ideal para física.",
                         "@fixed_update\ndef fisica():\n    add_force(Vector3.up() * 10)"),
                        
                        ("@keypressed(\"tecla\")", "📅 Eventos - Input",
                         "Se ejecuta cuando se PRESIONA una tecla.\nTeclas: w,a,s,d,e,q,r,f,space,enter,up,down,left,right,escape,tab,shift,ctrl,0-9",
                         "@keypressed(\"space\")\ndef saltar():\n    add_impulse(Vector3(0, 10, 0))"),
                        
                        ("@keyreleased(\"tecla\")", "📅 Eventos - Input",
                         "Se ejecuta cuando se SUELTA una tecla.",
                         "@keyreleased(\"w\")\ndef parar():\n    set_velocity(Vector3.zero())"),
                        
                        ("@mouseclick(\"boton\")", "📅 Eventos - Input",
                         "Se ejecuta con clic del mouse. Botones: left, right, middle",
                         "@mouseclick(\"left\")\ndef disparar():\n    spawn(\"Bullet\", get_position())"),
                        
                        ("@timer(segundos)", "📅 Eventos - Tiempo",
                         "Se ejecuta cada N segundos.",
                         "@timer(3.0)\ndef spawn_enemigo():\n    spawn(\"Enemy\", Vector3(0, 0, 10))"),
                        
                        ("@collision_enter", "📅 Eventos - Física",
                         "Se ejecuta cuando INICIA colisión. Función recibe: other_entity",
                         "@collision_enter\ndef al_chocar(other):\n    print(f\"Colisión con: {other}\")\n    play_sound(\"hit\")"),
                        
                        ("@collision_exit", "📅 Eventos - Física",
                         "Se ejecuta cuando TERMINA colisión.",
                         "@collision_exit\ndef fin_colision(other):\n    print(\"Ya no colisiona\")"),
                        
                        ("@trigger_enter", "📅 Eventos - Física",
                         "Se ejecuta al ENTRAR en zona trigger.",
                         "@trigger_enter\ndef entrar_zona(trigger):\n    load_scene(\"Nivel2\")"),
                        
                        // === VECTOR3 ===
                        ("Vector3(x, y, z)", "📐 Vector3 - Clase",
                         "Clase para posiciones, rotaciones y escalas 3D.",
                         "pos = Vector3(10, 5, 0)\ndir = Vector3.up()  # (0, 1, 0)\nprint(pos.magnitude())"),
                        
                        ("Vector3.zero/one/up/forward/right", "📐 Vector3 - Constantes",
                         "Vectores predefinidos útiles.",
                         "Vector3.zero()    # (0, 0, 0)\nVector3.one()     # (1, 1, 1)\nVector3.up()      # (0, 1, 0)\nVector3.forward() # (0, 0, 1)\nVector3.right()   # (1, 0, 0)"),
                        
                        ("v.magnitude() / v.normalized()", "📐 Vector3 - Métodos",
                         "magnitude: longitud del vector. normalized: vector unitario.",
                         "v = Vector3(3, 4, 0)\nprint(v.magnitude())   # 5.0\nprint(v.normalized())  # Vector3(0.6, 0.8, 0)"),
                        
                        ("v.dot() / v.cross() / v.lerp()", "📐 Vector3 - Métodos",
                         "Operaciones vectoriales avanzadas.",
                         "a = Vector3(1, 0, 0)\nb = Vector3(0, 1, 0)\nprint(a.dot(b))    # 0\nprint(a.cross(b))  # Vector3(0, 0, 1)\nprint(a.lerp(b, 0.5))  # Interpolación"),
                        
                        // === MATH ===
                        ("sqrt, sin, cos, tan", "🔢 Matemáticas",
                         "Funciones trigonométricas y raíz cuadrada.",
                         "x = sqrt(16)     # 4\ny = sin(3.14159) # ~0\nz = cos(0)       # 1"),
                        
                        ("random() / random_range(min, max)", "🔢 Matemáticas",
                         "Números aleatorios.",
                         "v = random()           # 0.0 a 1.0\nx = random_range(1, 10) # 1 a 10"),
                        
                        ("clamp(val, min, max)", "🔢 Matemáticas",
                         "Limita un valor entre mínimo y máximo.",
                         "health = clamp(health, 0, 100)"),
                        
                        ("lerp(a, b, t)", "🔢 Matemáticas",
                         "Interpolación lineal entre a y b (t de 0 a 1).",
                         "smooth_pos = lerp(current, target, delta_time * 5)"),
                        
                        ("deg_to_rad / rad_to_deg", "🔢 Matemáticas",
                         "Conversión entre grados y radianes.",
                         "rad = deg_to_rad(90)  # 1.5707...\ndeg = rad_to_deg(3.14159)  # 180"),
                        
                        // === TRANSFORM ===
                        ("get_position() / set_position(v)", "🔄 Transform",
                         "Obtiene/establece posición de la entidad.",
                         "pos = get_position()\npos.x += 1\nset_position(pos)"),
                        
                        ("get_rotation() / set_rotation(v)", "🔄 Transform",
                         "Obtiene/establece rotación en grados (Euler).",
                         "rot = get_rotation()\nrot.y += 90\nset_rotation(rot)"),
                        
                        ("translate(dir, dist)", "🔄 Transform",
                         "Mueve la entidad en una dirección.",
                         "translate(Vector3.forward(), 5 * delta_time)"),
                        
                        ("rotate(axis, angle)", "🔄 Transform",
                         "Rota la entidad alrededor de un eje.",
                         "rotate(Vector3.up(), 45 * delta_time)"),
                        
                        ("look_at(target)", "🔄 Transform",
                         "Mira hacia un punto objetivo.",
                         "enemy_pos = Vector3(10, 0, 10)\nlook_at(enemy_pos)"),
                        
                        // === PHYSICS ===
                        ("add_force(v) / add_impulse(v)", "⚡ Física",
                         "Aplica fuerza (gradual) o impulso (instantáneo).",
                         "add_force(Vector3(0, 100, 0))  # Fuerza continua\nadd_impulse(Vector3(0, 50, 0)) # Salto"),
                        
                        ("set_velocity(v) / get_velocity()", "⚡ Física",
                         "Establece/obtiene velocidad lineal.",
                         "set_velocity(Vector3(10, 0, 0))  # Mover a la derecha"),
                        
                        ("raycast(origin, dir, dist)", "⚡ Física",
                         "Lanza un rayo para detección.",
                         "hit = raycast(get_position(), Vector3.forward(), 100)"),
                        
                        // === ENTITY ===
                        ("get_self()", "🎮 Entidad",
                         "Obtiene referencia a esta entidad.",
                         "me = get_self()"),
                        
                        ("find_by_name(name)", "🎮 Entidad",
                         "Busca entidad por nombre.",
                         "player = find_by_name(\"Player\")"),
                        
                        ("spawn(prefab, pos)", "🎮 Entidad",
                         "Instancia un prefab en posición.",
                         "bullet = spawn(\"Bullet\", get_position())"),
                        
                        ("destroy(entity)", "🎮 Entidad",
                         "Destruye una entidad. Sin parámetro = destruye esta entidad.",
                         "destroy()  # Destruye esta entidad\ndestroy(enemy)  # Destruye enemy"),
                        
                        // === AUDIO ===
                        ("play_sound(name, vol)", "🔊 Audio",
                         "Reproduce un efecto de sonido.",
                         "play_sound(\"explosion\", 0.8)"),
                        
                        ("play_music(name) / stop_music()", "🔊 Audio",
                         "Controla música de fondo.",
                         "play_music(\"battle_theme\")\nstop_music()"),
                        
                        // === ANIMATION ===
                        ("anim_play(name) / anim_stop()", "🎬 Animación",
                         "Reproduce/detiene animaciones.",
                         "anim_play(\"Run\")\nanim_stop()"),
                        
                        ("anim_set_bool/float/trigger", "🎬 Animación",
                         "Controla parámetros del Animator.",
                         "anim_set_bool(\"isRunning\", True)\nanim_set_float(\"speed\", 2.5)\nanim_set_trigger(\"jump\")"),
                        
                        // === TIME ===
                        ("delta_time / get_delta_time()", "⏱️ Tiempo",
                         "Tiempo desde el último frame (para movimiento suave).",
                         "speed = 5.0\nmove = speed * delta_time"),
                        
                        // === GAME ===
                        ("load_scene(name)", "🎯 Juego",
                         "Carga una escena.",
                         "load_scene(\"MainMenu\")"),
                        
                        ("pause_game() / resume_game()", "🎯 Juego",
                         "Pausa/reanuda el juego.",
                         "pause_game()  # En menú\nresume_game() # Al cerrar menú"),
                        
                        // === UI ===
                        ("ui_set_health(val, max)", "🖼️ UI",
                         "Actualiza barra de salud.",
                         "ui_set_health(75, 100)"),
                        
                        ("ui_set_score(score)", "🖼️ UI",
                         "Actualiza puntuación.",
                         "ui_set_score(1000)"),
                        
                        // === CONSOLE ===
                        ("print() / log() / warn() / error()", "📝 Consola",
                         "Imprime mensajes en la consola del editor.",
                         "print(\"Hola\")\nlog(\"Info normal\")\nwarn(\"Advertencia\")\nerror(\"Error!\")"),
                    ];
                    
                    let mut current_category = "";
                    
                    for (name, category, description, example) in docs {
                        // Filter by search
                        if !search.is_empty() {
                            let matches = name.to_lowercase().contains(&search) 
                                || category.to_lowercase().contains(&search)
                                || description.to_lowercase().contains(&search);
                            if !matches {
                                continue;
                            }
                        }
                        
                        // Category header
                        if current_category != category {
                            current_category = category;
                            ui.add_space(10.0);
                            ui.heading(egui::RichText::new(category).color(egui::Color32::from_rgb(100, 180, 255)));
                            ui.separator();
                        }
                        
                        ui.add_space(5.0);
                        egui::CollapsingHeader::new(egui::RichText::new(name).strong().color(egui::Color32::from_rgb(255, 200, 100)))
                            .default_open(false)
                            .show(ui, |ui| {
                                ui.label(description);
                                ui.add_space(5.0);
                                ui.label(egui::RichText::new("Ejemplo:").italics());
                                ui.add(
                                    egui::TextEdit::multiline(&mut example.to_string())
                                        .code_editor()
                                        .desired_width(f32::INFINITY)
                                        .interactive(false)
                                );
                            });
                    }
                    
                    ui.add_space(20.0);
                    ui.separator();
                    ui.heading("💡 Consejos");
                    ui.label("• Puedes usar múltiples decoradores en el mismo script");
                    ui.label("• Los decoradores se ejecutan en el orden en que aparecen");
                    ui.label("• Usa delta_time para movimiento independiente del framerate");
                    ui.label("• Los errores aparecen en rojo en la consola");
                });
            });
    }
}

fn draw_grid(painter: &egui::Painter, rect: Rect, spacing: f32, color: Color32) {
    for x in (rect.min.x as i32..rect.max.x as i32).step_by(spacing as usize) {
        painter.line_segment(
            [
                Pos2::new(x as f32, rect.min.y),
                Pos2::new(x as f32, rect.max.y),
            ],
            Stroke::new(1.0, color),
        );
    }
    for y in (rect.min.y as i32..rect.max.y as i32).step_by(spacing as usize) {
        painter.line_segment(
            [
                Pos2::new(rect.min.x, y as f32),
                Pos2::new(rect.max.x, y as f32),
            ],
            Stroke::new(1.0, color),
        );
    }
}

fn draw_bezier_connection(painter: &egui::Painter, start: Pos2, end: Pos2, color: Color32) {
    let control_scale = (end.x - start.x).abs().max(50.0) / 2.0;
    let p1 = start + Vec2::new(control_scale, 0.0);
    let p2 = end - Vec2::new(control_scale, 0.0);

    let bezier = egui::epaint::CubicBezierShape::from_points_stroke(
        [start, p1, p2, end],
        false,
        Color32::TRANSPARENT,
        Stroke::new(3.0, color),
    );
    painter.add(bezier);
}

fn draw_node(
    ui: &mut egui::Ui,
    node: &mut Node,
    selected: bool,
    width: f32,
    height: f32,
    painter: &egui::Painter,
) {
    let rect = Rect::from_min_size(node.pos, Vec2::new(width, height));
    let header_color = get_node_color(&node.node_type);

    // Shadow
    painter.rect_filled(
        rect.translate(Vec2::new(4.0, 4.0)),
        8.0,
        Color32::from_rgba_unmultiplied(0, 0, 0, 80),
    );

    // Body
    painter.rect_filled(rect, 8.0, Color32::from_rgb(55, 55, 60));

    // Header
    painter.rect_filled(
        Rect::from_min_size(node.pos, Vec2::new(width, 24.0)),
        8.0,
        header_color,
    );

    // Border
    let border_color = if selected {
        Color32::from_rgb(255, 200, 50)
    } else {
        Color32::from_rgb(80, 80, 85)
    };
    let border_width = if selected { 2.0 } else { 1.0 };
    painter.rect_stroke(rect, 8.0, Stroke::new(border_width, border_color));

    // Title
    painter.text(
        node.pos + Vec2::new(8.0, 12.0),
        egui::Align2::LEFT_CENTER,
        &node.name,
        egui::FontId::proportional(12.0),
        Color32::WHITE,
    );

    // Draw pins
    for (i, pin) in node.inputs.iter().enumerate() {
        let pin_pos = node.pos + Vec2::new(0.0, 32.0 + (i as f32 * 24.0));
        let color = get_pin_color(&pin.data_type);
        painter.circle_filled(pin_pos, 6.0, color);
        painter.circle_stroke(pin_pos, 6.0, Stroke::new(1.0, Color32::WHITE));
        painter.text(
            pin_pos + Vec2::new(12.0, 0.0),
            egui::Align2::LEFT_CENTER,
            &pin.name,
            egui::FontId::proportional(10.0),
            Color32::LIGHT_GRAY,
        );
    }

    for (i, pin) in node.outputs.iter().enumerate() {
        let pin_pos = node.pos + Vec2::new(width, 32.0 + (i as f32 * 24.0));
        let color = get_pin_color(&pin.data_type);
        painter.circle_filled(pin_pos, 6.0, color);
        painter.circle_stroke(pin_pos, 6.0, Stroke::new(1.0, Color32::WHITE));
        painter.text(
            pin_pos - Vec2::new(12.0, 0.0),
            egui::Align2::RIGHT_CENTER,
            &pin.name,
            egui::FontId::proportional(10.0),
            Color32::LIGHT_GRAY,
        );
    }

    // Draw interactive widgets
    let content_rect = Rect::from_min_size(
        node.pos + Vec2::new(10.0, 24.0),
        Vec2::new(width - 20.0, height - 24.0),
    );

    ui.allocate_ui_at_rect(content_rect, |ui| {
        ui.set_clip_rect(content_rect);
        ui.vertical(|ui| {
            ui.add_space(4.0);
            match node.node_type {
                NodeType::VarNumber => {
                    if let Some(val_str) = node.values.get_mut("value") {
                        if let Ok(mut val) = val_str.parse::<f32>() {
                            if ui.add(egui::DragValue::new(&mut val)).changed() {
                                *val_str = val.to_string();
                            }
                        }
                    }
                }
                NodeType::VarString => {
                    if let Some(val_str) = node.values.get_mut("value") {
                        ui.text_edit_singleline(val_str);
                    }
                }
                NodeType::VarBool => {
                    if let Some(val_str) = node.values.get_mut("value") {
                        let mut val = val_str == "true";
                        if ui.checkbox(&mut val, "").changed() {
                            *val_str = val.to_string();
                        }
                    }
                }
                NodeType::FlowDelay => {
                    if let Some(val_str) = node.values.get_mut("seconds") {
                        if let Ok(mut val) = val_str.parse::<f32>() {
                            ui.label("Seconds:");
                            if ui.add(egui::DragValue::new(&mut val).speed(0.1)).changed() {
                                *val_str = val.to_string();
                            }
                        }
                    }
                }
                NodeType::EventTimer => {
                    if let Some(val_str) = node.values.get_mut("interval") {
                        if let Ok(mut val) = val_str.parse::<f32>() {
                            ui.label("Interval:");
                            if ui.add(egui::DragValue::new(&mut val).speed(0.1)).changed() {
                                *val_str = val.to_string();
                            }
                        }
                    }
                }
                NodeType::AnimSetFloat => {
                    ui.label("Param:");
                    if let Some(name) = node.values.get_mut("param") {
                        ui.text_edit_singleline(name);
                    }
                    ui.label("Value:");
                    if let Some(val_str) = node.values.get_mut("value") {
                        if let Ok(mut val) = val_str.parse::<f32>() {
                            if ui.add(egui::DragValue::new(&mut val).speed(0.1)).changed() {
                                *val_str = val.to_string();
                            }
                        }
                    }
                }
                NodeType::AnimSetBool => {
                    ui.label("Param:");
                    if let Some(name) = node.values.get_mut("param") {
                        ui.text_edit_singleline(name);
                    }
                    ui.label("Value:");
                    if let Some(val_str) = node.values.get_mut("value") {
                        let mut val = val_str == "true";
                        if ui.checkbox(&mut val, "").changed() {
                            *val_str = val.to_string();
                        }
                    }
                }
                NodeType::AnimSetTrigger | NodeType::AnimGetFloat | NodeType::AnimGetBool => {
                    ui.label("Param:");
                    if let Some(name) = node.values.get_mut("param") {
                        ui.text_edit_singleline(name);
                    }
                }
                NodeType::AnimPlay => {
                    ui.label("Clip:");
                    if let Some(name) = node.values.get_mut("anim_name") {
                        ui.text_edit_singleline(name);
                    }
                }
                _ => {}
            }
        });
    });
}

fn draw_context_menu(ui: &egui::Ui, graph: &mut NodeGraph, pos: Pos2) {
    let mut close = false;

    egui::Area::new("node_menu".into())
        .fixed_pos(pos)
        .order(egui::Order::Foreground)
        .show(ui.ctx(), |ui| {
            egui::Frame::menu(ui.style()).show(ui, |ui| {
                ui.set_max_width(200.0);

                ui.menu_button("🎯 Events", |ui| {
                    close |= menu_item(ui, graph, "On Start", pos, NodeType::EventStart);
                    close |= menu_item(ui, graph, "On Update", pos, NodeType::EventUpdate);
                    close |= menu_item(
                        ui,
                        graph,
                        "On Fixed Update",
                        pos,
                        NodeType::EventFixedUpdate,
                    );
                    ui.separator();
                    close |= menu_item(ui, graph, "On Key Pressed", pos, NodeType::EventKeyPressed);
                    close |= menu_item(
                        ui,
                        graph,
                        "On Key Released",
                        pos,
                        NodeType::EventKeyReleased,
                    );
                    close |= menu_item(ui, graph, "On Mouse Click", pos, NodeType::EventMouseClick);
                    ui.separator();
                    close |= menu_item(
                        ui,
                        graph,
                        "On Collision Enter",
                        pos,
                        NodeType::EventCollisionEnter,
                    );
                    close |= menu_item(
                        ui,
                        graph,
                        "On Trigger Enter",
                        pos,
                        NodeType::EventTriggerEnter,
                    );
                    close |= menu_item(ui, graph, "Timer", pos, NodeType::EventTimer);
                });

                ui.menu_button("🔀 Flow Control", |ui| {
                    close |= menu_item(ui, graph, "Branch (If)", pos, NodeType::FlowBranch);
                    close |= menu_item(ui, graph, "Sequence", pos, NodeType::FlowSequence);
                    close |= menu_item(ui, graph, "For Loop", pos, NodeType::FlowForLoop);
                    close |= menu_item(ui, graph, "While Loop", pos, NodeType::FlowWhileLoop);
                    ui.separator();
                    close |= menu_item(ui, graph, "Delay", pos, NodeType::FlowDelay);
                    close |= menu_item(ui, graph, "Do Once", pos, NodeType::FlowDoOnce);
                    close |= menu_item(ui, graph, "Flip Flop", pos, NodeType::FlowFlipFlop);
                    close |= menu_item(ui, graph, "Gate", pos, NodeType::FlowGate);
                });

                ui.menu_button("📊 Variables", |ui| {
                    close |= menu_item(ui, graph, "Get Variable", pos, NodeType::VarGet);
                    close |= menu_item(ui, graph, "Set Variable", pos, NodeType::VarSet);
                    ui.separator();
                    close |= menu_item(ui, graph, "Number", pos, NodeType::VarNumber);
                    close |= menu_item(ui, graph, "Bool", pos, NodeType::VarBool);
                    close |= menu_item(ui, graph, "String", pos, NodeType::VarString);
                    close |= menu_item(ui, graph, "Vector3", pos, NodeType::VarVector3);
                });

                ui.menu_button("🎮 Input", |ui| {
                    close |= menu_item(ui, graph, "Get Key", pos, NodeType::InputGetKey);
                    close |= menu_item(ui, graph, "Get Key Down", pos, NodeType::InputGetKeyDown);
                    close |= menu_item(ui, graph, "Get Key Up", pos, NodeType::InputGetKeyUp);
                    ui.separator();
                    close |= menu_item(ui, graph, "Get Axis", pos, NodeType::InputGetAxis);
                    close |= menu_item(
                        ui,
                        graph,
                        "Get Mouse Position",
                        pos,
                        NodeType::InputGetMousePosition,
                    );
                    close |= menu_item(
                        ui,
                        graph,
                        "Get Mouse Button",
                        pos,
                        NodeType::InputGetMouseButton,
                    );
                });

                ui.menu_button("🧮 Math", |ui| {
                    close |= menu_item(ui, graph, "Add", pos, NodeType::MathAdd);
                    close |= menu_item(ui, graph, "Subtract", pos, NodeType::MathSubtract);
                    close |= menu_item(ui, graph, "Multiply", pos, NodeType::MathMultiply);
                    close |= menu_item(ui, graph, "Divide", pos, NodeType::MathDivide);
                    ui.separator();
                    close |= menu_item(ui, graph, "Power", pos, NodeType::MathPower);
                    close |= menu_item(ui, graph, "Sqrt", pos, NodeType::MathSqrt);
                    close |= menu_item(ui, graph, "Abs", pos, NodeType::MathAbs);
                    ui.separator();
                    close |= menu_item(ui, graph, "Sin", pos, NodeType::MathSin);
                    close |= menu_item(ui, graph, "Cos", pos, NodeType::MathCos);
                    ui.separator();
                    close |= menu_item(ui, graph, "Random", pos, NodeType::MathRandom);
                    close |= menu_item(ui, graph, "Random Range", pos, NodeType::MathRandomRange);
                    close |= menu_item(ui, graph, "Clamp", pos, NodeType::MathClamp);
                    close |= menu_item(ui, graph, "Lerp", pos, NodeType::MathLerp);
                    close |= menu_item(ui, graph, "Min", pos, NodeType::MathMin);
                    close |= menu_item(ui, graph, "Max", pos, NodeType::MathMax);
                });

                ui.menu_button("⚡ Logic", |ui| {
                    close |= menu_item(ui, graph, "And", pos, NodeType::LogicAnd);
                    close |= menu_item(ui, graph, "Or", pos, NodeType::LogicOr);
                    close |= menu_item(ui, graph, "Not", pos, NodeType::LogicNot);
                    ui.separator();
                    close |= menu_item(ui, graph, "Equals", pos, NodeType::LogicEquals);
                    close |= menu_item(ui, graph, "Not Equals", pos, NodeType::LogicNotEquals);
                    close |= menu_item(ui, graph, "Greater", pos, NodeType::LogicGreater);
                    close |= menu_item(ui, graph, "Less", pos, NodeType::LogicLess);
                    close |=
                        menu_item(ui, graph, "Greater/Equal", pos, NodeType::LogicGreaterEqual);
                    close |= menu_item(ui, graph, "Less/Equal", pos, NodeType::LogicLessEqual);
                });

                ui.menu_button("📐 Vectors", |ui| {
                    close |= menu_item(ui, graph, "Make Vector", pos, NodeType::VectorMake);
                    close |= menu_item(ui, graph, "Break Vector", pos, NodeType::VectorBreak);
                    ui.separator();
                    close |= menu_item(ui, graph, "Add", pos, NodeType::VectorAdd);
                    close |= menu_item(ui, graph, "Subtract", pos, NodeType::VectorSubtract);
                    close |= menu_item(ui, graph, "Multiply", pos, NodeType::VectorMultiply);
                    close |= menu_item(ui, graph, "Normalize", pos, NodeType::VectorNormalize);
                    ui.separator();
                    close |= menu_item(ui, graph, "Distance", pos, NodeType::VectorDistance);
                    close |= menu_item(ui, graph, "Dot Product", pos, NodeType::VectorDot);
                    close |= menu_item(ui, graph, "Cross Product", pos, NodeType::VectorCross);
                    close |= menu_item(ui, graph, "Lerp", pos, NodeType::VectorLerp);
                });

                ui.menu_button("📍 Transform", |ui| {
                    close |= menu_item(
                        ui,
                        graph,
                        "Get Position",
                        pos,
                        NodeType::TransformGetPosition,
                    );
                    close |= menu_item(
                        ui,
                        graph,
                        "Set Position",
                        pos,
                        NodeType::TransformSetPosition,
                    );
                    close |= menu_item(ui, graph, "Translate", pos, NodeType::TransformTranslate);
                    ui.separator();
                    close |= menu_item(
                        ui,
                        graph,
                        "Get Rotation",
                        pos,
                        NodeType::TransformGetRotation,
                    );
                    close |= menu_item(
                        ui,
                        graph,
                        "Set Rotation",
                        pos,
                        NodeType::TransformSetRotation,
                    );
                    close |= menu_item(ui, graph, "Rotate", pos, NodeType::TransformRotate);
                    ui.separator();
                    close |= menu_item(ui, graph, "Get Scale", pos, NodeType::TransformGetScale);
                    close |= menu_item(ui, graph, "Set Scale", pos, NodeType::TransformSetScale);
                    close |= menu_item(ui, graph, "Look At", pos, NodeType::TransformLookAt);
                });

                ui.menu_button("⚙️ Physics", |ui| {
                    close |= menu_item(ui, graph, "Add Force", pos, NodeType::PhysicsAddForce);
                    close |= menu_item(ui, graph, "Add Impulse", pos, NodeType::PhysicsAddImpulse);
                    close |=
                        menu_item(ui, graph, "Set Velocity", pos, NodeType::PhysicsSetVelocity);
                    close |=
                        menu_item(ui, graph, "Get Velocity", pos, NodeType::PhysicsGetVelocity);
                    ui.separator();
                    close |= menu_item(ui, graph, "Raycast", pos, NodeType::PhysicsRaycast);
                    close |= menu_item(
                        ui,
                        graph,
                        "Overlap Sphere",
                        pos,
                        NodeType::PhysicsOverlapSphere,
                    );
                });

                ui.menu_button("📦 Entity", |ui| {
                    close |= menu_item(ui, graph, "Get Self", pos, NodeType::EntityGetSelf);
                    close |= menu_item(ui, graph, "Find By Name", pos, NodeType::EntityFindByName);
                    close |= menu_item(ui, graph, "Find By Tag", pos, NodeType::EntityFindByTag);
                    ui.separator();
                    close |= menu_item(ui, graph, "Spawn", pos, NodeType::EntitySpawn);
                    close |= menu_item(ui, graph, "Destroy", pos, NodeType::EntityDestroy);
                    close |= menu_item(ui, graph, "Set Active", pos, NodeType::EntitySetActive);
                });

                ui.menu_button("🔊 Audio", |ui| {
                    close |= menu_item(ui, graph, "Play Sound", pos, NodeType::AudioPlaySound);
                    close |= menu_item(ui, graph, "Play Music", pos, NodeType::AudioPlayMusic);
                    close |= menu_item(ui, graph, "Stop Music", pos, NodeType::AudioStopMusic);
                    close |= menu_item(ui, graph, "Set Volume", pos, NodeType::AudioSetVolume);
                });

                ui.menu_button("🎬 Animation", |ui| {
                    close |= menu_item(ui, graph, "Play", pos, NodeType::AnimPlay);
                    close |= menu_item(ui, graph, "Stop", pos, NodeType::AnimStop);
                    close |= menu_item(ui, graph, "Set Speed", pos, NodeType::AnimSetSpeed);
                    close |= menu_item(ui, graph, "Is Playing", pos, NodeType::AnimIsPlaying);
                    ui.separator();
                    close |= menu_item(ui, graph, "Set Float", pos, NodeType::AnimSetFloat);
                    close |= menu_item(ui, graph, "Set Bool", pos, NodeType::AnimSetBool);
                    close |= menu_item(ui, graph, "Set Trigger", pos, NodeType::AnimSetTrigger);
                    close |= menu_item(ui, graph, "Get Float", pos, NodeType::AnimGetFloat);
                    close |= menu_item(ui, graph, "Get Bool", pos, NodeType::AnimGetBool);
                });

                ui.menu_button("⏱️ Time", |ui| {
                    close |= menu_item(ui, graph, "Get Delta Time", pos, NodeType::TimeGetDelta);
                    close |= menu_item(ui, graph, "Get Elapsed", pos, NodeType::TimeGetElapsed);
                    close |= menu_item(ui, graph, "Get Time Scale", pos, NodeType::TimeGetScale);
                    close |= menu_item(ui, graph, "Set Time Scale", pos, NodeType::TimeSetScale);
                });

                ui.menu_button("🐛 Debug", |ui| {
                    close |= menu_item(ui, graph, "Print", pos, NodeType::DebugPrint);
                    close |= menu_item(ui, graph, "Log", pos, NodeType::DebugLog);
                    close |= menu_item(ui, graph, "Draw Line", pos, NodeType::DebugDrawLine);
                    close |= menu_item(ui, graph, "Draw Sphere", pos, NodeType::DebugDrawSphere);
                });

                ui.menu_button("🎮 Game", |ui| {
                    close |= menu_item(ui, graph, "Load Scene", pos, NodeType::GameLoadScene);
                    close |= menu_item(ui, graph, "Pause", pos, NodeType::GamePause);
                    close |= menu_item(ui, graph, "Resume", pos, NodeType::GameResume);
                    close |= menu_item(ui, graph, "Quit", pos, NodeType::GameQuit);
                });

                ui.menu_button("🖥️ UI", |ui| {
                    close |= menu_item(ui, graph, "Show Text", pos, NodeType::UIShowText);
                    close |= menu_item(ui, graph, "Hide Text", pos, NodeType::UIHideText);
                    close |= menu_item(ui, graph, "Set Health", pos, NodeType::UISetHealth);
                    close |= menu_item(ui, graph, "Set Score", pos, NodeType::UISetScore);
                });

                ui.separator();
                if ui.button("❌ Cancel").clicked() {
                    close = true;
                }
            });
        });

    if close {
        graph.context_menu_pos = None;
    }
}

fn menu_item(
    ui: &mut egui::Ui,
    graph: &mut NodeGraph,
    name: &str,
    pos: Pos2,
    node_type: NodeType,
) -> bool {
    if ui.button(name).clicked() {
        graph.add_node(name, pos, node_type);
        true
    } else {
        false
    }
}

fn syntax_highlighting(style: &egui::Style, text: &str) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    let mut current_idx = 0;
    let mut chars = text.char_indices().peekable();

    while let Some((idx, c)) = chars.peek().cloned() {
        if idx < current_idx {
            chars.next();
            continue;
        }

        let start = idx;
        let color;

        if c == '#' {
            // Comment
            chars.next();
            while let Some((_, next_c)) = chars.peek() {
                if *next_c == '\n' {
                    break;
                }
                chars.next();
            }
            color = Color32::from_rgb(128, 128, 128);
        } else if c == '"' || c == '\'' {
            // String
            let quote = c;
            chars.next();
            while let Some((_, next_c)) = chars.next() {
                if next_c == quote {
                    break;
                }
                if next_c == '\\' {
                    chars.next();
                }
            }
            color = Color32::from_rgb(106, 135, 89);
        } else if c.is_numeric() {
            // Number
            chars.next();
            while let Some((_, next_c)) = chars.peek() {
                if !next_c.is_numeric() && *next_c != '.' {
                    break;
                }
                chars.next();
            }
            color = Color32::from_rgb(104, 151, 187);
        } else if c.is_alphabetic() || c == '_' {
            // Identifier
            chars.next();
            while let Some((_, next_c)) = chars.peek() {
                if !next_c.is_alphanumeric() && *next_c != '_' {
                    break;
                }
                chars.next();
            }
            let end = if let Some((idx, _)) = chars.peek() {
                *idx
            } else {
                text.len()
            };
            let word = &text[start..end];
            color = match word {
                "def" | "class" | "return" | "if" | "else" | "elif" | "for" | "while"
                | "import" | "from" | "print" | "True" | "False" | "None" | "and" | "or"
                | "not" | "in" | "is" | "lambda" | "try" | "except" | "finally" | "pass"
                | "break" | "continue" | "async" | "await" => Color32::from_rgb(204, 120, 50),
                "self" => Color32::from_rgb(148, 85, 141),
                _ => Color32::from_rgb(169, 183, 198),
            };
        } else {
            // Symbol / Whitespace
            chars.next();
            color = Color32::from_rgb(169, 183, 198);
        }

        let end = if let Some((idx, _)) = chars.peek() {
            *idx
        } else {
            text.len()
        };
        if end > start {
            job.append(
                &text[start..end],
                0.0,
                egui::TextFormat {
                    font_id: egui::FontId::monospace(14.0),
                    color,
                    ..Default::default()
                },
            );
        }
        current_idx = end;
    }

    job
}
