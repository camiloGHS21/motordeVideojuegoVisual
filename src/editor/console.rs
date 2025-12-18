use bevy::prelude::*;
use bevy_egui::egui;

#[derive(Resource, Default)]
pub struct ConsoleLogs {
    pub lines: Vec<(String, LogType)>,
}

impl ConsoleLogs {
    pub fn add(&mut self, log_type: LogType, message: String) {
        self.lines.push((message, log_type));
    }
}

#[derive(Clone, Copy)]
pub enum LogType {
    Info,
    Warn,
    Error,
}

#[derive(Resource)]
pub struct ConsoleState {
    pub show_info: bool,
    pub show_warn: bool,
    pub show_error: bool,
    pub auto_scroll: bool,
}

impl Default for ConsoleState {
    fn default() -> Self {
        Self {
            show_info: true,
            show_warn: true,
            show_error: true,
            auto_scroll: true,
        }
    }
}

pub fn console_ui(ui: &mut egui::Ui, logs: &ConsoleLogs, state: &mut ConsoleState) {
    ui.add_space(4.0);

    // Toolbar
    ui.horizontal(|ui| {
        ui.heading("Consola");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("🗑 Clear").clicked() {
                // TODO: specific event to clear logs? For now we can't mutate logs here directly
                // without changing the system signature. We'll handle this in the next step.
            }
            ui.toggle_value(&mut state.auto_scroll, "⬇ Auto-scroll");
            ui.separator();
            ui.toggle_value(&mut state.show_error, "🚫 Error");
            ui.toggle_value(&mut state.show_warn, "⚠ Warn");
            ui.toggle_value(&mut state.show_info, "ℹ Info");
        });
    });
    ui.separator();

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .stick_to_bottom(state.auto_scroll)
        .show(ui, |ui| {
            for (line, log_type) in &logs.lines {
                let show = match log_type {
                    LogType::Info => state.show_info,
                    LogType::Warn => state.show_warn,
                    LogType::Error => state.show_error,
                };

                if show {
                    let color = match log_type {
                        LogType::Info => egui::Color32::WHITE,
                        LogType::Warn => egui::Color32::YELLOW,
                        LogType::Error => egui::Color32::RED,
                    };
                    ui.colored_label(color, line);
                }
            }
            if logs.lines.is_empty() {
                ui.label(egui::RichText::new("No logs yet...").color(egui::Color32::GRAY));
            }
        });
}

// System to capture logs (Placeholder for now, we can hook into `log` crate later)
// For now we will just use it to display manual entries
pub fn log_system(_logs: ResMut<ConsoleLogs>) {
    // This is where we would drain a channel if we had a log capture setup
}
