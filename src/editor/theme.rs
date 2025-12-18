use bevy_egui::egui::{
    self, Color32, FontData, FontDefinitions, FontFamily, Rounding, Stroke, Visuals,
};

pub fn configure_theme(ctx: &egui::Context) {
    // Configure fonts with emoji support
    configure_fonts(ctx);

    let mut visuals = Visuals::dark();

    // Launcher Theme
    let bg_dark = Color32::from_rgb(10, 10, 12); // Main background
    let bg_panel = Color32::from_rgb(18, 20, 24); // Panel background
    let bg_input = Color32::from_rgb(28, 32, 38); // Input fields
    let border = Color32::from_rgb(35, 38, 45); // Borders
    let accent = Color32::from_rgb(79, 128, 248); // Unity Blue (Keep for selection)
    let text_primary = Color32::from_rgb(240, 240, 240);

    visuals.window_fill = bg_dark;
    visuals.panel_fill = bg_panel;
    visuals.override_text_color = Some(text_primary);

    // Interaction colors
    visuals.widgets.noninteractive.bg_fill = bg_panel;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, border);
    visuals.widgets.noninteractive.rounding = Rounding::same(2.0);

    // Inactive widgets
    visuals.widgets.inactive.bg_fill = bg_input;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, Color32::from_gray(160));
    visuals.widgets.inactive.rounding = Rounding::same(2.0);

    // Hovered widgets
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(65, 65, 65);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, border);
    visuals.widgets.hovered.rounding = Rounding::same(2.0);

    // Active widgets
    visuals.widgets.active.bg_fill = accent;
    visuals.widgets.active.bg_stroke = Stroke::NONE;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.widgets.active.rounding = Rounding::same(2.0);

    visuals.selection.bg_fill = accent;
    visuals.selection.stroke = Stroke::new(1.0, accent);

    ctx.set_visuals(visuals);

    // Spacing and other style tweaks
    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(4.0, 4.0); // Tighter spacing
    style.spacing.window_margin = egui::Margin::same(4.0);
    style.spacing.button_padding = egui::vec2(6.0, 2.0);
    style.visuals.window_rounding = Rounding::same(2.0);
    style.visuals.popup_shadow = egui::epaint::Shadow::default();

    ctx.set_style(style);
}

fn configure_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    // Add Segoe UI Emoji font (Windows) or fallback
    // Try to load system emoji font
    #[cfg(target_os = "windows")]
    {
        if let Ok(font_data) = std::fs::read("C:/Windows/Fonts/seguiemj.ttf") {
            fonts
                .font_data
                .insert("emoji".to_owned(), FontData::from_owned(font_data));

            // Add emoji font as fallback for all font families
            fonts
                .families
                .get_mut(&FontFamily::Proportional)
                .unwrap()
                .push("emoji".to_owned());
            fonts
                .families
                .get_mut(&FontFamily::Monospace)
                .unwrap()
                .push("emoji".to_owned());
        }
    }

    ctx.set_fonts(fonts);
}
