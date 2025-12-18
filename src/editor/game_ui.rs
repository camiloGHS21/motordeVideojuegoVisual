// Game UI System - In-game user interface components
// Similar to Unity Canvas/UI / Godot Control nodes

use bevy::prelude::*;
use bevy_egui::egui;
use serde::{Deserialize, Serialize};

// ============================================================================
// UI CANVAS
// ============================================================================

/// Root container for UI elements (like Unity Canvas)
#[derive(Component)]
pub struct UICanvas {
    pub render_mode: UIRenderMode,
    pub sort_order: i32,
    pub reference_resolution: Vec2,
    pub scale_mode: UIScaleMode,
}

impl Default for UICanvas {
    fn default() -> Self {
        Self {
            render_mode: UIRenderMode::ScreenOverlay,
            sort_order: 0,
            reference_resolution: Vec2::new(1920.0, 1080.0),
            scale_mode: UIScaleMode::ScaleWithScreen,
        }
    }
}

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Default)]
pub enum UIRenderMode {
    #[default]
    ScreenOverlay,
    ScreenCamera,
    WorldSpace,
}

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Default)]
pub enum UIScaleMode {
    #[default]
    ScaleWithScreen,
    ConstantPixelSize,
    ConstantPhysicalSize,
}

// ============================================================================
// UI COMPONENTS
// ============================================================================

/// UI Button - clickable element
#[derive(Component, Clone, Serialize, Deserialize, Reflect)]
#[reflect(Component)]
pub struct UIButton {
    pub text: String,
    pub font_size: f32,
    pub normal_color: Color,
    pub hover_color: Color,
    pub pressed_color: Color,
    pub disabled_color: Color,
    pub text_color: Color,
    pub enabled: bool,
    pub is_hovered: bool,
    pub is_pressed: bool,
    pub on_click_event: Option<String>,
    pub visible: bool,
    pub z_order: i32,
}

impl Default for UIButton {
    fn default() -> Self {
        Self {
            text: "Button".to_string(),
            font_size: 16.0,
            normal_color: Color::srgba(0.2, 0.2, 0.8, 1.0),
            hover_color: Color::srgba(0.3, 0.3, 0.9, 1.0),
            pressed_color: Color::srgba(0.1, 0.1, 0.6, 1.0),
            disabled_color: Color::srgba(0.4, 0.4, 0.4, 1.0),
            text_color: Color::WHITE,
            enabled: true,
            is_hovered: false,
            is_pressed: false,
            on_click_event: None,
            visible: true,
            z_order: 0,
        }
    }
}

/// UI Label - text display
#[derive(Component, Clone, Serialize, Deserialize, Reflect)]
#[reflect(Component)]
pub struct UILabel {
    pub text: String,
    pub font_size: f32,
    pub color: Color,
    pub alignment: UITextAlign,
    pub rich_text: bool,
    pub visible: bool,
    pub z_order: i32,
}

impl Default for UILabel {
    fn default() -> Self {
        Self {
            text: "Label".to_string(),
            font_size: 14.0,
            color: Color::WHITE,
            alignment: UITextAlign::Left,
            rich_text: false,
            visible: true,
            z_order: 0,
        }
    }
}

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Default, Reflect, Debug)]
#[reflect(Default)]
pub enum UITextAlign {
    #[default]
    Left,
    Center,
    Right,
}

/// UI Panel - container with background
#[derive(Component, Clone, Serialize, Deserialize, Reflect)]
#[reflect(Component)]
pub struct UIPanel {
    pub background_color: Color,
    pub border_color: Color,
    pub border_width: f32,
    pub corner_radius: f32,
    pub visible: bool,
    pub z_order: i32,
}

impl Default for UIPanel {
    fn default() -> Self {
        Self {
            background_color: Color::srgba(0.1, 0.1, 0.1, 0.9),
            border_color: Color::srgba(0.3, 0.3, 0.3, 1.0),
            border_width: 1.0,
            corner_radius: 4.0,
            visible: true,
            z_order: 0,
        }
    }
}

/// UI Image - displays a texture
#[derive(Component, Clone, Serialize, Deserialize, Reflect)]
#[reflect(Component)]
pub struct UIImage {
    pub texture_path: String,
    pub color: Color,
    pub visible: bool,
    pub z_order: i32,
}

impl Default for UIImage {
    fn default() -> Self {
        Self {
            texture_path: "".to_string(),
            color: Color::WHITE,
            visible: true,
            z_order: 0,
        }
    }
}

/// UI ProgressBar - shows progress
#[derive(Component, Clone, Serialize, Deserialize, Reflect)]
#[reflect(Component)]
pub struct UIProgressBar {
    pub value: f32, // 0.0 - 1.0
    pub max_value: f32,
    pub background_color: Color,
    pub fill_color: Color,
    pub show_text: bool,
    pub text_format: String,
    pub visible: bool,
    pub z_order: i32,
}

impl Default for UIProgressBar {
    fn default() -> Self {
        Self {
            value: 0.5,
            max_value: 1.0,
            background_color: Color::srgba(0.2, 0.2, 0.2, 1.0),
            fill_color: Color::srgba(0.2, 0.8, 0.2, 1.0),
            show_text: true,
            text_format: "{value}%".to_string(),
            visible: true,
            z_order: 0,
        }
    }
}

/// UI Slider - user-adjustable value
#[derive(Component, Clone, Serialize, Deserialize, Reflect)]
#[reflect(Component)]
pub struct UISlider {
    pub value: f32,
    pub min: f32,
    pub max: f32,
    pub background_color: Color,
    pub fill_color: Color,
    pub handle_color: Color,
    pub visible: bool,
    pub z_order: i32,
}

impl Default for UISlider {
    fn default() -> Self {
        Self {
            value: 0.5,
            min: 0.0,
            max: 1.0,
            background_color: Color::srgba(0.2, 0.2, 0.2, 1.0),
            fill_color: Color::srgba(0.2, 0.6, 0.8, 1.0),
            handle_color: Color::WHITE,
            visible: true,
            z_order: 0,
        }
    }
}

/// UI TextField - text input
#[derive(Component, Clone, Serialize, Deserialize, Reflect)]
#[reflect(Component)]
pub struct UITextField {
    pub text: String,
    pub placeholder: String,
    pub font_size: f32,
    pub background_color: Color,
    pub text_color: Color,
    pub visible: bool,
    pub z_order: i32,
}

impl Default for UITextField {
    fn default() -> Self {
        Self {
            text: "".to_string(),
            placeholder: "Enter text...".to_string(),
            font_size: 14.0,
            background_color: Color::srgba(0.1, 0.1, 0.1, 1.0),
            text_color: Color::WHITE,
            visible: true,
            z_order: 0,
        }
    }
}

/// UI Checkbox - toggle
#[derive(Component, Clone, Serialize, Deserialize, Reflect)]
#[reflect(Component)]
pub struct UIToggle {
    pub is_on: bool,
    pub label: String,
    pub on_color: Color,
    pub off_color: Color,
    pub check_color: Color,
    pub visible: bool,
    pub z_order: i32,
}

impl Default for UIToggle {
    fn default() -> Self {
        Self {
            is_on: false,
            label: "Toggle".to_string(),
            on_color: Color::srgba(0.2, 0.2, 0.2, 1.0),
            off_color: Color::srgba(0.2, 0.2, 0.2, 1.0),
            check_color: Color::srgba(0.2, 0.8, 0.2, 1.0),
            visible: true,
            z_order: 0,
        }
    }
}

/// UI Dropdown - selection
#[derive(Component, Clone, Serialize, Deserialize, Reflect)]
#[reflect(Component)]
pub struct UIDropdown {
    pub options: Vec<String>,
    pub selected_index: Option<usize>,
    pub background_color: Color,
    pub text_color: Color,
    pub visible: bool,
    pub z_order: i32,
}

impl Default for UIDropdown {
    fn default() -> Self {
        Self {
            options: vec!["Option A".to_string(), "Option B".to_string()],
            selected_index: Some(0),
            background_color: Color::srgba(0.15, 0.15, 0.15, 1.0),
            text_color: Color::WHITE,
            visible: true,
            z_order: 0,
        }
    }
}

// ============================================================================
// UI RECT TRANSFORM (positioning)
// ============================================================================

#[derive(Component, Clone, Serialize, Deserialize, Reflect)]
#[reflect(Component)]
pub struct UIRect {
    pub anchor_min: Vec2, // 0-1 relative to parent
    pub anchor_max: Vec2,
    pub pivot: Vec2,    // 0-1 within element
    pub position: Vec2, // offset from anchor
    pub size: Vec2,
}

impl Default for UIRect {
    fn default() -> Self {
        Self {
            anchor_min: Vec2::new(0.5, 0.5),
            anchor_max: Vec2::new(0.5, 0.5),
            pivot: Vec2::new(0.5, 0.5),
            position: Vec2::ZERO,
            size: Vec2::new(100.0, 30.0),
        }
    }
}

// ============================================================================
// UI RENDERING (using egui for now)
// ============================================================================

pub fn ui_render_system(
    mut egui_ctx: bevy_egui::EguiContexts,
    game_control: Res<crate::editor::GameControl>,
    button_query: Query<(Entity, &UIButton, Option<&UIRect>)>,
    label_query: Query<(Entity, &UILabel, Option<&UIRect>)>,
    panel_query: Query<(Entity, &UIPanel, Option<&UIRect>)>,

    progress_query: Query<(Entity, &UIProgressBar, Option<&UIRect>)>,
    image_query: Query<(Entity, &UIImage, Option<&UIRect>)>,
    slider_query: Query<(Entity, &UISlider, Option<&UIRect>)>,
    textfield_query: Query<(Entity, &UITextField, Option<&UIRect>)>,
    toggle_query: Query<(Entity, &UIToggle, Option<&UIRect>)>,
    dropdown_query: Query<(Entity, &UIDropdown, Option<&UIRect>)>,
) {
    // Only render during game play
    if game_control.state != crate::editor::GameState::Running {
        return;
    }

    let Some(ctx) = egui_ctx.try_ctx_mut() else {
        return;
    };

    enum UIComponent<'a> {
        Button(&'a UIButton),
        Label(&'a UILabel),
        Panel(&'a UIPanel),

        ProgressBar(&'a UIProgressBar),
        Image(&'a UIImage),
        Slider(&'a UISlider),
        TextField(&'a UITextField),
        Toggle(&'a UIToggle),
        Dropdown(&'a UIDropdown),
    }

    struct RenderItem<'a> {
        z_order: i32,
        entity: Entity,
        rect: Option<&'a UIRect>,
        component: UIComponent<'a>,
    }

    let mut items: Vec<RenderItem> = Vec::new();

    for (entity, button, rect) in button_query.iter() {
        if button.visible {
            items.push(RenderItem {
                z_order: button.z_order,
                entity,
                rect,
                component: UIComponent::Button(button),
            });
        }
    }
    for (entity, label, rect) in label_query.iter() {
        if label.visible {
            items.push(RenderItem {
                z_order: label.z_order,
                entity,
                rect,
                component: UIComponent::Label(label),
            });
        }
    }
    for (entity, panel, rect) in panel_query.iter() {
        if panel.visible {
            items.push(RenderItem {
                z_order: panel.z_order,
                entity,
                rect,
                component: UIComponent::Panel(panel),
            });
        }
    }
    for (entity, progress, rect) in progress_query.iter() {
        if progress.visible {
            items.push(RenderItem {
                z_order: progress.z_order,
                entity,
                rect,
                component: UIComponent::ProgressBar(progress),
            });
        }
    }
    for (entity, image, rect) in image_query.iter() {
        if image.visible {
            items.push(RenderItem {
                z_order: image.z_order,
                entity,
                rect,
                component: UIComponent::Image(image),
            });
        }
    }
    for (entity, slider, rect) in slider_query.iter() {
        if slider.visible {
            items.push(RenderItem {
                z_order: slider.z_order,
                entity,
                rect,
                component: UIComponent::Slider(slider),
            });
        }
    }
    for (entity, textfield, rect) in textfield_query.iter() {
        if textfield.visible {
            items.push(RenderItem {
                z_order: textfield.z_order,
                entity,
                rect,
                component: UIComponent::TextField(textfield),
            });
        }
    }
    for (entity, toggle, rect) in toggle_query.iter() {
        if toggle.visible {
            items.push(RenderItem {
                z_order: toggle.z_order,
                entity,
                rect,
                component: UIComponent::Toggle(toggle),
            });
        }
    }
    for (entity, dropdown, rect) in dropdown_query.iter() {
        if dropdown.visible {
            items.push(RenderItem {
                z_order: dropdown.z_order,
                entity,
                rect,
                component: UIComponent::Dropdown(dropdown),
            });
        }
    }

    // Sort by z_order
    items.sort_by_key(|k| k.z_order);

    // Create overlay area for game UI
    egui::Area::new(egui::Id::new("game_ui_overlay"))
        .fixed_pos(egui::Pos2::ZERO)
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            let screen_rect = ui.ctx().screen_rect();

            for item in items {
                let (pos, size) = get_pos_and_size(item.rect, screen_rect);
                // Use entity bits as ID to ensure uniqueness and stability
                let id = egui::Id::new(item.entity.to_bits());

                egui::Area::new(id)
                    .fixed_pos(pos)
                    .show(ui.ctx(), |ui| match item.component {
                        UIComponent::Panel(panel) => {
                            let frame = egui::Frame::none()
                                .fill(color_to_egui(panel.background_color))
                                .stroke(egui::Stroke::new(
                                    panel.border_width,
                                    color_to_egui(panel.border_color),
                                ))
                                .rounding(panel.corner_radius);
                            frame.show(ui, |ui| {
                                ui.allocate_space(egui::vec2(size.x, size.y));
                            });
                        }
                        UIComponent::Label(label) => {
                            ui.label(
                                egui::RichText::new(&label.text)
                                    .size(label.font_size)
                                    .color(color_to_egui(label.color)),
                            );
                        }
                        UIComponent::ProgressBar(progress) => {
                            let progress_val = progress.value / progress.max_value;
                            ui.add(
                                egui::ProgressBar::new(progress_val)
                                    .desired_width(size.x)
                                    .show_percentage(),
                            );
                        }
                        UIComponent::Button(button) => {
                            let btn_response = ui.add_sized(
                                [size.x, size.y],
                                egui::Button::new(
                                    egui::RichText::new(&button.text)
                                        .size(button.font_size)
                                        .color(color_to_egui(button.text_color)),
                                ),
                            );

                            if btn_response.clicked() {
                                info!("🔘 Button clicked: {}", button.text);
                            }
                        }

                        UIComponent::Image(image) => {
                            ui.painter().rect_filled(
                                ui.max_rect(),
                                0.0,
                                color_to_egui(image.color),
                            );
                        }
                        UIComponent::Slider(slider) => {
                            let mut val = slider.value;
                            ui.add(
                                egui::Slider::new(&mut val, slider.min..=slider.max)
                                    .show_value(true)
                                    .text(""),
                            );
                        }
                        UIComponent::TextField(textfield) => {
                            let mut text = textfield.text.clone();
                            ui.add(
                                egui::TextEdit::singleline(&mut text)
                                    .hint_text(&textfield.placeholder)
                                    .font(egui::FontId::proportional(textfield.font_size))
                                    .text_color(color_to_egui(textfield.text_color)),
                            );
                        }
                        UIComponent::Toggle(toggle) => {
                            let mut on = toggle.is_on;
                            ui.checkbox(&mut on, &toggle.label);
                        }
                        UIComponent::Dropdown(dropdown) => {
                            let selected_text = dropdown
                                .selected_index
                                .and_then(|i| dropdown.options.get(i))
                                .map(|s| s.as_str())
                                .unwrap_or("Select...");

                            egui::ComboBox::from_id_source(id)
                                .selected_text(selected_text)
                                .show_ui(ui, |ui| {
                                    for option in &dropdown.options {
                                        ui.label(option);
                                    }
                                });
                        }
                    });
            }
        });
}

fn get_pos_and_size(rect_opt: Option<&UIRect>, screen: egui::Rect) -> (egui::Pos2, Vec2) {
    match rect_opt {
        Some(rect) => {
            let pos = calculate_screen_pos(rect, screen);
            (pos, rect.size)
        }
        None => {
            // Default position: center of screen with default size
            (
                egui::Pos2::new(screen.center().x - 50.0, screen.center().y - 15.0),
                Vec2::new(100.0, 30.0),
            )
        }
    }
}

fn calculate_screen_pos(rect: &UIRect, screen: egui::Rect) -> egui::Pos2 {
    let anchor_x = screen.min.x + rect.anchor_min.x * screen.width();
    let anchor_y = screen.min.y + (1.0 - rect.anchor_min.y) * screen.height();

    egui::Pos2::new(
        anchor_x + rect.position.x - rect.pivot.x * rect.size.x,
        anchor_y - rect.position.y - (1.0 - rect.pivot.y) * rect.size.y,
    )
}

fn color_to_egui(color: Color) -> egui::Color32 {
    let c = color.to_srgba();
    egui::Color32::from_rgba_unmultiplied(
        (c.red * 255.0) as u8,
        (c.green * 255.0) as u8,
        (c.blue * 255.0) as u8,
        (c.alpha * 255.0) as u8,
    )
}

// ============================================================================
// UI INSPECTOR
// ============================================================================

pub fn ui_button_inspector(ui: &mut egui::Ui, button: &mut UIButton, rect: &mut UIRect) {
    ui.collapsing("🔘 UI Button", |ui| {
        ui.horizontal(|ui| {
            ui.label("Text:");
            ui.text_edit_singleline(&mut button.text);
        });
        ui.horizontal(|ui| {
            ui.label("Font Size:");
            ui.add(egui::DragValue::new(&mut button.font_size).speed(0.5));
        });
        ui.checkbox(&mut button.enabled, "Enabled");

        ui.separator();
        ui_rect_inspector(ui, rect);
    });
}

pub fn ui_label_inspector(ui: &mut egui::Ui, label: &mut UILabel, rect: &mut UIRect) {
    ui.collapsing("📝 UI Label", |ui| {
        ui.horizontal(|ui| {
            ui.label("Text:");
            ui.text_edit_singleline(&mut label.text);
        });
        ui.horizontal(|ui| {
            ui.label("Font Size:");
            ui.add(egui::DragValue::new(&mut label.font_size).speed(0.5));
        });

        ui.separator();
        ui_rect_inspector(ui, rect);
    });
}

pub fn ui_progress_inspector(ui: &mut egui::Ui, progress: &mut UIProgressBar, rect: &mut UIRect) {
    ui.collapsing("📊 UI Progress Bar", |ui| {
        ui.horizontal(|ui| {
            ui.label("Value:");
            ui.add(egui::Slider::new(
                &mut progress.value,
                0.0..=progress.max_value,
            ));
        });
        ui.checkbox(&mut progress.show_text, "Show Text");

        ui.separator();
        ui_rect_inspector(ui, rect);
    });
}

pub fn ui_panel_inspector(ui: &mut egui::Ui, panel: &mut UIPanel, rect: &mut UIRect) {
    ui.collapsing("🔲 UI Panel", |ui| {
        ui.horizontal(|ui| {
            ui.label("Color:");
            let mut color = [
                panel.background_color.to_srgba().red,
                panel.background_color.to_srgba().green,
                panel.background_color.to_srgba().blue,
                panel.background_color.to_srgba().alpha,
            ];
            ui.color_edit_button_rgba_unmultiplied(&mut color);
            panel.background_color = Color::srgba(color[0], color[1], color[2], color[3]);
        });
        ui.horizontal(|ui| {
            ui.label("Border Color:");
            let mut color = [
                panel.border_color.to_srgba().red,
                panel.border_color.to_srgba().green,
                panel.border_color.to_srgba().blue,
                panel.border_color.to_srgba().alpha,
            ];
            ui.color_edit_button_rgba_unmultiplied(&mut color);
            panel.border_color = Color::srgba(color[0], color[1], color[2], color[3]);
        });
        ui.horizontal(|ui| {
            ui.label("Border Width:");
            ui.add(egui::DragValue::new(&mut panel.border_width).speed(0.1));
        });
        ui.horizontal(|ui| {
            ui.label("Corner Radius:");
            ui.add(egui::DragValue::new(&mut panel.corner_radius).speed(0.5));
        });
        ui.checkbox(&mut panel.visible, "Visible");
        ui.separator();
        ui_rect_inspector(ui, rect);
    });
}

pub fn ui_image_inspector(ui: &mut egui::Ui, image: &mut UIImage, rect: &mut UIRect) {
    ui.collapsing("🖼️ UI Image", |ui| {
        ui.horizontal(|ui| {
            ui.label("Texture Path:");
            ui.text_edit_singleline(&mut image.texture_path);
        });
        ui.horizontal(|ui| {
            ui.label("Color:");
            let mut color = [
                image.color.to_srgba().red,
                image.color.to_srgba().green,
                image.color.to_srgba().blue,
                image.color.to_srgba().alpha,
            ];
            ui.color_edit_button_rgba_unmultiplied(&mut color);
            image.color = Color::srgba(color[0], color[1], color[2], color[3]);
        });
        ui.checkbox(&mut image.visible, "Visible");
        ui.separator();
        ui_rect_inspector(ui, rect);
    });
}

pub fn ui_slider_inspector(ui: &mut egui::Ui, slider: &mut UISlider, rect: &mut UIRect) {
    ui.collapsing("🎚️ UI Slider", |ui| {
        ui.horizontal(|ui| {
            ui.label("Value:");
            ui.add(egui::DragValue::new(&mut slider.value).speed(0.01));
        });
        ui.horizontal(|ui| {
            ui.label("Min:");
            ui.add(egui::DragValue::new(&mut slider.min).speed(0.1));
            ui.label("Max:");
            ui.add(egui::DragValue::new(&mut slider.max).speed(0.1));
        });
        ui.checkbox(&mut slider.visible, "Visible");
        ui.separator();
        ui_rect_inspector(ui, rect);
    });
}

pub fn ui_textfield_inspector(ui: &mut egui::Ui, textfield: &mut UITextField, rect: &mut UIRect) {
    ui.collapsing("Tb UI TextField", |ui| {
        ui.horizontal(|ui| {
            ui.label("Text:");
            ui.text_edit_singleline(&mut textfield.text);
        });
        ui.horizontal(|ui| {
            ui.label("Placeholder:");
            ui.text_edit_singleline(&mut textfield.placeholder);
        });
        ui.checkbox(&mut textfield.visible, "Visible");
        ui.separator();
        ui_rect_inspector(ui, rect);
    });
}

pub fn ui_toggle_inspector(ui: &mut egui::Ui, toggle: &mut UIToggle, rect: &mut UIRect) {
    ui.collapsing("☑️ UI Toggle", |ui| {
        ui.horizontal(|ui| {
            ui.label("Label:");
            ui.text_edit_singleline(&mut toggle.label);
        });
        ui.checkbox(&mut toggle.is_on, "Is On");
        ui.checkbox(&mut toggle.visible, "Visible");
        ui.separator();
        ui_rect_inspector(ui, rect);
    });
}

pub fn ui_dropdown_inspector(ui: &mut egui::Ui, dropdown: &mut UIDropdown, rect: &mut UIRect) {
    ui.collapsing("🔽 UI Dropdown", |ui| {
        ui.label("Options:");
        // Simple list editing
        let mut to_remove = None;
        for (i, option) in dropdown.options.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                ui.text_edit_singleline(option);
                if ui.button("X").clicked() {
                    to_remove = Some(i);
                }
            });
        }
        if let Some(i) = to_remove {
            dropdown.options.remove(i);
        }
        if ui.button("Add Option").clicked() {
            dropdown.options.push("New Option".to_string());
        }

        ui.checkbox(&mut dropdown.visible, "Visible");
        ui.separator();
        ui_rect_inspector(ui, rect);
    });
}

fn ui_rect_inspector(ui: &mut egui::Ui, rect: &mut UIRect) {
    ui.label("Position:");
    ui.horizontal(|ui| {
        ui.label("X:");
        ui.add(egui::DragValue::new(&mut rect.position.x).speed(1.0));
        ui.label("Y:");
        ui.add(egui::DragValue::new(&mut rect.position.y).speed(1.0));
    });
    ui.label("Size:");
    ui.horizontal(|ui| {
        ui.label("W:");
        ui.add(egui::DragValue::new(&mut rect.size.x).speed(1.0));
        ui.label("H:");
        ui.add(egui::DragValue::new(&mut rect.size.y).speed(1.0));
    });
}

// ============================================================================
// UI PLUGIN
// ============================================================================

pub struct GameUIPlugin;

impl Plugin for GameUIPlugin {
    fn build(&self, app: &mut App) {
        app.register_type::<UIButton>()
            .register_type::<UILabel>()
            .register_type::<UIPanel>()
            .register_type::<UIProgressBar>()
            .register_type::<UIImage>()
            .register_type::<UISlider>()
            .register_type::<UITextField>()
            .register_type::<UIToggle>()
            .register_type::<UIDropdown>()
            .register_type::<UIRect>()
            .register_type::<UITextAlign>();

        app.add_systems(Update, ui_render_system);
    }
}
