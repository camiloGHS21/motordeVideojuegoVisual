use bevy::input::keyboard::{KeyCode, KeyboardInput};
use bevy::input::ButtonState;
use bevy::prelude::*;
use bevy::ui::{BorderRadius, Overflow, ZIndex};
// Note: TargetCamera is in bevy::render::camera::TargetCamera if needed
use serde::{Deserialize, Serialize};

#[derive(Component, Default, Reflect)]
#[reflect(Component)]
pub struct UILoader {
    pub scene_path: String,
}

#[derive(Component)]
pub struct UIButton {
    pub normal_color: Color,
    pub hover_color: Color,
    pub pressed_color: Color,
    pub on_click: String,
    pub on_hover: String,
}

#[derive(Component)]
pub struct UICheckbox {
    pub checked: bool,
    pub check_entity: Entity,
}

#[derive(Component)]
pub struct UIToggle {
    pub is_on: bool,
    pub knob_entity: Entity,
}

#[derive(Component)]
pub struct UISlider {
    pub value: f32,
    pub min: f32,
    pub max: f32,
    pub fill_entity: Entity,
}

#[derive(Component)]
pub struct UITextField {
    pub text: String,
    pub placeholder: String,
    pub text_entity: Entity,
}

#[derive(Component)]
pub struct UIDropdown {
    pub options: Vec<String>,
    pub selected_index: usize,
    pub is_open: bool,
    pub popup_entity: Option<Entity>,
    pub text_entity: Entity,
}

#[derive(Component)]
pub struct DropdownOption {
    pub dropdown_entity: Entity,
    pub index: usize,
}

#[derive(Component)]
pub struct UIProgressBar {
    pub value: f32,
    pub max: f32,
    pub fill_entity: Entity,
}

#[derive(Component)]
pub struct UIWindow;

#[derive(Component)]
pub struct UIWindowHeader {
    pub window_entity: Entity,
}

#[derive(Resource, Default)]
pub struct UiState {
    pub focused_entity: Option<Entity>,
    pub dragging_slider: Option<Entity>,
    pub dragging_window: Option<Entity>,
    pub drag_offset: Vec2,
}

#[derive(Event, Clone, Debug)]
pub struct UIInteractionEvent {
    pub element_name: String,
    pub interaction_type: InteractionType,
    pub function_name: String,
}

#[derive(Debug, Clone, Copy)]
pub enum InteractionType {
    Click,
    Hover,
}

pub struct UILoaderPlugin;

impl Plugin for UILoaderPlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<UILoader>()
            .init_resource::<UiState>()
            .add_event::<UIInteractionEvent>()
            .add_systems(
                Update,
                (
                    load_ui_scenes,
                    button_interaction_system,
                    checkbox_interaction_system,
                    toggle_interaction_system,
                    dropdown_interaction_system,
                    dropdown_option_interaction_system,
                    slider_interaction_system,
                    slider_logic,
                    text_field_system,
                    window_drag_system,
                    progress_bar_logic,
                ),
            );
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Default, Serialize, Deserialize)]
pub enum TextAlign {
    Left,
    #[default]
    Center,
    Right,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum UIBuilderElementType {
    Canvas,
    Panel,
    ScrollView,
    Window,
    Label,
    Button,
    TextField,
    Checkbox,
    Toggle,
    Slider,
    Dropdown,
    Image,
    Icon,
    ProgressBar,
    Spacer,
    Divider,
    ImageButton,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UIBuilderElement {
    pub id: u64,
    pub name: String,
    pub element_type: UIBuilderElementType,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub rotation: f32,
    pub anchor: [f32; 2],
    pub pivot: [f32; 2],
    pub bg_color: [f32; 4],
    pub text_color: [f32; 4],
    pub border_color: [f32; 4],
    pub border_width: f32,
    pub corner_radius: f32,
    pub opacity: f32,
    pub text: String,
    pub font_size: f32,
    pub text_align: TextAlign,
    pub on_click: String,
    pub on_hover: String,
    pub on_focus: String,
    pub visible: bool,
    pub z_order: i32,
    pub value: f32,
    pub min_value: f32,
    pub max_value: f32,
    pub image_path: String,
    pub placeholder: String,
    pub max_length: u32,
    pub checked: bool,
    pub hover_color: [f32; 4],
    #[serde(default)]
    pub dropdown_options: Vec<String>,
}

impl UIBuilderElement {
    pub fn new(id: u64, element_type: UIBuilderElementType, name: &str) -> Self {
        let (w, h, text) = match &element_type {
            UIBuilderElementType::Label => (100.0, 30.0, "Label"),
            UIBuilderElementType::Button => (120.0, 40.0, "Button"),
            UIBuilderElementType::Panel => (200.0, 150.0, ""),
            UIBuilderElementType::Canvas => (400.0, 300.0, ""),
            UIBuilderElementType::Window => (300.0, 250.0, "Window"),
            UIBuilderElementType::ProgressBar => (200.0, 30.0, ""),
            UIBuilderElementType::ImageButton => (50.0, 50.0, ""),
            _ => (100.0, 40.0, ""),
        };

        let value = if matches!(element_type, UIBuilderElementType::ProgressBar) {
            50.0
        } else {
            0.0
        };

        let is_dropdown = matches!(element_type, UIBuilderElementType::Dropdown);

        Self {
            id,
            name: name.to_string(),
            element_type: element_type.clone(),
            x: 0.0,
            y: 0.0,
            width: w,
            height: h,
            rotation: 0.0,
            anchor: [0.5, 0.5],
            pivot: [0.5, 0.5],
            bg_color: if matches!(element_type, UIBuilderElementType::ImageButton) {
                [1.0, 1.0, 1.0, 1.0]
            } else {
                [0.2, 0.2, 0.25, 1.0]
            },
            text_color: [1.0, 1.0, 1.0, 1.0],
            border_color: [0.4, 0.4, 0.45, 1.0],
            border_width: 1.0,
            corner_radius: if matches!(
                element_type,
                UIBuilderElementType::Button
                    | UIBuilderElementType::Panel
                    | UIBuilderElementType::Window
                    | UIBuilderElementType::TextField
                    | UIBuilderElementType::Dropdown
            ) {
                4.0
            } else {
                0.0
            },
            opacity: 1.0,
            text: text.to_string(),
            font_size: 14.0,
            text_align: TextAlign::Center,
            on_click: String::new(),
            on_hover: String::new(),
            on_focus: String::new(),
            visible: true,
            z_order: 0,
            value,
            min_value: 0.0,
            max_value: 100.0,
            image_path: String::new(),
            placeholder: String::from("Enter text..."),
            max_length: 100,
            checked: false,
            hover_color: [0.3, 0.3, 0.35, 1.0],
            dropdown_options: if is_dropdown {
                vec!["Option 1".to_string(), "Option 2".to_string()]
            } else {
                Vec::new()
            },
        }
    }
}
#[derive(Serialize, Deserialize)]
pub struct UISceneFile {
    pub name: String,
    pub elements: Vec<UIBuilderElement>,
}

#[derive(Component)]
struct UILoaderInstance {
    root: Entity,
}

fn load_ui_scenes(
    mut commands: Commands,
    query: Query<(Entity, &UILoader, Option<&UILoaderInstance>)>,
    camera_query: Query<Entity, With<bevy::prelude::Camera>>,
    game_control: Res<crate::editor::GameControl>,
    editor_state: Res<crate::editor::EditorState>,
    asset_server: Res<AssetServer>,
) {
    match game_control.state {
        crate::editor::GameState::Running => {
            let camera_entity = camera_query.get_single().ok();

            for (entity, loader, instance) in query.iter() {
                if instance.is_none() && !loader.scene_path.is_empty() {
                    load_scene(
                        &mut commands,
                        entity,
                        &loader.scene_path,
                        camera_entity,
                        &editor_state.project_root,
                        &asset_server,
                    );
                }
            }
        }
        crate::editor::GameState::Stopped => {
            for (entity, _, instance) in query.iter() {
                if let Some(inst) = instance {
                    commands.entity(inst.root).despawn_recursive();
                    commands.entity(entity).remove::<UILoaderInstance>();
                }
            }
        }
        _ => {}
    }
}

fn load_scene(
    commands: &mut Commands,
    parent_entity: Entity,
    scene_path: &str,
    camera_entity: Option<Entity>,
    project_root: &std::path::Path,
    asset_server: &Res<AssetServer>,
) {
    let mut path = project_root.to_path_buf();
    if scene_path.starts_with("assets") {
        path.push(scene_path);
    } else {
        path.push("assets");
        path.push(scene_path);
    }

    info!("Loading UI scene from: {:?}", path);

    #[cfg(not(target_arch = "wasm32"))]
    if let Ok(content) = std::fs::read_to_string(&path) {
        if let Ok(scene) = serde_json::from_str::<UISceneFile>(&content) {
            let mut root_cmds = commands.spawn(NodeBundle {
                style: Style {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    position_type: PositionType::Absolute,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                ..default()
            });

            // TODO: TargetCamera support when available
            // if let Some(cam) = camera_entity {
            //     root_cmds.insert(bevy::ui::TargetCamera(cam));
            // }
            let _ = camera_entity; // suppress warning

            let root = root_cmds.id();

            let canvas = commands
                .spawn(NodeBundle {
                    style: Style {
                        width: Val::Px(800.0),
                        height: Val::Px(600.0),
                        position_type: PositionType::Relative,
                        ..default()
                    },
                    ..default()
                })
                .set_parent(root)
                .id();

            for element in scene.elements {
                spawn_ui_element(commands, canvas, &element, asset_server);
            }

            commands
                .entity(parent_entity)
                .insert(UILoaderInstance { root });
        } else {
            error!("Failed to parse UI scene JSON: {:?}", path);
        }
    } else {
        error!("Failed to read UI scene file: {:?}", path);
    }
}

fn spawn_ui_element(
    commands: &mut Commands,
    parent: Entity,
    element: &UIBuilderElement,
    asset_server: &Res<AssetServer>,
) {
    let center_x = 400.0;
    let center_y = 300.0;
    let left = center_x + element.x - element.width / 2.0;
    let top = center_y + element.y - element.height / 2.0;

    let opacity = element.opacity;

    let text_color = Color::srgba(
        element.text_color[0],
        element.text_color[1],
        element.text_color[2],
        element.text_color[3] * opacity,
    );
    let bg_color = Color::srgba(
        element.bg_color[0],
        element.bg_color[1],
        element.bg_color[2],
        element.bg_color[3] * opacity,
    );

    let visibility = if element.visible {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    let z_index = ZIndex::Local(element.z_order);

    let common_style = Style {
        position_type: PositionType::Absolute,
        left: Val::Px(left),
        top: Val::Px(top),
        width: Val::Px(element.width),
        height: Val::Px(element.height),
        ..default()
    };

    match element.element_type {
        UIBuilderElementType::Button => {
            let normal_color = Color::srgba(
                element.bg_color[0],
                element.bg_color[1],
                element.bg_color[2],
                element.bg_color[3],
            );
            let hover_color = Color::srgba(
                element.hover_color[0],
                element.hover_color[1],
                element.hover_color[2],
                element.hover_color[3],
            );
            let pressed_color = Color::srgba(
                element.hover_color[0] * 0.8,
                element.hover_color[1] * 0.8,
                element.hover_color[2] * 0.8,
                element.hover_color[3],
            );

            commands
                .spawn(ButtonBundle {
                    style: Style {
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(Val::Px(element.border_width)),
                        ..common_style.clone()
                    },
                    background_color: BackgroundColor(normal_color),
                    border_color: BorderColor(Color::srgba(
                        element.border_color[0],
                        element.border_color[1],
                        element.border_color[2],
                        element.border_color[3],
                    )),
                    border_radius: BorderRadius::all(Val::Px(element.corner_radius)),
                    visibility,
                    z_index,
                    ..default()
                })
                .insert(UIButton {
                    normal_color,
                    hover_color,
                    pressed_color,
                    on_click: element.on_click.clone(),
                    on_hover: element.on_hover.clone(),
                })
                .with_children(|p| {
                    p.spawn(TextBundle {
                        text: Text::from_section(
                            &element.text,
                            TextStyle {
                                font_size: element.font_size,
                                color: text_color,
                                ..default()
                            },
                        )
                        .with_justify(match element.text_align {
                            TextAlign::Left => JustifyText::Left,
                            TextAlign::Center => JustifyText::Center,
                            TextAlign::Right => JustifyText::Right,
                        }),
                        ..default()
                    });
                })
                .set_parent(parent);
        }
        UIBuilderElementType::ScrollView => {
            let scroll_id = commands
                .spawn(NodeBundle {
                    style: Style {
                        overflow: Overflow::clip(),
                        border: UiRect::all(Val::Px(element.border_width)),
                        ..common_style
                    },
                    background_color: BackgroundColor(bg_color),
                    border_color: BorderColor(Color::srgba(
                        element.border_color[0],
                        element.border_color[1],
                        element.border_color[2],
                        element.border_color[3],
                    )),
                    border_radius: BorderRadius::all(Val::Px(element.corner_radius)),
                    visibility,
                    z_index,
                    ..default()
                })
                .set_parent(parent)
                .id();

            // Fake Scrollbar
            commands
                .spawn(NodeBundle {
                    style: Style {
                        position_type: PositionType::Absolute,
                        right: Val::Px(2.0),
                        top: Val::Px(2.0),
                        bottom: Val::Px(2.0),
                        width: Val::Px(8.0),
                        ..default()
                    },
                    background_color: BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.2)),
                    border_radius: BorderRadius::all(Val::Px(element.corner_radius)),
                    z_index: ZIndex::Local(10),
                    ..default()
                })
                .set_parent(scroll_id)
                .with_children(|p| {
                    p.spawn(NodeBundle {
                        style: Style {
                            width: Val::Percent(100.0),
                            height: Val::Percent(30.0),
                            ..default()
                        },
                        background_color: BackgroundColor(Color::srgba(0.6, 0.6, 0.6, 0.5)),
                        border_radius: BorderRadius::all(Val::Px(element.corner_radius)),
                        ..default()
                    });
                });
        }
        UIBuilderElementType::Label => {
            commands
                .spawn(TextBundle {
                    text: Text::from_section(
                        &element.text,
                        TextStyle {
                            font_size: element.font_size,
                            color: text_color,
                            ..default()
                        },
                    )
                    .with_justify(match element.text_align {
                        TextAlign::Left => JustifyText::Left,
                        TextAlign::Center => JustifyText::Center,
                        TextAlign::Right => JustifyText::Right,
                    }),
                    style: common_style,
                    visibility,
                    z_index,
                    ..default()
                })
                .set_parent(parent);
        }
        UIBuilderElementType::Checkbox => {
            let parent_id = commands
                .spawn(ButtonBundle {
                    style: Style {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(8.0),
                        ..common_style.clone()
                    },
                    background_color: BackgroundColor(Color::NONE),
                    ..default()
                })
                .set_parent(parent)
                .id();

            let mut check_entity = Entity::PLACEHOLDER;
            commands.entity(parent_id).with_children(|p| {
                check_entity = p
                    .spawn(NodeBundle {
                        style: Style {
                            width: Val::Px(18.0),
                            height: Val::Px(18.0),
                            border: UiRect::all(Val::Px(element.border_width)),
                            ..default()
                        },
                        background_color: BackgroundColor(if element.checked {
                            Color::srgb(0.2, 0.8, 0.2)
                        } else {
                            Color::srgb(0.15, 0.15, 0.15)
                        }),
                        border_color: BorderColor(Color::srgb(0.5, 0.5, 0.5)),
                        border_radius: BorderRadius::all(Val::Px(4.0)),
                        ..default()
                    })
                    .id();
                p.spawn(TextBundle::from_section(
                    &element.text,
                    TextStyle {
                        font_size: element.font_size,
                        color: text_color,
                        ..default()
                    },
                ));
            });
            commands.entity(parent_id).insert(UICheckbox {
                checked: element.checked,
                check_entity,
            });
        }
        UIBuilderElementType::TextField => {
            let mut text_entity = Entity::PLACEHOLDER;
            commands
                .spawn(ButtonBundle {
                    style: Style {
                        padding: UiRect::all(Val::Px(5.0)),
                        border: UiRect::all(Val::Px(element.border_width)),
                        align_items: AlignItems::Center,
                        ..common_style.clone()
                    },
                    background_color: BackgroundColor(Color::srgb(0.1, 0.1, 0.1)),
                    border_color: BorderColor(Color::srgb(0.3, 0.3, 0.3)),
                    border_radius: BorderRadius::all(Val::Px(element.corner_radius)),
                    ..default()
                })
                .with_children(|p| {
                    text_entity = p
                        .spawn(TextBundle::from_section(
                            if element.text.is_empty() {
                                &element.placeholder
                            } else {
                                &element.text
                            },
                            TextStyle {
                                font_size: element.font_size,
                                color: if element.text.is_empty() {
                                    Color::srgb(0.5, 0.5, 0.5)
                                } else {
                                    text_color
                                },
                                ..default()
                            },
                        ))
                        .id();
                })
                .insert(UITextField {
                    text: element.text.clone(),
                    placeholder: element.placeholder.clone(),
                    text_entity,
                })
                .set_parent(parent);
        }
        UIBuilderElementType::Toggle => {
            let parent_id = commands
                .spawn(ButtonBundle {
                    style: Style {
                        align_items: AlignItems::Center,
                        justify_content: if element.checked {
                            JustifyContent::FlexEnd
                        } else {
                            JustifyContent::FlexStart
                        },
                        padding: UiRect::all(Val::Px(2.0)),
                        ..common_style.clone()
                    },
                    background_color: BackgroundColor(if element.checked {
                        Color::srgb(0.2, 0.8, 0.2)
                    } else {
                        Color::srgb(0.2, 0.2, 0.2)
                    }),
                    border_radius: BorderRadius::all(Val::Percent(50.0)),
                    ..default()
                })
                .set_parent(parent)
                .id();
            let knob_entity = commands
                .spawn(NodeBundle {
                    style: Style {
                        width: Val::Px(element.height - 4.0),
                        height: Val::Px(element.height - 4.0),
                        ..default()
                    },
                    background_color: BackgroundColor(Color::WHITE),
                    border_radius: BorderRadius::all(Val::Percent(50.0)),
                    ..default()
                })
                .set_parent(parent_id)
                .id();
            commands.entity(parent_id).insert(UIToggle {
                is_on: element.checked,
                knob_entity,
            });
        }
        UIBuilderElementType::ProgressBar => {
            let parent_id = commands
                .spawn(NodeBundle {
                    style: Style {
                        overflow: Overflow::clip(),
                        ..common_style.clone()
                    },
                    background_color: BackgroundColor(Color::srgb(0.15, 0.15, 0.15)),
                    border_radius: BorderRadius::all(Val::Px(element.corner_radius)),
                    ..default()
                })
                .set_parent(parent)
                .id();

            // Ensure visible value for existing elements with 0 value
            let display_value = if element.value <= 0.0 {
                50.0
            } else {
                element.value
            };
            let max = if element.max_value <= 0.0 {
                100.0
            } else {
                element.max_value
            };
            let fill_width = (display_value / max).clamp(0.0, 1.0) * 100.0;

            let fill_entity = commands
                .spawn(NodeBundle {
                    style: Style {
                        width: Val::Percent(fill_width),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    background_color: BackgroundColor(Color::srgb(0.2, 0.8, 0.4)),
                    z_index: ZIndex::Local(1),
                    ..default()
                })
                .set_parent(parent_id)
                .id();
            commands.entity(parent_id).insert(UIProgressBar {
                value: display_value,
                max: max,
                fill_entity,
            });
        }
        UIBuilderElementType::Slider => {
            let mut fill_entity = Entity::PLACEHOLDER;
            commands
                .spawn(ButtonBundle {
                    // Make it clickable/draggable
                    style: Style {
                        align_items: AlignItems::Center,
                        ..common_style.clone()
                    },
                    background_color: BackgroundColor(Color::srgb(0.2, 0.2, 0.2)),
                    ..default()
                })
                .with_children(|p| {
                    let fill_pct = (element.value - element.min_value)
                        / (element.max_value - element.min_value)
                        * 100.0;
                    fill_entity = p
                        .spawn(NodeBundle {
                            style: Style {
                                width: Val::Percent(fill_pct),
                                height: Val::Percent(100.0),
                                ..default()
                            },
                            background_color: BackgroundColor(Color::srgb(0.2, 0.6, 1.0)),
                            ..default()
                        })
                        .id();
                })
                .insert(UISlider {
                    value: element.value,
                    min: element.min_value,
                    max: element.max_value,
                    fill_entity,
                })
                .set_parent(parent);
        }
        UIBuilderElementType::Dropdown => {
            let mut text_entity = Entity::PLACEHOLDER;
            commands
                .spawn(ButtonBundle {
                    style: Style {
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        padding: UiRect::horizontal(Val::Px(10.0)),
                        border: UiRect::all(Val::Px(element.border_width)),
                        ..common_style.clone()
                    },
                    background_color: BackgroundColor(Color::srgb(0.2, 0.2, 0.2)),
                    border_color: BorderColor(Color::srgba(
                        element.border_color[0],
                        element.border_color[1],
                        element.border_color[2],
                        element.border_color[3],
                    )),
                    border_radius: BorderRadius::all(Val::Px(element.corner_radius)),
                    ..default()
                })
                .with_children(|p| {
                    text_entity = p
                        .spawn(TextBundle::from_section(
                            &element.text,
                            TextStyle {
                                font_size: element.font_size,
                                color: text_color,
                                ..default()
                            },
                        ))
                        .id();
                    p.spawn(TextBundle::from_section(
                        "v",
                        TextStyle {
                            font_size: 12.0,
                            color: Color::WHITE,
                            ..default()
                        },
                    ));
                })
                .insert(UIDropdown {
                    options: if element.dropdown_options.is_empty() {
                        vec!["Option 1".to_string(), "Option 2".to_string()]
                    } else {
                        element.dropdown_options.clone()
                    },
                    selected_index: 0,
                    is_open: false,
                    popup_entity: None,
                    text_entity,
                })
                .set_parent(parent);
        }
        UIBuilderElementType::Window => {
            let window_id = commands
                .spawn(NodeBundle {
                    style: Style {
                        flex_direction: FlexDirection::Column,
                        border: UiRect::all(Val::Px(element.border_width)),
                        ..common_style.clone()
                    },
                    background_color: BackgroundColor(bg_color),
                    border_color: BorderColor(Color::srgba(
                        element.border_color[0],
                        element.border_color[1],
                        element.border_color[2],
                        element.border_color[3],
                    )),
                    border_radius: BorderRadius::all(Val::Px(element.corner_radius)),
                    visibility,
                    z_index,
                    ..default()
                })
                .insert(UIWindow)
                .set_parent(parent)
                .id();

            // Title Bar
            commands
                .spawn(ButtonBundle {
                    style: Style {
                        width: Val::Percent(100.0),
                        height: Val::Px(30.0),
                        padding: UiRect::horizontal(Val::Px(10.0)),
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    background_color: BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.5)),
                    border_radius: BorderRadius::new(
                        Val::Px(element.corner_radius),
                        Val::Px(element.corner_radius),
                        Val::Px(0.0),
                        Val::Px(0.0),
                    ),
                    ..default()
                })
                .insert(UIWindowHeader {
                    window_entity: window_id,
                })
                .set_parent(window_id)
                .with_children(|p| {
                    p.spawn(TextBundle::from_section(
                        &element.text,
                        TextStyle {
                            font_size: 16.0,
                            color: Color::WHITE,
                            ..default()
                        },
                    ));
                });
        }
        UIBuilderElementType::Icon => {
            if !element.image_path.is_empty() {
                let image_handle = asset_server.load(&element.image_path);
                commands
                    .spawn(ImageBundle {
                        style: common_style.clone(),
                        image: UiImage::new(image_handle),
                        visibility,
                        z_index,
                        ..default()
                    })
                    .insert(BorderRadius::all(Val::Px(element.corner_radius)))
                    .set_parent(parent);
            } else {
                commands
                    .spawn(NodeBundle {
                        style: common_style.clone(),
                        background_color: BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.5)), // Placeholder
                        border_radius: BorderRadius::all(Val::Px(element.corner_radius)),
                        ..default()
                    })
                    .set_parent(parent);
            }
        }
        UIBuilderElementType::Image => {
            if !element.image_path.is_empty() {
                let image_handle = asset_server.load(&element.image_path);
                commands
                    .spawn(ImageBundle {
                        style: common_style.clone(),
                        image: UiImage::new(image_handle),
                        visibility,
                        z_index,
                        ..default()
                    })
                    .set_parent(parent);
            } else {
                commands
                    .spawn(NodeBundle {
                        style: common_style.clone(),
                        background_color: BackgroundColor(Color::srgb(0.5, 0.5, 0.5)),
                        border_radius: BorderRadius::all(Val::Px(element.corner_radius)),
                        ..default()
                    })
                    .with_children(|p| {
                        p.spawn(TextBundle::from_section(
                            "Image",
                            TextStyle {
                                font_size: 12.0,
                                ..default()
                            },
                        ));
                    })
                    .set_parent(parent);
            }
        }
        UIBuilderElementType::ImageButton => {
            let normal_color = Color::srgba(
                element.bg_color[0],
                element.bg_color[1],
                element.bg_color[2],
                element.bg_color[3],
            );
            let hover_color = Color::srgba(
                element.hover_color[0],
                element.hover_color[1],
                element.hover_color[2],
                element.hover_color[3],
            );
            let pressed_color = Color::srgba(
                element.hover_color[0] * 0.8,
                element.hover_color[1] * 0.8,
                element.hover_color[2] * 0.8,
                element.hover_color[3],
            );

            let mut cmd = commands.spawn(ButtonBundle {
                style: Style {
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(Val::Px(element.border_width)),
                    ..common_style.clone()
                },
                background_color: BackgroundColor(normal_color),
                border_color: BorderColor(Color::srgba(
                    element.border_color[0],
                    element.border_color[1],
                    element.border_color[2],
                    element.border_color[3],
                )),
                border_radius: BorderRadius::all(Val::Px(element.corner_radius)),
                visibility,
                z_index,
                ..default()
            });

            if !element.image_path.is_empty() {
                let image_handle = asset_server.load(&element.image_path);
                cmd.insert(UiImage::new(image_handle));
            }

            cmd.insert(UIButton {
                normal_color,
                pressed_color,
                hover_color,
                on_click: element.on_click.clone(),
                on_hover: element.on_hover.clone(),
            })
            .set_parent(parent);
        }
        _ => {
            commands
                .spawn(NodeBundle {
                    style: Style {
                        border: UiRect::all(Val::Px(element.border_width)),
                        ..common_style
                    },
                    background_color: BackgroundColor(bg_color),
                    border_color: BorderColor(Color::srgba(
                        element.border_color[0],
                        element.border_color[1],
                        element.border_color[2],
                        element.border_color[3],
                    )),
                    border_radius: BorderRadius::all(Val::Px(element.corner_radius)),
                    ..default()
                })
                .set_parent(parent);
        }
    }
}

fn button_interaction_system(
    mut interaction_query: Query<
        (&Interaction, &mut BackgroundColor, &UIButton, Option<&Name>),
        (Changed<Interaction>, With<UIButton>),
    >,
    mut event_writer: EventWriter<UIInteractionEvent>,
) {
    for (interaction, mut color, button, name) in &mut interaction_query {
        match *interaction {
            Interaction::Pressed => {
                *color = BackgroundColor(button.pressed_color);
                if !button.on_click.is_empty() {
                    event_writer.send(UIInteractionEvent {
                        element_name: name.map(|n| n.to_string()).unwrap_or_default(),
                        interaction_type: InteractionType::Click,
                        function_name: button.on_click.clone(),
                    });
                }
            }
            Interaction::Hovered => {
                *color = BackgroundColor(button.hover_color);
                if !button.on_hover.is_empty() {
                    event_writer.send(UIInteractionEvent {
                        element_name: name.map(|n| n.to_string()).unwrap_or_default(),
                        interaction_type: InteractionType::Hover,
                        function_name: button.on_hover.clone(),
                    });
                }
            }
            Interaction::None => *color = BackgroundColor(button.normal_color),
        }
    }
}

fn checkbox_interaction_system(
    mut interaction_query: Query<
        (&Interaction, &mut UICheckbox),
        (Changed<Interaction>, With<Button>),
    >,
    mut bg_query: Query<&mut BackgroundColor, Without<UICheckbox>>,
) {
    for (interaction, mut checkbox) in &mut interaction_query {
        if *interaction == Interaction::Pressed {
            checkbox.checked = !checkbox.checked;
            if let Ok(mut bg_color) = bg_query.get_mut(checkbox.check_entity) {
                *bg_color = if checkbox.checked {
                    BackgroundColor(Color::srgb(0.2, 0.8, 0.2))
                } else {
                    BackgroundColor(Color::srgb(0.15, 0.15, 0.15))
                };
            }
        }
    }
}

fn toggle_interaction_system(
    mut interaction_query: Query<
        (
            &Interaction,
            &mut UIToggle,
            &mut Style,
            &mut BackgroundColor,
        ),
        (Changed<Interaction>, With<Button>),
    >,
) {
    for (interaction, mut toggle, mut style, mut bg_color) in &mut interaction_query {
        if *interaction == Interaction::Pressed {
            toggle.is_on = !toggle.is_on;
            style.justify_content = if toggle.is_on {
                JustifyContent::FlexEnd
            } else {
                JustifyContent::FlexStart
            };
            *bg_color = if toggle.is_on {
                BackgroundColor(Color::srgb(0.2, 0.8, 0.2))
            } else {
                BackgroundColor(Color::srgb(0.2, 0.2, 0.2))
            };
        }
    }
}

fn dropdown_interaction_system(
    mut commands: Commands,
    mut interaction_query: Query<
        (Entity, &Interaction, &mut UIDropdown, &Node),
        (Changed<Interaction>, With<Button>),
    >,
) {
    for (entity, interaction, mut dropdown, _) in &mut interaction_query {
        if *interaction == Interaction::Pressed {
            dropdown.is_open = !dropdown.is_open;

            if dropdown.is_open {
                // Spawn popup
                let popup = commands
                    .spawn(NodeBundle {
                        style: Style {
                            position_type: PositionType::Absolute,
                            top: Val::Percent(100.0),
                            left: Val::Px(0.0),
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Column,
                            ..default()
                        },
                        background_color: BackgroundColor(Color::srgb(0.15, 0.15, 0.15)),
                        z_index: ZIndex::Global(100),
                        ..default()
                    })
                    .with_children(|p| {
                        for (i, option) in dropdown.options.iter().enumerate() {
                            p.spawn(ButtonBundle {
                                style: Style {
                                    width: Val::Percent(100.0),
                                    height: Val::Px(30.0),
                                    justify_content: JustifyContent::FlexStart,
                                    padding: UiRect::all(Val::Px(5.0)),
                                    ..default()
                                },
                                ..default()
                            })
                            .insert(DropdownOption {
                                dropdown_entity: entity,
                                index: i,
                            })
                            .with_children(|b| {
                                b.spawn(TextBundle::from_section(
                                    option,
                                    TextStyle {
                                        font_size: 14.0,
                                        color: Color::WHITE,
                                        ..default()
                                    },
                                ));
                            });
                        }
                    })
                    .id();
                dropdown.popup_entity = Some(popup);
                commands.entity(entity).add_child(popup);
            } else {
                // Close popup
                if let Some(popup) = dropdown.popup_entity {
                    commands.entity(popup).despawn_recursive();
                    dropdown.popup_entity = None;
                }
            }
        }
    }
}

fn dropdown_option_interaction_system(
    mut commands: Commands,
    mut interaction_query: Query<
        (&Interaction, &DropdownOption),
        (Changed<Interaction>, With<Button>),
    >,
    mut dropdown_query: Query<&mut UIDropdown, Without<DropdownOption>>,
    mut text_query: Query<&mut Text>,
) {
    for (interaction, option) in &mut interaction_query {
        if *interaction == Interaction::Pressed {
            if let Ok(mut dropdown) = dropdown_query.get_mut(option.dropdown_entity) {
                dropdown.selected_index = option.index;
                dropdown.is_open = false;

                // Update text
                if let Some(selected_text) = dropdown.options.get(option.index) {
                    if let Ok(mut text) = text_query.get_mut(dropdown.text_entity) {
                        text.sections[0].value = selected_text.clone();
                    }
                }

                // Close popup
                if let Some(popup) = dropdown.popup_entity {
                    commands.entity(popup).despawn_recursive();
                    dropdown.popup_entity = None;
                }
            }
        }
    }
}

fn slider_interaction_system(
    mut interaction_query: Query<
        (Entity, &Interaction, &mut UISlider, &Node),
        (Changed<Interaction>, With<Button>),
    >,
    mut ui_state: ResMut<UiState>,
    mouse: Res<ButtonInput<MouseButton>>,
) {
    // Start dragging
    for (entity, interaction, _, _) in &mut interaction_query {
        if *interaction == Interaction::Pressed {
            ui_state.dragging_slider = Some(entity);
        }
    }

    // Stop dragging
    if mouse.just_released(MouseButton::Left) {
        ui_state.dragging_slider = None;
    }
}

fn slider_logic(
    mut sliders: Query<(Entity, &Interaction, &mut UISlider, &Node, &GlobalTransform)>,
    mut style_query: Query<&mut Style>,
    windows: Query<&Window>,
    mouse: Res<ButtonInput<MouseButton>>,
) {
    if let Ok(window) = windows.get_single() {
        if let Some(cursor_position) = window.cursor_position() {
            for (entity, interaction, mut slider, node, transform) in &mut sliders {
                if *interaction == Interaction::Pressed
                    || (*interaction == Interaction::Hovered && mouse.pressed(MouseButton::Left))
                {
                    let node_pos = transform.translation().truncate();
                    let half_size = node.size() / 2.0;
                    let min_x = node_pos.x - half_size.x;

                    let relative_x = (cursor_position.x - min_x).clamp(0.0, node.size().x);
                    let pct = relative_x / node.size().x;

                    slider.value = slider.min + pct * (slider.max - slider.min);

                    // Update visual
                    if let Ok(mut style) = style_query.get_mut(slider.fill_entity) {
                        style.width = Val::Percent(pct * 100.0);
                    }
                }
            }
        }
    }
}

fn text_field_system(
    mut interaction_query: Query<
        (Entity, &Interaction, &mut BorderColor),
        (Changed<Interaction>, With<UITextField>),
    >,
    mut text_fields: Query<&mut UITextField>,
    mut ui_state: ResMut<UiState>,
    keys: Res<ButtonInput<KeyCode>>,
    mut text_query: Query<&mut Text>,
) {
    // 1. Handle Focus Changes
    for (entity, interaction, mut border) in &mut interaction_query {
        if *interaction == Interaction::Pressed {
            // Unfocus previous
            if let Some(prev) = ui_state.focused_entity {
                if prev != entity {
                    // Reset previous border if needed (omitted for simplicity)
                }
            }
            ui_state.focused_entity = Some(entity);
            *border = BorderColor(Color::srgb(0.2, 0.6, 1.0));
        }
    }

    // 2. Handle Input
    if let Some(focused) = ui_state.focused_entity {
        if let Ok(mut field) = text_fields.get_mut(focused) {
            let mut changed = false;
            let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);

            for key in keys.get_just_pressed() {
                match key {
                    KeyCode::Backspace => {
                        field.text.pop();
                        changed = true;
                    }
                    KeyCode::Space => {
                        field.text.push(' ');
                        changed = true;
                    }
                    KeyCode::KeyA => {
                        field.text.push(if shift { 'A' } else { 'a' });
                        changed = true;
                    }
                    KeyCode::KeyB => {
                        field.text.push(if shift { 'B' } else { 'b' });
                        changed = true;
                    }
                    KeyCode::KeyC => {
                        field.text.push(if shift { 'C' } else { 'c' });
                        changed = true;
                    }
                    KeyCode::KeyD => {
                        field.text.push(if shift { 'D' } else { 'd' });
                        changed = true;
                    }
                    KeyCode::KeyE => {
                        field.text.push(if shift { 'E' } else { 'e' });
                        changed = true;
                    }
                    KeyCode::KeyF => {
                        field.text.push(if shift { 'F' } else { 'f' });
                        changed = true;
                    }
                    KeyCode::KeyG => {
                        field.text.push(if shift { 'G' } else { 'g' });
                        changed = true;
                    }
                    KeyCode::KeyH => {
                        field.text.push(if shift { 'H' } else { 'h' });
                        changed = true;
                    }
                    KeyCode::KeyI => {
                        field.text.push(if shift { 'I' } else { 'i' });
                        changed = true;
                    }
                    KeyCode::KeyJ => {
                        field.text.push(if shift { 'J' } else { 'j' });
                        changed = true;
                    }
                    KeyCode::KeyK => {
                        field.text.push(if shift { 'K' } else { 'k' });
                        changed = true;
                    }
                    KeyCode::KeyL => {
                        field.text.push(if shift { 'L' } else { 'l' });
                        changed = true;
                    }
                    KeyCode::KeyM => {
                        field.text.push(if shift { 'M' } else { 'm' });
                        changed = true;
                    }
                    KeyCode::KeyN => {
                        field.text.push(if shift { 'N' } else { 'n' });
                        changed = true;
                    }
                    KeyCode::KeyO => {
                        field.text.push(if shift { 'O' } else { 'o' });
                        changed = true;
                    }
                    KeyCode::KeyP => {
                        field.text.push(if shift { 'P' } else { 'p' });
                        changed = true;
                    }
                    KeyCode::KeyQ => {
                        field.text.push(if shift { 'Q' } else { 'q' });
                        changed = true;
                    }
                    KeyCode::KeyR => {
                        field.text.push(if shift { 'R' } else { 'r' });
                        changed = true;
                    }
                    KeyCode::KeyS => {
                        field.text.push(if shift { 'S' } else { 's' });
                        changed = true;
                    }
                    KeyCode::KeyT => {
                        field.text.push(if shift { 'T' } else { 't' });
                        changed = true;
                    }
                    KeyCode::KeyU => {
                        field.text.push(if shift { 'U' } else { 'u' });
                        changed = true;
                    }
                    KeyCode::KeyV => {
                        field.text.push(if shift { 'V' } else { 'v' });
                        changed = true;
                    }
                    KeyCode::KeyW => {
                        field.text.push(if shift { 'W' } else { 'w' });
                        changed = true;
                    }
                    KeyCode::KeyX => {
                        field.text.push(if shift { 'X' } else { 'x' });
                        changed = true;
                    }
                    KeyCode::KeyY => {
                        field.text.push(if shift { 'Y' } else { 'y' });
                        changed = true;
                    }
                    KeyCode::KeyZ => {
                        field.text.push(if shift { 'Z' } else { 'z' });
                        changed = true;
                    }
                    KeyCode::Digit0 => {
                        field.text.push(if shift { ')' } else { '0' });
                        changed = true;
                    }
                    KeyCode::Digit1 => {
                        field.text.push(if shift { '!' } else { '1' });
                        changed = true;
                    }
                    KeyCode::Digit2 => {
                        field.text.push(if shift { '@' } else { '2' });
                        changed = true;
                    }
                    KeyCode::Digit3 => {
                        field.text.push(if shift { '#' } else { '3' });
                        changed = true;
                    }
                    KeyCode::Digit4 => {
                        field.text.push(if shift { '$' } else { '4' });
                        changed = true;
                    }
                    KeyCode::Digit5 => {
                        field.text.push(if shift { '%' } else { '5' });
                        changed = true;
                    }
                    KeyCode::Digit6 => {
                        field.text.push(if shift { '^' } else { '6' });
                        changed = true;
                    }
                    KeyCode::Digit7 => {
                        field.text.push(if shift { '&' } else { '7' });
                        changed = true;
                    }
                    KeyCode::Digit8 => {
                        field.text.push(if shift { '*' } else { '8' });
                        changed = true;
                    }
                    KeyCode::Digit9 => {
                        field.text.push(if shift { '(' } else { '9' });
                        changed = true;
                    }
                    KeyCode::Period => {
                        field.text.push(if shift { '>' } else { '.' });
                        changed = true;
                    }
                    KeyCode::Comma => {
                        field.text.push(if shift { '<' } else { ',' });
                        changed = true;
                    }
                    KeyCode::Minus => {
                        field.text.push(if shift { '_' } else { '-' });
                        changed = true;
                    }
                    _ => {}
                }
            }

            if changed {
                if let Ok(mut text) = text_query.get_mut(field.text_entity) {
                    text.sections[0].value = if field.text.is_empty() {
                        field.placeholder.clone()
                    } else {
                        field.text.clone()
                    };
                    text.sections[0].style.color = if field.text.is_empty() {
                        Color::srgb(0.5, 0.5, 0.5)
                    } else {
                        Color::WHITE
                    };
                }
            }
        }
    }
}

fn window_drag_system(
    mut interaction_query: Query<
        (&Interaction, &UIWindowHeader),
        (Changed<Interaction>, With<Button>),
    >,
    mut window_query: Query<&mut Style, With<UIWindow>>,
    mut ui_state: ResMut<UiState>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut mouse_motion: EventReader<bevy::input::mouse::MouseMotion>,
) {
    // Start Dragging
    for (interaction, header) in &mut interaction_query {
        if *interaction == Interaction::Pressed {
            ui_state.dragging_window = Some(header.window_entity);
        }
    }

    // Continue Dragging
    if let Some(entity) = ui_state.dragging_window {
        if mouse.pressed(MouseButton::Left) {
            let mut delta = Vec2::ZERO;
            for event in mouse_motion.read() {
                delta += event.delta;
            }

            if delta != Vec2::ZERO {
                if let Ok(mut style) = window_query.get_mut(entity) {
                    if let Val::Px(x) = style.left {
                        style.left = Val::Px(x + delta.x);
                    }
                    if let Val::Px(y) = style.top {
                        style.top = Val::Px(y + delta.y);
                    }
                }
            }
        } else {
            ui_state.dragging_window = None;
        }
    }
}
fn progress_bar_logic(progress_query: Query<&UIProgressBar>, mut style_query: Query<&mut Style>) {
    for bar in progress_query.iter() {
        if let Ok(mut style) = style_query.get_mut(bar.fill_entity) {
            let percent = (bar.value / bar.max).clamp(0.0, 1.0) * 100.0;
            style.width = Val::Percent(percent);
        }
    }
}
