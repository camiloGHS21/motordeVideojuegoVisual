use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Resource, Default)]
pub struct TemplateManager {
    pub templates_dir: PathBuf,
    pub available_templates: Vec<TemplateInfo>,
    pub selected_template: Option<String>,
    pub is_downloading: bool,
    pub download_progress: f32,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct TemplateInfo {
    pub name: String,
    pub platform: String,
    pub version: String,
    pub local_path: Option<PathBuf>,
}

pub struct SelectedTemplate {
    pub name: String,
    pub path: PathBuf,
}

impl TemplateManager {
    pub fn new() -> Self {
        Self {
            templates_dir: PathBuf::from("templates"),
            ..default()
        }
    }

    pub fn refresh_local_templates(&mut self) {
        if !self.templates_dir.exists() {
            std::fs::create_dir_all(&self.templates_dir).ok();
        }

        self.available_templates.clear();

        // Check for common platform binaries/templates
        let platforms = ["windows", "linux", "web", "android"];
        for platform in platforms {
            let path = self.templates_dir.join(format!("{}-runtime", platform));
            if path.exists() {
                // For web, check for .wasm files specifically
                let is_valid = if platform == "web" {
                    // Web templates need at least one .wasm file
                    std::fs::read_dir(&path)
                        .map(|entries| {
                            entries.filter_map(|e| e.ok()).any(|e| {
                                e.path()
                                    .extension()
                                    .map(|ext| ext == "wasm")
                                    .unwrap_or(false)
                            })
                        })
                        .unwrap_or(false)
                } else {
                    // Native platforms just need the directory to exist (with executable)
                    true
                };

                if is_valid {
                    self.available_templates.push(TemplateInfo {
                        name: format!("Local {} Template", platform),
                        platform: platform.to_string(),
                        version: "local".to_string(),
                        local_path: Some(path),
                    });
                }
            }
        }
    }

    pub fn get_template_path(&self, platform: &str) -> Option<PathBuf> {
        self.available_templates
            .iter()
            .find(|t| t.platform == platform)
            .and_then(|t| t.local_path.clone())
    }

    pub fn get_selected_template(
        &self,
        platform: super::export::ExportPlatform,
    ) -> Option<SelectedTemplate> {
        let platform_str = platform.as_str().to_lowercase();

        // Find by selected name first
        if let Some(selected_name) = &self.selected_template {
            if let Some(template) = self
                .available_templates
                .iter()
                .find(|t| &t.name == selected_name && t.platform == platform_str)
            {
                if let Some(path) = &template.local_path {
                    return Some(SelectedTemplate {
                        name: template.name.clone(),
                        path: path.clone(),
                    });
                }
            }
        }

        // Fallback to first available for platform
        self.available_templates
            .iter()
            .find(|t| t.platform == platform_str)
            .and_then(|t| {
                t.local_path.as_ref().map(|path| SelectedTemplate {
                    name: t.name.clone(),
                    path: path.clone(),
                })
            })
    }

    pub fn ui(&mut self, ui: &mut bevy_egui::egui::Ui, platform: super::export::ExportPlatform) {
        let platform_str = platform.as_str().to_lowercase();

        ui.horizontal(|ui| {
            ui.label(format!("Target Platform: {}", platform.as_str()));
            if ui.button("🔄 Refresh").clicked() {
                self.refresh_local_templates();
            }
        });

        let filtered: Vec<_> = self
            .available_templates
            .iter()
            .filter(|t| t.platform == platform_str)
            .collect();

        if filtered.is_empty() {
            ui.label(
                bevy_egui::egui::RichText::new("No templates found for this platform.")
                    .color(bevy_egui::egui::Color32::YELLOW),
            );

            let template_path = self.templates_dir.join(format!("{}-runtime", platform_str));

            // Platform-specific instructions
            match platform {
                super::export::ExportPlatform::Web => {
                    ui.label(format!("Place compiled WASM files in: {:?}", template_path));
                    ui.label(
                        bevy_egui::egui::RichText::new(
                            "Required: .wasm and .js files from wasm-bindgen",
                        )
                        .size(11.0)
                        .color(bevy_egui::egui::Color32::GRAY),
                    );
                }
                _ => {
                    ui.label(format!(
                        "Place a pre-compiled binary in: {:?}",
                        template_path
                    ));
                }
            }
        } else {
            for template in filtered {
                let is_selected = self.selected_template.as_ref() == Some(&template.name);
                if ui.selectable_label(is_selected, &template.name).clicked() {
                    self.selected_template = Some(template.name.clone());
                }
            }
        }
    }
}
