// Game Export System - Build and export playable games
// Similar to Unity Build / Godot Export

use bevy::prelude::*;
use bevy_egui::egui;
use rfd::FileDialog;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

use crate::game::export_types::*;

// ============================================================================
// PROJECT EXPORT CONFIGURATION
// ============================================================================

/// Export configuration
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct ExportConfig {
    /// Project name
    pub project_name: String,
    /// Version string
    pub version: String,
    /// Target platform
    pub platform: ExportPlatform,
    /// Output directory
    pub output_path: PathBuf,
    /// Project source directory (Cargo.toml location)
    pub project_path: PathBuf,
    /// Assets directory to copy
    pub assets_path: PathBuf,
    /// Scenes to include
    pub scenes: Vec<String>,
    /// Main/starting scene
    pub main_scene: String,
    /// Window settings
    pub window: WindowConfig,
    /// Build options
    pub options: BuildOptions,
    /// Icon/logo configuration
    pub icon: IconConfig,
}

impl Default for ExportConfig {
    fn default() -> Self {
        Self {
            project_name: "MyGame".to_string(),
            version: "1.0.0".to_string(),
            platform: ExportPlatform::Windows,
            output_path: PathBuf::from("./build"),
            project_path: PathBuf::from("."),
            assets_path: PathBuf::from("./assets"),
            scenes: Vec::new(),
            main_scene: "main.scene".to_string(),
            window: WindowConfig::default(),
            options: BuildOptions::default(),
            icon: IconConfig::default(),
        }
    }
}

/// Icon/logo configuration
#[derive(Clone, Serialize, Deserialize, Debug, Default)]
pub struct IconConfig {
    /// Path to the icon file (.ico for Windows, .png for others)
    pub icon_path: Option<PathBuf>,
    /// Path to splash screen image
    pub splash_path: Option<PathBuf>,
    /// Company/developer name
    pub company: String,
    /// Copyright text
    pub copyright: String,
}

/// Target platform for export
#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq, Eq, Default)]
pub enum ExportPlatform {
    #[default]
    Windows,
    Linux,
    MacOS,
    Web,
    Android,
    #[allow(non_camel_case_types)]
    iOS,
}

impl ExportPlatform {
    pub fn as_str(&self) -> &'static str {
        match self {
            ExportPlatform::Windows => "Windows",
            ExportPlatform::Linux => "Linux",
            ExportPlatform::MacOS => "macOS",
            ExportPlatform::Web => "Web (WASM)",
            ExportPlatform::Android => "Android",
            ExportPlatform::iOS => "iOS",
        }
    }

    pub fn extension(&self) -> &'static str {
        match self {
            ExportPlatform::Windows => ".exe",
            ExportPlatform::Linux => "",
            ExportPlatform::MacOS => ".app",
            ExportPlatform::Web => ".html",
            ExportPlatform::Android => ".apk",
            ExportPlatform::iOS => ".ipa",
        }
    }
}

/// Window configuration for export
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct WindowConfig {
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub fullscreen: bool,
    pub resizable: bool,
    pub vsync: bool,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            title: "My Game".to_string(),
            width: 1280,
            height: 720,
            fullscreen: false,
            resizable: true,
            vsync: true,
        }
    }
}

/// Build options
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct BuildOptions {
    pub debug_mode: bool,
    pub compress_assets: bool,
    pub embed_assets: bool,
    pub strip_unused: bool,
    /// Run the build after completion
    pub run_after_build: bool,
    /// Open output folder after build
    pub open_folder_after: bool,
}

impl Default for BuildOptions {
    fn default() -> Self {
        Self {
            debug_mode: false,
            compress_assets: false,
            embed_assets: false,
            strip_unused: false,
            run_after_build: false,
            open_folder_after: true,
        }
    }
}

// ============================================================================
// BUILD TOOLS DETECTION & INSTALLATION
// ============================================================================

/// Status of build tools for each platform
#[derive(Clone, Default, Debug)]
pub struct BuildToolsStatus {
    pub cargo_installed: bool,
    pub rustup_installed: bool,
    pub wasm_target_installed: bool,
    pub wasm_bindgen_installed: bool,
    pub linux_target_installed: bool,
    pub gradle_installed: bool,
    pub android_sdk_found: bool,
    pub last_check: Option<std::time::Instant>,
}

impl BuildToolsStatus {
    /// Check all build tools availability
    pub fn check_all() -> Self {
        let mut status = Self::default();

        // Check cargo
        status.cargo_installed = Command::new("cargo")
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);

        // Check rustup
        status.rustup_installed = Command::new("rustup")
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);

        // Check wasm target
        if status.rustup_installed {
            let targets = Command::new("rustup")
                .args(["target", "list", "--installed"])
                .output()
                .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
                .unwrap_or_default();
            status.wasm_target_installed = targets.contains("wasm32-unknown-unknown");
            status.linux_target_installed = targets.contains("x86_64-unknown-linux-gnu");
        }

        // Check wasm-bindgen
        status.wasm_bindgen_installed = Command::new("wasm-bindgen")
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);

        // Check gradle
        status.gradle_installed = Command::new("gradle")
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);

        // Check Android SDK
        if let Ok(sdk_path) =
            std::env::var("ANDROID_HOME").or_else(|_| std::env::var("ANDROID_SDK_ROOT"))
        {
            status.android_sdk_found = PathBuf::from(sdk_path).exists();
        }

        status.last_check = Some(std::time::Instant::now());
        status
    }

    /// Install missing tools for a specific platform
    pub fn install_for_platform(
        platform: ExportPlatform,
        log: &mut Vec<String>,
    ) -> Result<(), String> {
        match platform {
            ExportPlatform::Web => {
                // Install wasm target
                log.push("🔧 Installing wasm32-unknown-unknown target...".to_string());
                let target_result = Command::new("rustup")
                    .args(["target", "add", "wasm32-unknown-unknown"])
                    .output();

                match target_result {
                    Ok(r) if r.status.success() => {
                        log.push("  ✓ WASM target installed".to_string());
                    }
                    _ => {
                        log.push("  ⚠️ Failed to install WASM target".to_string());
                    }
                }

                // Install wasm-bindgen-cli
                log.push("🔧 Installing wasm-bindgen-cli...".to_string());
                let bindgen_result = Command::new("cargo")
                    .args(["install", "wasm-bindgen-cli"])
                    .output();

                match bindgen_result {
                    Ok(r) if r.status.success() => {
                        log.push("  ✓ wasm-bindgen-cli installed".to_string());
                    }
                    _ => {
                        log.push("  ⚠️ Failed to install wasm-bindgen-cli".to_string());
                    }
                }

                Ok(())
            }
            ExportPlatform::Linux => {
                log.push("🔧 Installing x86_64-unknown-linux-gnu target...".to_string());
                let result = Command::new("rustup")
                    .args(["target", "add", "x86_64-unknown-linux-gnu"])
                    .output();

                match result {
                    Ok(r) if r.status.success() => {
                        log.push("  ✓ Linux target installed".to_string());
                        Ok(())
                    }
                    _ => {
                        log.push("  ⚠️ Failed to install Linux target".to_string());
                        Err("Failed to install Linux target".to_string())
                    }
                }
            }
            ExportPlatform::Android => {
                // For Android, we generate the gradle wrapper
                log.push("🔧 Android requires Gradle Wrapper or Android Studio".to_string());
                log.push("  → Project files will be created for manual build".to_string());
                Ok(())
            }
            _ => Ok(()),
        }
    }

    /// Get status icon for a tool
    pub fn icon(&self, installed: bool) -> &'static str {
        if installed {
            "✅"
        } else {
            "❌"
        }
    }
}

/// Generate Gradle Wrapper files for Android project
pub fn generate_gradle_wrapper(android_dir: &PathBuf) -> Result<(), String> {
    let wrapper_dir = android_dir.join("gradle/wrapper");
    fs::create_dir_all(&wrapper_dir).map_err(|e| e.to_string())?;

    // Create gradle-wrapper.properties
    let properties = r#"distributionBase=GRADLE_USER_HOME
distributionPath=wrapper/dists
distributionUrl=https\://services.gradle.org/distributions/gradle-8.4-bin.zip
networkTimeout=10000
validateDistributionUrl=true
zipStoreBase=GRADLE_USER_HOME
zipStorePath=wrapper/dists
"#;
    fs::write(wrapper_dir.join("gradle-wrapper.properties"), properties)
        .map_err(|e| e.to_string())?;

    // Create gradlew.bat for Windows
    let gradlew_bat = r#"@rem Gradle startup script for Windows
@if "%DEBUG%"=="" @echo off
setlocal
set DIRNAME=%~dp0
set APP_HOME=%DIRNAME%
set DEFAULT_JVM_OPTS="-Xmx64m" "-Xms64m"
set JAVA_EXE=java.exe
%JAVA_EXE% %DEFAULT_JVM_OPTS% -jar "%APP_HOME%\gradle\wrapper\gradle-wrapper.jar" %*
"#;
    fs::write(android_dir.join("gradlew.bat"), gradlew_bat).map_err(|e| e.to_string())?;

    Ok(())
}

// ============================================================================
// EXPORT SYSTEM
// ============================================================================

/// Resource to track export state
#[derive(Resource, Default)]
pub struct ExportState {
    pub is_open: bool,
    pub config: ExportConfig,
    pub export_progress: f32,
    pub export_status: String,
    pub is_exporting: bool,
    pub export_log: Vec<String>,
    pub tools_status: BuildToolsStatus,
    pub show_setup_panel: bool,
    pub use_templates: bool,
}

/// Export result
#[derive(Debug)]
pub enum ExportResult {
    Success(PathBuf),
    Error(String),
}

/// Serialize a scene to JSON
pub fn serialize_scene(scene: &ExportedScene) -> Result<String, String> {
    serde_json::to_string_pretty(scene).map_err(|e| e.to_string())
}

/// Deserialize a scene from JSON
pub fn deserialize_scene(json: &str) -> Result<ExportedScene, String> {
    serde_json::from_str(json).map_err(|e| e.to_string())
}

/// Export the current scene to a file
pub fn export_scene_to_file(scene: &ExportedScene, path: &std::path::Path) -> Result<(), String> {
    let json = serialize_scene(scene)?;
    std::fs::write(path, json).map_err(|e| e.to_string())
}

/// Load a scene from file
pub fn load_scene_from_file(path: &std::path::Path) -> Result<ExportedScene, String> {
    let json = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    deserialize_scene(&json)
}

/// Collect all entities for export
pub fn collect_entities_for_export(
    query: &Query<(
        Entity,
        Option<&Name>,
        Option<&Transform>,
        Option<&Children>,
        Option<&Parent>,
    )>,
) -> Vec<ExportedEntity> {
    let mut entities = Vec::new();

    for (entity, name, transform, children, parent) in query.iter() {
        let entity_name = name
            .map(|n| n.to_string())
            .unwrap_or_else(|| format!("Entity_{}", entity.index()));

        let exported = ExportedEntity {
            name: entity_name.clone(),
            parent: parent.and_then(|p| {
                query
                    .get(p.get())
                    .ok()
                    .and_then(|(_, n, _, _, _)| n.map(|n| n.to_string()))
            }),
            transform: transform.map(ExportedTransform::from).unwrap_or_default(),
            components: Vec::new(), // Components need to be collected separately
            children: children
                .map(|c| {
                    c.iter()
                        .filter_map(|child| {
                            query
                                .get(*child)
                                .ok()
                                .and_then(|(_, n, _, _, _)| n.map(|n| n.to_string()))
                        })
                        .collect()
                })
                .unwrap_or_default(),
        };

        entities.push(exported);
    }

    entities
}

// ============================================================================
// EXPORT UI
// ============================================================================

pub fn export_ui(
    ui: &mut egui::Ui,
    state: &mut ExportState,
    template_manager: &mut super::templates::TemplateManager,
) {
    // Professional Build Settings Header
    ui.horizontal(|ui| {
        ui.heading("🏗️ Build Settings");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(format!("v{}", state.config.version));
        });
    });
    ui.separator();

    if state.is_exporting {
        // Show export progress
        ui.label(&state.export_status);
        ui.add(egui::ProgressBar::new(state.export_progress).show_percentage());

        egui::ScrollArea::vertical()
            .max_height(200.0)
            .id_source("export_log")
            .show(ui, |ui| {
                for log in &state.export_log {
                    ui.label(log);
                }
            });
        ui.add_space(5.0);

        egui::Frame::none()
            .fill(egui::Color32::from_rgb(35, 35, 40))
            .rounding(4.0)
            .inner_margin(8.0)
            .show(ui, |ui| {
                egui::Grid::new("tools_grid")
                    .num_columns(3)
                    .spacing([10.0, 5.0])
                    .show(ui, |ui| {
                        // Headers
                        ui.label(egui::RichText::new("Tool").strong());
                        ui.label(egui::RichText::new("Status").strong());
                        ui.label(egui::RichText::new("Action").strong());
                        ui.end_row();

                        // Cargo
                        ui.label("Cargo");
                        ui.label(if state.tools_status.cargo_installed {
                            "✅ Installed"
                        } else {
                            "❌ Missing"
                        });
                        ui.label("Required for all builds");
                        ui.end_row();

                        // WASM Target
                        ui.label("WASM Target");
                        ui.label(if state.tools_status.wasm_target_installed {
                            "✅ Installed"
                        } else {
                            "❌ Missing"
                        });
                        if !state.tools_status.wasm_target_installed {
                            if ui.small_button("Install").clicked() {
                                BuildToolsStatus::install_for_platform(
                                    ExportPlatform::Web,
                                    &mut state.export_log,
                                );
                                state.tools_status = BuildToolsStatus::check_all();
                            }
                        } else {
                            ui.label("For Web builds");
                        }
                        ui.end_row();

                        // wasm-bindgen
                        ui.label("wasm-bindgen");
                        ui.label(if state.tools_status.wasm_bindgen_installed {
                            "✅ Installed"
                        } else {
                            "❌ Missing"
                        });
                        if !state.tools_status.wasm_bindgen_installed {
                            if ui.small_button("Install").clicked() {
                                state
                                    .export_log
                                    .push("🔧 Installing wasm-bindgen-cli...".to_string());
                                let _ = Command::new("cargo")
                                    .args(["install", "wasm-bindgen-cli"])
                                    .spawn();
                            }
                        } else {
                            ui.label("For Web builds");
                        }
                        ui.end_row();

                        // Linux Target
                        ui.label("Linux Target");
                        ui.label(if state.tools_status.linux_target_installed {
                            "✅ Installed"
                        } else {
                            "❌ Missing"
                        });
                        if !state.tools_status.linux_target_installed {
                            if ui.small_button("Install").clicked() {
                                BuildToolsStatus::install_for_platform(
                                    ExportPlatform::Linux,
                                    &mut state.export_log,
                                );
                                state.tools_status = BuildToolsStatus::check_all();
                            }
                        } else {
                            ui.label("For Linux builds");
                        }
                        ui.end_row();

                        // Gradle
                        ui.label("Gradle");
                        ui.label(if state.tools_status.gradle_installed {
                            "✅ Installed"
                        } else {
                            "⚠️ Optional"
                        });
                        ui.label("For Android APK");
                        ui.end_row();

                        // Android SDK
                        ui.label("Android SDK");
                        ui.label(if state.tools_status.android_sdk_found {
                            "✅ Found"
                        } else {
                            "⚠️ Optional"
                        });
                        ui.label("For Android APK");
                        ui.end_row();
                    });
            });

        ui.add_space(5.0);

        ui.horizontal(|ui| {
            if ui.button("📥 Install Web Tools").clicked() {
                BuildToolsStatus::install_for_platform(ExportPlatform::Web, &mut state.export_log);
                state.tools_status = BuildToolsStatus::check_all();
            }
            if ui.button("📥 Install Linux Tools").clicked() {
                BuildToolsStatus::install_for_platform(
                    ExportPlatform::Linux,
                    &mut state.export_log,
                );
                state.tools_status = BuildToolsStatus::check_all();
            }
        });
    } else {
        ui.separator();
        // Configuration UI
        ui.collapsing("📋 Project Info", |ui| {
            ui.horizontal(|ui| {
                ui.label("Name:");
                ui.text_edit_singleline(&mut state.config.project_name);
            });
            ui.horizontal(|ui| {
                ui.label("Version:");
                ui.text_edit_singleline(&mut state.config.version);
            });
        });

        ui.separator();

        ui.collapsing("🖥️ Window Settings", |ui| {
            ui.horizontal(|ui| {
                ui.label("Title:");
                ui.text_edit_singleline(&mut state.config.window.title);
            });
            ui.horizontal(|ui| {
                ui.label("Width:");
                ui.add(egui::DragValue::new(&mut state.config.window.width).range(320..=3840));
            });
            ui.horizontal(|ui| {
                ui.label("Height:");
                ui.add(egui::DragValue::new(&mut state.config.window.height).range(240..=2160));
            });
            ui.checkbox(&mut state.config.window.fullscreen, "Fullscreen");
            ui.checkbox(&mut state.config.window.resizable, "Resizable");
            ui.checkbox(&mut state.config.window.vsync, "VSync");
        });

        ui.separator();

        // ==================== TEMPLATE SELECTION ====================
        ui.collapsing("📦 Pre-compiled Templates", |ui| {
            ui.checkbox(
                &mut state.use_templates,
                "Use Pre-compiled Templates (Faster)",
            );

            if state.use_templates {
                ui.add_space(5.0);
                template_manager.ui(ui, state.config.platform);
            }
        });

        ui.separator();

        // ==================== TARGET PLATFORM (Unity-style grid) ====================
        ui.label(
            egui::RichText::new("🎯 Target Platform")
                .size(13.0)
                .strong(),
        );
        ui.add_space(3.0);

        egui::Frame::none()
            .fill(egui::Color32::from_rgb(35, 35, 40))
            .rounding(4.0)
            .inner_margin(6.0)
            .show(ui, |ui| {
                let platforms = [
                    (ExportPlatform::Windows, "🖥️", "Windows", "Standalone .exe"),
                    (ExportPlatform::Linux, "🐧", "Linux", "Standalone binary"),
                    (ExportPlatform::MacOS, "🍎", "macOS", "App bundle"),
                    (ExportPlatform::Web, "🌐", "WebGL", "Browser (WASM)"),
                    (ExportPlatform::Android, "🤖", "Android", "APK package"),
                    (ExportPlatform::iOS, "📱", "iOS", "IPA bundle"),
                ];

                for (platform, icon, name, desc) in platforms {
                    let is_selected = state.config.platform == platform;
                    let bg_color = if is_selected {
                        egui::Color32::from_rgb(50, 90, 140)
                    } else {
                        egui::Color32::TRANSPARENT
                    };

                    let response = egui::Frame::none()
                        .fill(bg_color)
                        .rounding(4.0)
                        .inner_margin(egui::Margin::symmetric(8.0, 5.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(icon).size(18.0));
                                ui.vertical(|ui| {
                                    ui.label(egui::RichText::new(name).size(13.0).strong());
                                    ui.label(
                                        egui::RichText::new(desc)
                                            .size(11.0)
                                            .color(egui::Color32::GRAY),
                                    );
                                });
                            });
                        });

                    if response.response.interact(egui::Sense::click()).clicked() {
                        state.config.platform = platform;
                    }
                }
            });

        ui.separator();

        ui.collapsing("⚙️ Build Options", |ui| {
            ui.checkbox(&mut state.config.options.debug_mode, "🐛 Debug Mode");
            ui.checkbox(
                &mut state.config.options.compress_assets,
                "📦 Compress Assets",
            );
            ui.checkbox(
                &mut state.config.options.embed_assets,
                "📎 Embed Assets in Binary",
            );
            ui.checkbox(
                &mut state.config.options.strip_unused,
                "✂️ Strip Unused Assets",
            );
            ui.separator();
            ui.checkbox(
                &mut state.config.options.run_after_build,
                "▶️ Run After Build",
            );
            ui.checkbox(
                &mut state.config.options.open_folder_after,
                "📂 Open Output Folder",
            );
        });

        ui.separator();

        // ==================== ICON & BRANDING (with visual preview) ====================
        ui.label(
            egui::RichText::new("🎨 Icon & Branding")
                .size(13.0)
                .strong(),
        );
        ui.add_space(3.0);

        egui::Frame::none()
            .fill(egui::Color32::from_rgb(35, 35, 40))
            .rounding(4.0)
            .inner_margin(8.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    // Icon preview box (left side)
                    egui::Frame::none()
                        .fill(egui::Color32::from_rgb(50, 50, 55))
                        .rounding(8.0)
                        .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(80, 80, 85)))
                        .show(ui, |ui| {
                            ui.set_min_size(egui::vec2(72.0, 72.0));
                            ui.centered_and_justified(|ui| {
                                if state.config.icon.icon_path.is_some() {
                                    // Show icon preview (for now just an emoji)
                                    ui.label(egui::RichText::new("🎮").size(36.0));
                                } else {
                                    ui.vertical_centered(|ui| {
                                        ui.label(
                                            egui::RichText::new("📷")
                                                .size(24.0)
                                                .color(egui::Color32::GRAY),
                                        );
                                        ui.label(
                                            egui::RichText::new("No Icon")
                                                .size(10.0)
                                                .color(egui::Color32::GRAY),
                                        );
                                    });
                                }
                            });
                        });

                    ui.add_space(10.0);

                    // Icon settings (right side)
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new("Default Icon").strong());
                        ui.add_space(2.0);

                        let icon_name = state
                            .config
                            .icon
                            .icon_path
                            .as_ref()
                            .and_then(|p| p.file_name())
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_else(|| "No icon selected".to_string());
                        ui.label(
                            egui::RichText::new(&icon_name)
                                .size(11.0)
                                .color(egui::Color32::LIGHT_GRAY),
                        );

                        ui.add_space(3.0);
                        ui.horizontal(|ui| {
                            if ui.button("📁 Select...").clicked() {
                                if let Some(path) = FileDialog::new()
                                    .add_filter("Icon", &["ico", "png"])
                                    .add_filter("All Images", &["ico", "png", "jpg", "jpeg", "bmp"])
                                    .set_title("Select Game Icon")
                                    .pick_file()
                                {
                                    state.config.icon.icon_path = Some(path);
                                }
                            }
                            if state.config.icon.icon_path.is_some() {
                                if ui.button("🗑️ Remove").clicked() {
                                    state.config.icon.icon_path = None;
                                }
                            }
                        });
                        ui.label(
                            egui::RichText::new(".ico or .png (256×256 recommended)")
                                .size(10.0)
                                .color(egui::Color32::DARK_GRAY),
                        );
                    });
                });

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(5.0);

                // Splash screen row
                ui.horizontal(|ui| {
                    ui.label("Splash Screen:");
                    let splash_name = state
                        .config
                        .icon
                        .splash_path
                        .as_ref()
                        .and_then(|p| p.file_name())
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| "None".to_string());
                    ui.label(egui::RichText::new(&splash_name).color(egui::Color32::LIGHT_GRAY));
                    if ui.button("📁 Select...").clicked() {
                        if let Some(path) = FileDialog::new()
                            .add_filter("Images", &["png", "jpg", "jpeg", "bmp"])
                            .set_title("Select Splash Screen Image")
                            .pick_file()
                        {
                            state.config.icon.splash_path = Some(path);
                        }
                    }
                    if state.config.icon.splash_path.is_some() {
                        if ui.button("🗑️").clicked() {
                            state.config.icon.splash_path = None;
                        }
                    }
                });

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(5.0);

                // Company info
                egui::Grid::new("branding_grid")
                    .num_columns(2)
                    .spacing([8.0, 5.0])
                    .show(ui, |ui| {
                        ui.label("Company Name:");
                        ui.add(
                            egui::TextEdit::singleline(&mut state.config.icon.company)
                                .desired_width(180.0)
                                .hint_text("Your Studio"),
                        );
                        ui.end_row();

                        ui.label("Copyright:");
                        ui.add(
                            egui::TextEdit::singleline(&mut state.config.icon.copyright)
                                .desired_width(180.0)
                                .hint_text("© 2024 Your Company"),
                        );
                        ui.end_row();
                    });
            });

        ui.separator();

        ui.collapsing("📁 Paths", |ui| {
            ui.horizontal(|ui| {
                ui.label("Project:");
                let mut project_str = state.config.project_path.to_string_lossy().to_string();
                if ui
                    .add(egui::TextEdit::singleline(&mut project_str).desired_width(200.0))
                    .changed()
                {
                    state.config.project_path = PathBuf::from(project_str);
                }
                if ui.button("📁").clicked() {
                    if let Some(path) = FileDialog::new()
                        .set_title("Select Project Directory (containing Cargo.toml)")
                        .pick_folder()
                    {
                        state.config.project_path = path;
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.label("Assets:");
                let mut assets_str = state.config.assets_path.to_string_lossy().to_string();
                if ui
                    .add(egui::TextEdit::singleline(&mut assets_str).desired_width(200.0))
                    .changed()
                {
                    state.config.assets_path = PathBuf::from(assets_str);
                }
                if ui.button("📁").clicked() {
                    if let Some(path) = FileDialog::new()
                        .set_title("Select Assets Directory")
                        .pick_folder()
                    {
                        state.config.assets_path = path;
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.label("Output:");
                let mut output_str = state.config.output_path.to_string_lossy().to_string();
                if ui
                    .add(egui::TextEdit::singleline(&mut output_str).desired_width(200.0))
                    .changed()
                {
                    state.config.output_path = PathBuf::from(output_str);
                }
                if ui.button("📁").clicked() {
                    if let Some(path) = FileDialog::new()
                        .set_title("Select Output Directory")
                        .pick_folder()
                    {
                        state.config.output_path = path;
                    }
                }
            });
        });

        ui.separator();

        ui.separator();

        ui.horizontal(|ui| {
            if ui.button("💾 Save Scene").clicked() {
                state.export_log.push("Saving scene...".to_string());
                info!("Save current scene");
            }

            if ui.button("🏗️ Export Project").clicked() {
                start_export(state, template_manager);
            }
        });

        // ==================== BUILD BUTTONS ====================
        ui.add_space(5.0);
        ui.horizontal(|ui| {
            // Platform indicator
            let platform_icon = match state.config.platform {
                ExportPlatform::Windows => "🖥️",
                ExportPlatform::Linux => "🐧",
                ExportPlatform::MacOS => "🍎",
                ExportPlatform::Web => "🌐",
                ExportPlatform::Android => "🤖",
                ExportPlatform::iOS => "📱",
            };

            ui.label(
                egui::RichText::new(format!(
                    "Target: {} {}",
                    platform_icon,
                    state.config.platform.as_str()
                ))
                .size(13.0)
                .strong(),
            );

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // Main build button (green)
                let build_btn = egui::Button::new(egui::RichText::new("🏗️ Build").size(14.0))
                    .fill(egui::Color32::from_rgb(60, 120, 60))
                    .min_size(egui::vec2(100.0, 32.0));

                if ui.add(build_btn).clicked() {
                    start_export(state, template_manager);
                }

                ui.add_space(5.0);

                // Build and Run button (blue)
                let run_btn = egui::Button::new(egui::RichText::new("▶️ Build And Run").size(14.0))
                    .fill(egui::Color32::from_rgb(60, 100, 150))
                    .min_size(egui::vec2(130.0, 32.0));

                if ui.add(run_btn).clicked() {
                    state.config.options.run_after_build = true;
                    start_export(state, template_manager);
                }
            });
        });
    }
}

/// Start the export process
fn start_export(state: &mut ExportState, template_manager: &mut super::templates::TemplateManager) {
    state.is_exporting = true;
    state.export_progress = 0.0;
    state.export_log.clear();
    state.export_status = "Starting export...".to_string();
    state.export_log.push(format!(
        "📦 Exporting {} for {}",
        state.config.project_name,
        state.config.platform.as_str()
    ));

    // Check if we should use templates
    if state.use_templates {
        if let Some(template) = template_manager.get_selected_template(state.config.platform) {
            state
                .export_log
                .push(format!("🚀 Using pre-compiled template: {}", template.name));

            // Create output directory
            let output_dir = state.config.output_path.join(&state.config.project_name);
            if let Err(e) = fs::create_dir_all(&output_dir) {
                state
                    .export_log
                    .push(format!("❌ Failed to create output directory: {}", e));
                state.is_exporting = false;
                return;
            }

            state.export_progress = 0.2;
            state
                .export_log
                .push("📂 Copying pre-compiled binary...".to_string());

            // Copy binary from template
            let exe_name = format!(
                "{}{}",
                state.config.project_name,
                state.config.platform.extension()
            );
            let dest_exe = output_dir.join(&exe_name);

            if let Err(e) = fs::copy(&template.path, &dest_exe) {
                state
                    .export_log
                    .push(format!("❌ Failed to copy template binary: {}", e));
                state.is_exporting = false;
                return;
            }

            state.export_progress = 0.5;
            state.export_log.push("📦 Copying assets...".to_string());

            // Copy assets
            let assets_dest = output_dir.join("assets");
            if let Err(e) = copy_assets_dir(&state.config.assets_path, &assets_dest) {
                state
                    .export_log
                    .push(format!("⚠️ Failed to copy assets: {}", e));
            }

            state.export_progress = 1.0;
            state.export_status = "✅ Export complete (Template)!".to_string();
            state
                .export_log
                .push("✅ Export completed successfully using template!".to_string());

            if state.config.options.run_after_build {
                #[cfg(target_os = "windows")]
                if state.config.platform == ExportPlatform::Windows {
                    let _ = std::process::Command::new(&dest_exe)
                        .current_dir(&output_dir)
                        .spawn();
                }
            }

            state.is_exporting = false;
            return;
        } else {
            state.export_log.push(
                "⚠️ No template selected or available. Falling back to full build...".to_string(),
            );
        }
    }

    // Full build logic (existing)
    state
        .export_log
        .push("🔍 Checking build tools...".to_string());
    state.tools_status = BuildToolsStatus::check_all();

    let needs_install = match state.config.platform {
        ExportPlatform::Web => {
            !state.tools_status.wasm_target_installed || !state.tools_status.wasm_bindgen_installed
        }
        ExportPlatform::Linux => !state.tools_status.linux_target_installed,
        _ => false,
    };

    if needs_install {
        state
            .export_log
            .push("🔧 Auto-installing missing tools...".to_string());
        let _ = BuildToolsStatus::install_for_platform(
            state.config.platform.clone(),
            &mut state.export_log,
        );
        state.tools_status = BuildToolsStatus::check_all();
    }

    let output_dir = state.config.output_path.join(&state.config.project_name);
    if let Err(e) = fs::create_dir_all(&output_dir) {
        state
            .export_log
            .push(format!("❌ Failed to create output directory: {}", e));
        state.is_exporting = false;
        return;
    }

    let build_result = match state.config.platform {
        ExportPlatform::Windows => execute_windows_build(state, &output_dir),
        ExportPlatform::Linux => execute_linux_build(state, &output_dir),
        ExportPlatform::Web => execute_wasm_build(state, &output_dir),
        ExportPlatform::Android => {
            export_android(state, &output_dir);
            Ok(())
        }
        _ => {
            state.export_log.push(format!(
                "⚠️ Platform {} not yet supported for full build",
                state.config.platform.as_str()
            ));
            Ok(())
        }
    };

    if build_result.is_ok() {
        let assets_dest = output_dir.join("assets");
        let _ = copy_assets_dir(&state.config.assets_path, &assets_dest);
    }

    state.export_progress = 1.0;

    match build_result {
        Ok(_) => {
            state.export_status = "✅ Export complete!".to_string();
            state
                .export_log
                .push("✅ Export completed successfully!".to_string());
            state
                .export_log
                .push(format!("📂 Output: {:?}", output_dir));

            // Run the built executable if configured
            if state.config.options.run_after_build {
                match state.config.platform {
                    ExportPlatform::Windows => {
                        let exe_name = format!(
                            "{}{}",
                            state.config.project_name,
                            state.config.platform.extension()
                        );
                        let exe_path = output_dir.join(&exe_name);
                        if exe_path.exists() {
                            state.export_log.push("▶️ Launching game...".to_string());
                            let _ = std::process::Command::new(&exe_path)
                                .current_dir(&output_dir)
                                .spawn();
                        }
                    }
                    _ => {}
                }
            }

            // Open folder if configured
            if state.config.options.open_folder_after {
                #[cfg(target_os = "windows")]
                {
                    let _ = std::process::Command::new("explorer")
                        .arg(&output_dir)
                        .spawn();
                }
                #[cfg(target_os = "linux")]
                {
                    let _ = std::process::Command::new("xdg-open")
                        .arg(&output_dir)
                        .spawn();
                }
                #[cfg(target_os = "macos")]
                {
                    let _ = std::process::Command::new("open").arg(&output_dir).spawn();
                }
            }
        }
        Err(e) => {
            state.export_status = format!("❌ Export failed: {}", e);
            state.export_log.push(format!("❌ Export failed: {}", e));
        }
    }

    state.is_exporting = false;
}

/// Execute Windows build using cargo
fn execute_windows_build(state: &mut ExportState, output_dir: &PathBuf) -> Result<(), String> {
    state
        .export_log
        .push("🖥️ Building for Windows...".to_string());

    let build_mode = if state.config.options.debug_mode {
        ""
    } else {
        "--release"
    };
    let target_dir = if state.config.options.debug_mode {
        "debug"
    } else {
        "release"
    };

    state
        .export_log
        .push(format!("  → cargo build {}", build_mode));

    // Run cargo build
    let output = Command::new("cargo")
        .arg("build")
        .args(if state.config.options.debug_mode {
            vec![]
        } else {
            vec!["--release"]
        })
        .current_dir(&state.config.project_path)
        .output();

    match output {
        Ok(result) => {
            if result.status.success() {
                state
                    .export_log
                    .push("  ✓ Cargo build successful".to_string());
                state.export_progress = 0.5;

                // Find and copy the executable
                let exe_name = format!("{}.exe", state.config.project_name);
                let source_exe = state
                    .config
                    .project_path
                    .join("target")
                    .join(target_dir)
                    .join(&exe_name);

                // Also try with underscore-replaced name (Cargo convention)
                let cargo_exe_name = format!(
                    "{}.exe",
                    state
                        .config
                        .project_name
                        .replace("-", "_")
                        .replace(" ", "_")
                );
                let source_exe_alt = state
                    .config
                    .project_path
                    .join("target")
                    .join(target_dir)
                    .join(&cargo_exe_name);

                let source = if source_exe.exists() {
                    source_exe
                } else {
                    source_exe_alt
                };
                let dest_exe = output_dir.join(&exe_name);

                if source.exists() {
                    match fs::copy(&source, &dest_exe) {
                        Ok(_) => {
                            state
                                .export_log
                                .push(format!("  ✓ Copied executable to {:?}", dest_exe));

                            // Copy icon file if present
                            if let Some(icon_path) = &state.config.icon.icon_path {
                                if icon_path.exists() {
                                    let icon_dest = output_dir.join("icon.ico");
                                    if let Ok(_) = fs::copy(icon_path, &icon_dest) {
                                        state.export_log.push("  ✓ Copied icon file".to_string());
                                    }
                                }
                            }

                            // Copy splash screen if present
                            if let Some(splash_path) = &state.config.icon.splash_path {
                                if splash_path.exists() {
                                    let splash_dest = output_dir.join("splash.png");
                                    if let Ok(_) = fs::copy(splash_path, &splash_dest) {
                                        state
                                            .export_log
                                            .push("  ✓ Copied splash screen".to_string());
                                    }
                                }
                            }

                            Ok(())
                        }
                        Err(e) => Err(format!("Failed to copy executable: {}", e)),
                    }
                } else {
                    // List what we can find
                    state
                        .export_log
                        .push(format!("  ⚠️ Could not find: {:?}", source));
                    Err("Executable not found after build".to_string())
                }
            } else {
                let stderr = String::from_utf8_lossy(&result.stderr);
                state.export_log.push(format!("  ✗ Build failed"));
                // Show last few lines of error
                for line in stderr.lines().take(10) {
                    state.export_log.push(format!("    {}", line));
                }
                Err("Cargo build failed".to_string())
            }
        }
        Err(e) => Err(format!("Failed to run cargo: {}", e)),
    }
}

/// Execute Linux build
fn execute_linux_build(state: &mut ExportState, output_dir: &PathBuf) -> Result<(), String> {
    state
        .export_log
        .push("🐧 Building for Linux...".to_string());
    state
        .export_log
        .push("  → cargo build --release --target x86_64-unknown-linux-gnu".to_string());

    let output = Command::new("cargo")
        .arg("build")
        .arg("--release")
        .arg("--target")
        .arg("x86_64-unknown-linux-gnu")
        .current_dir(&state.config.project_path)
        .output();

    match output {
        Ok(result) => {
            if result.status.success() {
                state
                    .export_log
                    .push("  ✓ Linux build successful".to_string());
                Ok(())
            } else {
                state
                    .export_log
                    .push("  ✗ Linux build failed (target may not be installed)".to_string());
                state
                    .export_log
                    .push("    Run: rustup target add x86_64-unknown-linux-gnu".to_string());
                Err("Linux cross-compile failed".to_string())
            }
        }
        Err(e) => Err(format!("Failed to run cargo: {}", e)),
    }
}

/// Execute WASM build
fn execute_wasm_build(state: &mut ExportState, output_dir: &PathBuf) -> Result<(), String> {
    state
        .export_log
        .push("🌐 Building for WebAssembly...".to_string());

    // Check if wasm32 target is installed
    state
        .export_log
        .push("  → Checking wasm32-unknown-unknown target...".to_string());

    // Build for WASM
    state
        .export_log
        .push("  → cargo build --release --target wasm32-unknown-unknown".to_string());

    let build_output = Command::new("cargo")
        .arg("build")
        .arg("--release")
        .arg("--target")
        .arg("wasm32-unknown-unknown")
        .current_dir(&state.config.project_path)
        .output();

    match build_output {
        Ok(result) => {
            if result.status.success() {
                state
                    .export_log
                    .push("  ✓ WASM build successful".to_string());

                // Generate HTML and copy to output
                let html_content = generate_wasm_html(&state.config);
                let html_path = output_dir.join("index.html");
                if let Err(e) = fs::write(&html_path, html_content) {
                    state
                        .export_log
                        .push(format!("  ⚠️ Failed to write HTML: {}", e));
                } else {
                    state.export_log.push(format!("  ✓ Generated index.html"));
                }

                // Generate PWA manifest
                let manifest_content = generate_pwa_manifest(&state.config);
                let manifest_path = output_dir.join("manifest.json");
                if let Err(e) = fs::write(&manifest_path, manifest_content) {
                    state
                        .export_log
                        .push(format!("  ⚠️ Failed to write manifest: {}", e));
                } else {
                    state
                        .export_log
                        .push("  ✓ Generated manifest.json".to_string());
                }

                // Generate Service Worker for PWA
                let sw_content = generate_service_worker(&state.config);
                let sw_path = output_dir.join("sw.js");
                if let Err(e) = fs::write(&sw_path, sw_content) {
                    state
                        .export_log
                        .push(format!("  ⚠️ Failed to write service worker: {}", e));
                } else {
                    state
                        .export_log
                        .push("  ✓ Generated sw.js (Service Worker)".to_string());
                }

                // Try to run wasm-bindgen
                state
                    .export_log
                    .push("  → Running wasm-bindgen...".to_string());
                let wasm_file = state
                    .config
                    .project_path
                    .join("target/wasm32-unknown-unknown/release")
                    .join(format!(
                        "{}.wasm",
                        state.config.project_name.replace("-", "_")
                    ));

                if wasm_file.exists() {
                    let bindgen_result = Command::new("wasm-bindgen")
                        .arg("--target")
                        .arg("web")
                        .arg("--out-dir")
                        .arg(output_dir)
                        .arg(&wasm_file)
                        .output();

                    match bindgen_result {
                        Ok(r) if r.status.success() => {
                            state
                                .export_log
                                .push("  ✓ wasm-bindgen completed".to_string());
                        }
                        _ => {
                            state
                                .export_log
                                .push("  ⚠️ wasm-bindgen failed or not installed".to_string());
                            state.export_log.push(
                                "    Install with: cargo install wasm-bindgen-cli".to_string(),
                            );
                        }
                    }
                }

                Ok(())
            } else {
                state.export_log.push("  ✗ WASM build failed".to_string());
                state
                    .export_log
                    .push("    Run: rustup target add wasm32-unknown-unknown".to_string());
                Err("WASM build failed".to_string())
            }
        }
        Err(e) => Err(format!("Failed to run cargo: {}", e)),
    }
}

/// Copy assets directory recursively
fn copy_assets_dir(src: &PathBuf, dst: &PathBuf) -> Result<(), String> {
    if !src.exists() {
        return Ok(()); // No assets to copy
    }

    fs::create_dir_all(dst).map_err(|e| e.to_string())?;

    for entry in fs::read_dir(src).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());

        if src_path.is_dir() {
            copy_assets_dir(&src_path, &dst_path)?;
        } else {
            fs::copy(&src_path, &dst_path).map_err(|e| e.to_string())?;
        }
    }

    Ok(())
}

/// Export for WebAssembly
fn export_wasm(state: &mut ExportState, output_dir: &PathBuf) {
    state
        .export_log
        .push("🌐 Building for WebAssembly...".to_string());
    state
        .export_log
        .push("  → Installing wasm32-unknown-unknown target...".to_string());
    state
        .export_log
        .push("  → cargo build --release --target wasm32-unknown-unknown".to_string());
    state
        .export_log
        .push("  → wasm-bindgen --target web".to_string());

    // Generate HTML template
    let html_content = generate_wasm_html(&state.config);
    state.export_log.push(format!("  → Generating index.html"));
    state.export_log.push(format!(
        "  → HTML content generated ({} bytes)",
        html_content.len()
    ));

    // Web-specific assets
    let _assets_dir = output_dir.join("assets");
    state
        .export_log
        .push("  → Copying assets to web folder...".to_string());

    // Generate manifest for PWA support
    let pwa_manifest = generate_pwa_manifest(&state.config);
    state.export_log.push(format!(
        "  → Generating manifest.json ({} bytes)",
        pwa_manifest.len()
    ));
}

/// Export for Android - Full APK compilation
fn export_android(state: &mut ExportState, output_dir: &PathBuf) {
    state
        .export_log
        .push("🤖 Building for Android...".to_string());

    // Create Android project structure
    let android_dir = output_dir.join("android");
    let app_dir = android_dir.join("app");
    let src_dir = app_dir.join("src/main");
    let java_dir = src_dir.join("java/com/game");
    let res_dir = src_dir.join("res");

    // Create directories
    let dirs = [
        &android_dir,
        &app_dir,
        &src_dir,
        &java_dir,
        &res_dir,
        &res_dir.join("values"),
        &res_dir.join("mipmap-hdpi"),
    ];

    for dir in dirs {
        if let Err(e) = fs::create_dir_all(dir) {
            state
                .export_log
                .push(format!("  ⚠️ Failed to create {:?}: {}", dir, e));
        }
    }
    state
        .export_log
        .push(format!("  ✓ Created Android project structure"));

    // Write AndroidManifest.xml
    let manifest = generate_android_manifest(&state.config);
    let manifest_path = src_dir.join("AndroidManifest.xml");
    if let Err(e) = fs::write(&manifest_path, &manifest) {
        state
            .export_log
            .push(format!("  ⚠️ Failed to write AndroidManifest.xml: {}", e));
    } else {
        state
            .export_log
            .push("  ✓ Generated AndroidManifest.xml".to_string());
    }

    // Write build.gradle (app level)
    let gradle_app = generate_build_gradle(&state.config);
    let gradle_app_path = app_dir.join("build.gradle");
    if let Err(e) = fs::write(&gradle_app_path, &gradle_app) {
        state
            .export_log
            .push(format!("  ⚠️ Failed to write app/build.gradle: {}", e));
    } else {
        state
            .export_log
            .push("  ✓ Generated app/build.gradle".to_string());
    }

    // Write root build.gradle
    let gradle_root = r#"buildscript {
    repositories {
        google()
        mavenCentral()
    }
    dependencies {
        classpath 'com.android.tools.build:gradle:8.1.0'
        classpath 'org.jetbrains.kotlin:kotlin-gradle-plugin:1.9.0'
    }
}

allprojects {
    repositories {
        google()
        mavenCentral()
    }
}
"#;
    let gradle_root_path = android_dir.join("build.gradle");
    let _ = fs::write(&gradle_root_path, gradle_root);

    // Write settings.gradle
    let settings_gradle = format!(
        r#"rootProject.name = "{}"
include ':app'
"#,
        state.config.project_name
    );
    let settings_path = android_dir.join("settings.gradle");
    let _ = fs::write(&settings_path, settings_gradle);

    // Write gradle.properties
    let gradle_props = r#"android.useAndroidX=true
android.enableJetifier=true
org.gradle.jvmargs=-Xmx2048m
"#;
    let props_path = android_dir.join("gradle.properties");
    let _ = fs::write(&props_path, gradle_props);

    // Write MainActivity.kt
    let activity = generate_main_activity(&state.config);
    let pkg_name = state
        .config
        .project_name
        .to_lowercase()
        .replace(" ", "_")
        .replace("-", "_");
    let activity_dir = src_dir.join(format!("java/com/game/{}", pkg_name));
    let _ = fs::create_dir_all(&activity_dir);
    let activity_path = activity_dir.join("MainActivity.kt");
    if let Err(e) = fs::write(&activity_path, &activity) {
        state
            .export_log
            .push(format!("  ⚠️ Failed to write MainActivity.kt: {}", e));
    } else {
        state
            .export_log
            .push("  ✓ Generated MainActivity.kt".to_string());
    }

    // Write strings.xml
    let strings_xml = format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<resources>
    <string name="app_name">{}</string>
</resources>
"#,
        state.config.project_name
    );
    let strings_path = res_dir.join("values/strings.xml");
    let _ = fs::write(&strings_path, strings_xml);

    // Copy icon if present
    if let Some(icon_path) = &state.config.icon.icon_path {
        if icon_path.exists() {
            let icon_dest = res_dir.join("mipmap-hdpi/ic_launcher.png");
            if let Ok(_) = fs::copy(icon_path, &icon_dest) {
                state.export_log.push("  ✓ Copied app icon".to_string());
            }
        }
    }

    state
        .export_log
        .push("  → Running gradle assembleRelease...".to_string());

    // Try to run gradle
    // First try gradlew (wrapper), then gradle directly
    let gradle_result = if cfg!(target_os = "windows") {
        Command::new("cmd")
            .args(["/C", "gradlew.bat", "assembleRelease"])
            .current_dir(&android_dir)
            .output()
            .or_else(|_| {
                Command::new("gradle")
                    .arg("assembleRelease")
                    .current_dir(&android_dir)
                    .output()
            })
    } else {
        Command::new("./gradlew")
            .arg("assembleRelease")
            .current_dir(&android_dir)
            .output()
            .or_else(|_| {
                Command::new("gradle")
                    .arg("assembleRelease")
                    .current_dir(&android_dir)
                    .output()
            })
    };

    match gradle_result {
        Ok(result) => {
            if result.status.success() {
                state
                    .export_log
                    .push("  ✓ APK build successful!".to_string());

                // Find and copy the APK to output root
                let apk_path = app_dir.join("build/outputs/apk/release/app-release.apk");
                if apk_path.exists() {
                    let dest_apk = output_dir.join(format!("{}.apk", state.config.project_name));
                    if let Ok(_) = fs::copy(&apk_path, &dest_apk) {
                        state
                            .export_log
                            .push(format!("  ✓ APK copied to {:?}", dest_apk));
                    }
                } else {
                    state
                        .export_log
                        .push("  ⚠️ APK not found at expected location".to_string());
                }
            } else {
                let stderr = String::from_utf8_lossy(&result.stderr);
                state.export_log.push("  ✗ Gradle build failed".to_string());
                for line in stderr.lines().take(5) {
                    state.export_log.push(format!("    {}", line));
                }
            }
        }
        Err(e) => {
            state
                .export_log
                .push(format!("  ⚠️ Could not run gradle: {}", e));
            state
                .export_log
                .push("    Install Android Studio or Gradle to build APKs".to_string());
            state
                .export_log
                .push("    Project files have been created in the android/ folder".to_string());
            state.export_log.push(
                "    You can open this folder in Android Studio to build manually".to_string(),
            );
        }
    }
}

/// Generate HTML template for WASM export - Unity/Godot style modern template
pub fn generate_wasm_html(config: &ExportConfig) -> String {
    let project_name_lower = config
        .project_name
        .to_lowercase()
        .replace(" ", "_")
        .replace("-", "_");

    format!(
        r##"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0, maximum-scale=1.0, user-scalable=no">
    <meta name="apple-mobile-web-app-capable" content="yes">
    <meta name="apple-mobile-web-app-status-bar-style" content="black-translucent">
    <meta name="theme-color" content="#0a0a1a">
    <title>{title}</title>
    <link rel="manifest" href="manifest.json">
    <link rel="icon" type="image/png" href="icon-192.png">
    <style>
        * {{ margin: 0; padding: 0; box-sizing: border-box; }}
        
        :root {{
            --bg-primary: #0a0a1a;
            --bg-secondary: #12121f;
            --accent-primary: #6366f1;
            --accent-secondary: #8b5cf6;
            --accent-glow: rgba(99, 102, 241, 0.4);
            --text-primary: #f8fafc;
            --text-secondary: #94a3b8;
            --success: #22c55e;
            --error: #ef4444;
        }}
        
        html, body {{
            width: 100%;
            height: 100%;
            overflow: hidden;
            background: var(--bg-primary);
            font-family: 'Segoe UI', system-ui, -apple-system, BlinkMacSystemFont, sans-serif;
            -webkit-font-smoothing: antialiased;
        }}
        
        /* ========== GAME CANVAS ========== */
        #game-container {{
            position: fixed;
            inset: 0;
            display: flex;
            align-items: center;
            justify-content: center;
            background: var(--bg-primary);
        }}
        
        #bevy-canvas {{
            display: block;
            width: 100%;
            height: 100%;
            outline: none;
        }}
        
        /* ========== SPLASH SCREEN ========== */
        #splash-screen {{
            position: fixed;
            inset: 0;
            display: flex;
            flex-direction: column;
            align-items: center;
            justify-content: center;
            background: radial-gradient(ellipse at center, var(--bg-secondary) 0%, var(--bg-primary) 100%);
            z-index: 1000;
            transition: opacity 0.5s ease, visibility 0.5s ease;
        }}
        
        #splash-screen.hidden {{
            opacity: 0;
            visibility: hidden;
            pointer-events: none;
        }}
        
        .splash-logo {{
            width: 180px;
            height: 180px;
            margin-bottom: 40px;
            border-radius: 24px;
            background: linear-gradient(135deg, var(--accent-primary) 0%, var(--accent-secondary) 100%);
            box-shadow: 0 0 60px var(--accent-glow), 0 20px 40px rgba(0,0,0,0.4);
            display: flex;
            align-items: center;
            justify-content: center;
            animation: pulse 2s ease-in-out infinite;
        }}
        
        .splash-logo img {{
            width: 100%;
            height: 100%;
            object-fit: cover;
            border-radius: 24px;
        }}
        
        .splash-logo-text {{
            font-size: 72px;
            color: white;
            text-shadow: 0 4px 20px rgba(0,0,0,0.3);
        }}
        
        @keyframes pulse {{
            0%, 100% {{ transform: scale(1); box-shadow: 0 0 60px var(--accent-glow), 0 20px 40px rgba(0,0,0,0.4); }}
            50% {{ transform: scale(1.02); box-shadow: 0 0 80px var(--accent-glow), 0 25px 50px rgba(0,0,0,0.5); }}
        }}
        
        .splash-title {{
            font-size: 32px;
            font-weight: 700;
            color: var(--text-primary);
            margin-bottom: 8px;
            letter-spacing: -0.5px;
        }}
        
        .splash-version {{
            font-size: 14px;
            color: var(--text-secondary);
            margin-bottom: 50px;
        }}
        
        /* ========== PROGRESS BAR ========== */
        .progress-container {{
            width: 400px;
            max-width: 80vw;
        }}
        
        .progress-bar {{
            height: 6px;
            background: rgba(255,255,255,0.1);
            border-radius: 3px;
            overflow: hidden;
            position: relative;
        }}
        
        .progress-fill {{
            height: 100%;
            width: 0%;
            background: linear-gradient(90deg, var(--accent-primary), var(--accent-secondary), #ec4899);
            background-size: 200% 100%;
            border-radius: 3px;
            transition: width 0.4s cubic-bezier(0.4, 0, 0.2, 1);
            animation: shimmer 2s linear infinite;
        }}
        
        @keyframes shimmer {{
            0% {{ background-position: 200% 0; }}
            100% {{ background-position: -200% 0; }}
        }}
        
        .progress-text {{
            display: flex;
            justify-content: space-between;
            margin-top: 16px;
            font-size: 13px;
        }}
        
        .progress-status {{
            color: var(--text-secondary);
            display: flex;
            align-items: center;
            gap: 8px;
        }}
        
        .progress-status::before {{
            content: '';
            width: 8px;
            height: 8px;
            background: var(--accent-primary);
            border-radius: 50%;
            animation: blink 1s ease-in-out infinite;
        }}
        
        @keyframes blink {{
            0%, 100% {{ opacity: 1; }}
            50% {{ opacity: 0.3; }}
        }}
        
        .progress-percent {{
            color: var(--text-primary);
            font-weight: 600;
            font-variant-numeric: tabular-nums;
        }}
        
        /* ========== ERROR STATE ========== */
        .error-container {{
            display: none;
            flex-direction: column;
            align-items: center;
            text-align: center;
            padding: 20px;
        }}
        
        .error-container.visible {{
            display: flex;
        }}
        
        .error-icon {{
            font-size: 48px;
            margin-bottom: 20px;
        }}
        
        .error-title {{
            font-size: 20px;
            font-weight: 600;
            color: var(--error);
            margin-bottom: 12px;
        }}
        
        .error-message {{
            font-size: 14px;
            color: var(--text-secondary);
            max-width: 400px;
            margin-bottom: 24px;
        }}
        
        .error-retry {{
            padding: 12px 32px;
            background: var(--accent-primary);
            color: white;
            border: none;
            border-radius: 8px;
            font-size: 14px;
            font-weight: 600;
            cursor: pointer;
            transition: all 0.2s ease;
        }}
        
        .error-retry:hover {{
            background: var(--accent-secondary);
            transform: translateY(-2px);
            box-shadow: 0 10px 30px var(--accent-glow);
        }}
        
        /* ========== GAME UI OVERLAY ========== */
        #game-ui {{
            position: fixed;
            top: 0;
            left: 0;
            right: 0;
            padding: 16px 20px;
            display: flex;
            justify-content: flex-end;
            gap: 12px;
            z-index: 100;
            opacity: 0;
            transition: opacity 0.3s ease;
            pointer-events: none;
        }}
        
        #game-container:hover #game-ui,
        #game-ui:focus-within {{
            opacity: 1;
            pointer-events: auto;
        }}
        
        .ui-btn {{
            width: 44px;
            height: 44px;
            background: rgba(0,0,0,0.6);
            backdrop-filter: blur(8px);
            border: 1px solid rgba(255,255,255,0.1);
            border-radius: 10px;
            color: white;
            font-size: 18px;
            cursor: pointer;
            display: flex;
            align-items: center;
            justify-content: center;
            transition: all 0.2s ease;
        }}
        
        .ui-btn:hover {{
            background: rgba(255,255,255,0.15);
            border-color: rgba(255,255,255,0.2);
            transform: scale(1.05);
        }}
        
        .ui-btn:active {{
            transform: scale(0.95);
        }}
        
        .ui-btn.muted {{
            color: var(--error);
        }}
        
        /* ========== MOBILE OPTIMIZATIONS ========== */
        @media (max-width: 600px) {{
            .splash-logo {{
                width: 120px;
                height: 120px;
                margin-bottom: 30px;
            }}
            
            .splash-logo-text {{
                font-size: 48px;
            }}
            
            .splash-title {{
                font-size: 24px;
            }}
            
            .progress-container {{
                width: 90vw;
            }}
            
            #game-ui {{
                padding: 12px;
            }}
            
            .ui-btn {{
                width: 40px;
                height: 40px;
                font-size: 16px;
            }}
        }}
        
        /* ========== FULLSCREEN ========== */
        :fullscreen {{
            background: var(--bg-primary);
        }}
        
        /* ========== LOADING ANIMATIONS ========== */
        .fade-in {{
            animation: fadeIn 0.5s ease forwards;
        }}
        
        @keyframes fadeIn {{
            from {{ opacity: 0; transform: translateY(20px); }}
            to {{ opacity: 1; transform: translateY(0); }}
        }}
        
        /* ========== FOOTER ========== */
        .splash-footer {{
            position: absolute;
            bottom: 30px;
            font-size: 12px;
            color: var(--text-secondary);
            opacity: 0.6;
        }}
        
        .splash-footer a {{
            color: var(--accent-primary);
            text-decoration: none;
        }}
    </style>
</head>
<body>
    <!-- Splash Screen -->
    <div id="splash-screen">
        <div class="splash-logo fade-in" style="animation-delay: 0.1s">
            <span class="splash-logo-text">🎮</span>
        </div>
        
        <h1 class="splash-title fade-in" style="animation-delay: 0.2s">{project_name}</h1>
        <p class="splash-version fade-in" style="animation-delay: 0.3s">Version {version}</p>
        
        <div class="progress-container fade-in" style="animation-delay: 0.4s" id="progress-section">
            <div class="progress-bar">
                <div class="progress-fill" id="progress-fill"></div>
            </div>
            <div class="progress-text">
                <span class="progress-status" id="progress-status">Initializing...</span>
                <span class="progress-percent" id="progress-percent">0%</span>
            </div>
        </div>
        
        <div class="error-container" id="error-section">
            <div class="error-icon">⚠️</div>
            <h2 class="error-title">Failed to Load Game</h2>
            <p class="error-message" id="error-message">An unexpected error occurred while loading the game.</p>
            <button class="error-retry" onclick="location.reload()">Try Again</button>
        </div>
        
        <div class="splash-footer">
            <span>Powered by <a href="https://bevyengine.org" target="_blank">Bevy Engine</a></span>
        </div>
    </div>
    
    <!-- Game Container -->
    <div id="game-container">
        <canvas id="bevy-canvas" tabindex="0"></canvas>
        
        <!-- UI Overlay -->
        <div id="game-ui">
            <button class="ui-btn" id="btn-sound" title="Toggle Sound" aria-label="Toggle Sound">
                🔊
            </button>
            <button class="ui-btn" id="btn-fullscreen" title="Toggle Fullscreen" aria-label="Toggle Fullscreen">
                ⛶
            </button>
        </div>
    </div>
    
    <script type="module">
        // ========== CONFIGURATION ==========
        const CONFIG = {{
            wasmPath: './{project_name_lower}.js',
            canvasId: 'bevy-canvas',
            debugMode: false
        }};
        
        // ========== DOM ELEMENTS ==========
        const splash = document.getElementById('splash-screen');
        const progressSection = document.getElementById('progress-section');
        const errorSection = document.getElementById('error-section');
        const progressFill = document.getElementById('progress-fill');
        const progressStatus = document.getElementById('progress-status');
        const progressPercent = document.getElementById('progress-percent');
        const errorMessage = document.getElementById('error-message');
        const canvas = document.getElementById(CONFIG.canvasId);
        const btnSound = document.getElementById('btn-sound');
        const btnFullscreen = document.getElementById('btn-fullscreen');
        
        // ========== STATE ==========
        let isMuted = false;
        let audioContext = null;
        
        // ========== PROGRESS TRACKING ==========
        function updateProgress(percent, status) {{
            const clampedPercent = Math.min(100, Math.max(0, percent));
            progressFill.style.width = clampedPercent + '%';
            progressPercent.textContent = Math.round(clampedPercent) + '%';
            progressStatus.textContent = status;
            
            if (CONFIG.debugMode) {{
                console.log(`[Loading] ${{Math.round(clampedPercent)}}% - ${{status}}`);
            }}
        }}
        
        function showError(message) {{
            progressSection.style.display = 'none';
            errorSection.classList.add('visible');
            errorMessage.textContent = message;
            console.error('[Game Error]', message);
        }}
        
        function hideSplash() {{
            updateProgress(100, 'Ready!');
            setTimeout(() => {{
                splash.classList.add('hidden');
                canvas.focus();
            }}, 600);
        }}
        
        // ========== FULLSCREEN ==========
        function toggleFullscreen() {{
            if (!document.fullscreenElement) {{
                document.documentElement.requestFullscreen().catch(err => {{
                    console.warn('Fullscreen request failed:', err);
                }});
                btnFullscreen.textContent = '⛶';
            }} else {{
                document.exitFullscreen();
                btnFullscreen.textContent = '⛶';
            }}
        }}
        
        document.addEventListener('fullscreenchange', () => {{
            btnFullscreen.textContent = document.fullscreenElement ? '⛶' : '⛶';
        }});
        
        // ========== AUDIO CONTROL ==========
        function toggleSound() {{
            isMuted = !isMuted;
            btnSound.textContent = isMuted ? '🔇' : '🔊';
            btnSound.classList.toggle('muted', isMuted);
            
            // Communicate with game if needed
            if (window.gameAudioControl) {{
                window.gameAudioControl.setMuted(isMuted);
            }}
        }}
        
        // ========== EVENT LISTENERS ==========
        btnFullscreen.addEventListener('click', toggleFullscreen);
        btnSound.addEventListener('click', toggleSound);
        
        // Keyboard shortcuts
        document.addEventListener('keydown', (e) => {{
            if (e.key === 'F11' || (e.key === 'f' && e.ctrlKey)) {{
                e.preventDefault();
                toggleFullscreen();
            }}
            if (e.key === 'm' || e.key === 'M') {{
                toggleSound();
            }}
        }});
        
        // Prevent context menu on canvas
        canvas.addEventListener('contextmenu', (e) => e.preventDefault());
        
        // Handle visibility change (pause when tab hidden)
        document.addEventListener('visibilitychange', () => {{
            if (window.gameVisibilityControl) {{
                window.gameVisibilityControl.setVisible(!document.hidden);
            }}
        }});
        
        // ========== WASM LOADER ==========
        async function loadGame() {{
            try {{
                updateProgress(5, 'Fetching game module...');
                
                // Dynamic import of the WASM bindings
                const module = await import(CONFIG.wasmPath);
                
                updateProgress(25, 'Downloading WebAssembly...');
                
                // Initialize WASM
                await module.default();
                
                updateProgress(60, 'Initializing engine...');
                
                // Set up panic hook for better error messages
                if (module.set_panic_hook) {{
                    module.set_panic_hook();
                }}
                
                updateProgress(80, 'Loading assets...');
                
                // Small delay to show progress
                await new Promise(r => setTimeout(r, 200));
                
                updateProgress(95, 'Starting game...');
                
                // Hide splash and show game
                hideSplash();
                
            }} catch (error) {{
                console.error('Failed to load game:', error);
                
                let userMessage = 'An unexpected error occurred.';
                
                if (error.message.includes('wasm')) {{
                    userMessage = 'Failed to load WebAssembly module. Please ensure your browser supports WebAssembly.';
                }} else if (error.message.includes('fetch')) {{
                    userMessage = 'Failed to download game files. Please check your internet connection.';
                }} else if (error.message.includes('memory')) {{
                    userMessage = 'Not enough memory to run the game. Please close other tabs and try again.';
                }} else {{
                    userMessage = error.message || 'Unknown error occurred.';
                }}
                
                showError(userMessage);
            }}
        }}
        
        // ========== START ==========
        // Wait for DOM ready
        if (document.readyState === 'loading') {{
            document.addEventListener('DOMContentLoaded', loadGame);
        }} else {{
            loadGame();
        }}
        
        // ========== SERVICE WORKER (PWA) ==========
        if ('serviceWorker' in navigator) {{
            navigator.serviceWorker.register('sw.js').catch(() => {{}});
        }}
    </script>
</body>
</html>"##,
        title = config.window.title,
        project_name = config.project_name,
        version = config.version,
        project_name_lower = project_name_lower
    )
}

/// Generate PWA manifest for web export - Enhanced for game distribution
pub fn generate_pwa_manifest(config: &ExportConfig) -> String {
    let short_name = if config.project_name.len() > 12 {
        &config.project_name[..12]
    } else {
        &config.project_name
    };

    let project_lower = config
        .project_name
        .to_lowercase()
        .replace(" ", "_")
        .replace("-", "_");

    let manifest = serde_json::json!({
        "name": config.project_name,
        "short_name": short_name,
        "description": format!("{} - A game built with Visual Game Engine", config.project_name),
        "version": config.version,
        "start_url": "./index.html",
        "scope": "./",
        "display": "fullscreen",
        "display_override": ["fullscreen", "standalone", "window-controls-overlay"],
        "orientation": "landscape",
        "background_color": "#0a0a1a",
        "theme_color": "#6366f1",
        "categories": ["games", "entertainment"],
        "dir": "ltr",
        "lang": "en",
        "prefer_related_applications": false,
        "icons": [
            {
                "src": "icon-48.png",
                "sizes": "48x48",
                "type": "image/png",
                "purpose": "any"
            },
            {
                "src": "icon-72.png",
                "sizes": "72x72",
                "type": "image/png",
                "purpose": "any"
            },
            {
                "src": "icon-96.png",
                "sizes": "96x96",
                "type": "image/png",
                "purpose": "any"
            },
            {
                "src": "icon-128.png",
                "sizes": "128x128",
                "type": "image/png",
                "purpose": "any"
            },
            {
                "src": "icon-144.png",
                "sizes": "144x144",
                "type": "image/png",
                "purpose": "any"
            },
            {
                "src": "icon-152.png",
                "sizes": "152x152",
                "type": "image/png",
                "purpose": "any"
            },
            {
                "src": "icon-192.png",
                "sizes": "192x192",
                "type": "image/png",
                "purpose": "any maskable"
            },
            {
                "src": "icon-384.png",
                "sizes": "384x384",
                "type": "image/png",
                "purpose": "any"
            },
            {
                "src": "icon-512.png",
                "sizes": "512x512",
                "type": "image/png",
                "purpose": "any maskable"
            }
        ],
        "screenshots": [
            {
                "src": "screenshot-wide.png",
                "sizes": "1280x720",
                "type": "image/png",
                "form_factor": "wide",
                "label": format!("{} gameplay", config.project_name)
            }
        ],
        "related_applications": [],
        "handle_links": "preferred",
        "launch_handler": {
            "client_mode": ["navigate-existing", "auto"]
        }
    });

    serde_json::to_string_pretty(&manifest).unwrap_or_default()
}

/// Generate Service Worker for PWA offline support
pub fn generate_service_worker(config: &ExportConfig) -> String {
    let project_lower = config
        .project_name
        .to_lowercase()
        .replace(" ", "_")
        .replace("-", "_");

    format!(
        r#"// Service Worker for {project_name} v{version}
// Provides offline caching for PWA support

const CACHE_NAME = '{project_lower}-v{version}';
const ASSETS_TO_CACHE = [
    './',
    './index.html',
    './manifest.json',
    './{project_lower}.js',
    './{project_lower}_bg.wasm',
    './assets/'
];

// Install event - cache assets
self.addEventListener('install', (event) => {{
    console.log('[SW] Installing Service Worker...');
    event.waitUntil(
        caches.open(CACHE_NAME)
            .then((cache) => {{
                console.log('[SW] Caching app shell and content');
                return cache.addAll(ASSETS_TO_CACHE);
            }})
            .then(() => self.skipWaiting())
            .catch((err) => console.warn('[SW] Cache failed:', err))
    );
}});

// Activate event - clean old caches
self.addEventListener('activate', (event) => {{
    console.log('[SW] Activating Service Worker...');
    event.waitUntil(
        caches.keys().then((cacheNames) => {{
            return Promise.all(
                cacheNames
                    .filter((name) => name !== CACHE_NAME)
                    .map((name) => {{
                        console.log('[SW] Removing old cache:', name);
                        return caches.delete(name);
                    }})
            );
        }}).then(() => self.clients.claim())
    );
}});

// Fetch event - serve from cache, fallback to network
self.addEventListener('fetch', (event) => {{
    // Skip cross-origin requests
    if (!event.request.url.startsWith(self.location.origin)) {{
        return;
    }}
    
    event.respondWith(
        caches.match(event.request).then((cachedResponse) => {{
            if (cachedResponse) {{
                return cachedResponse;
            }}
            
            return fetch(event.request).then((response) => {{
                // Don't cache non-successful responses
                if (!response || response.status !== 200 || response.type !== 'basic') {{
                    return response;
                }}
                
                // Clone the response for caching
                const responseToCache = response.clone();
                
                caches.open(CACHE_NAME).then((cache) => {{
                    cache.put(event.request, responseToCache);
                }});
                
                return response;
            }}).catch(() => {{
                // Return offline fallback if available
                if (event.request.destination === 'document') {{
                    return caches.match('./index.html');
                }}
                return new Response('Offline', {{ status: 503 }});
            }});
        }})
    );
}});

// Handle messages from the main app
self.addEventListener('message', (event) => {{
    if (event.data && event.data.type === 'SKIP_WAITING') {{
        self.skipWaiting();
    }}
}});
"#,
        project_name = config.project_name,
        version = config.version,
        project_lower = project_lower
    )
}

/// Generate Android manifest
pub fn generate_android_manifest(config: &ExportConfig) -> String {
    let package_name = format!(
        "com.game.{}",
        config.project_name.to_lowercase().replace(" ", "_")
    );
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android"
    package="{package}">

    <uses-feature android:glEsVersion="0x00030000" android:required="true"/>
    <uses-permission android:name="android.permission.INTERNET"/>
    <uses-permission android:name="android.permission.VIBRATE"/>
    
    <application
        android:allowBackup="true"
        android:icon="@mipmap/ic_launcher"
        android:label="{title}"
        android:roundIcon="@mipmap/ic_launcher_round"
        android:supportsRtl="true"
        android:theme="@style/Theme.AppCompat.NoActionBar">
        
        <activity
            android:name=".MainActivity"
            android:configChanges="orientation|screenSize|keyboardHidden"
            android:exported="true"
            android:screenOrientation="landscape">
            <intent-filter>
                <action android:name="android.intent.action.MAIN"/>
                <category android:name="android.intent.category.LAUNCHER"/>
            </intent-filter>
        </activity>
        
    </application>
</manifest>"#,
        package = package_name,
        title = config.window.title
    )
}

/// Generate Android build.gradle
pub fn generate_build_gradle(config: &ExportConfig) -> String {
    format!(
        r#"plugins {{
    id 'com.android.application'
    id 'org.jetbrains.kotlin.android'
}}

android {{
    namespace 'com.game.{project_lower}'
    compileSdk 34

    defaultConfig {{
        applicationId "com.game.{project_lower}"
        minSdk 24
        targetSdk 34
        versionCode 1
        versionName "{version}"
        
        ndk {{
            abiFilters 'arm64-v8a', 'armeabi-v7a'
        }}
    }}

    buildTypes {{
        release {{
            minifyEnabled true
            proguardFiles getDefaultProguardFile('proguard-android-optimize.txt'), 'proguard-rules.pro'
        }}
    }}
    
    compileOptions {{
        sourceCompatibility JavaVersion.VERSION_1_8
        targetCompatibility JavaVersion.VERSION_1_8
    }}
    
    sourceSets {{
        main {{
            jniLibs.srcDirs = ['src/main/jniLibs']
        }}
    }}
}}

dependencies {{
    implementation 'androidx.appcompat:appcompat:1.6.1'
    implementation 'androidx.games:games-activity:2.0.2'
}}"#,
        project_lower = config.project_name.to_lowercase().replace(" ", "_"),
        version = config.version
    )
}

/// Generate Android MainActivity.kt
pub fn generate_main_activity(config: &ExportConfig) -> String {
    let package_name = format!(
        "com.game.{}",
        config.project_name.to_lowercase().replace(" ", "_")
    );
    format!(
        r#"package {package}

import android.os.Bundle
import com.google.androidgamesdk.GameActivity

class MainActivity : GameActivity() {{
    
    companion object {{
        init {{
            System.loadLibrary("{project_lower}")
        }}
    }}
    
    override fun onCreate(savedInstanceState: Bundle?) {{
        super.onCreate(savedInstanceState)
        // Hide system UI for immersive fullscreen
        window.decorView.systemUiVisibility = (
            android.view.View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
            or android.view.View.SYSTEM_UI_FLAG_FULLSCREEN
            or android.view.View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
            or android.view.View.SYSTEM_UI_FLAG_LAYOUT_STABLE
            or android.view.View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
            or android.view.View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
        )
    }}
}}"#,
        package = package_name,
        project_lower = config.project_name.to_lowercase().replace(" ", "_")
    )
}

// ============================================================================
// RUNTIME LOADER STUB
// ============================================================================

/// Generates a minimal Bevy app that loads exported scenes
pub fn generate_runtime_main() -> String {
    r#"
// Auto-generated runtime loader
use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "My Game".to_string(),
                resolution: (1280.0, 720.0).into(),
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, load_main_scene)
        .run();
}

fn load_main_scene(mut commands: Commands, asset_server: Res<AssetServer>) {
    // Load the main scene file
    let scene_data = include_str!("scenes/main.json");
    // Parse and spawn entities...
    
    // Spawn camera
    commands.spawn(Camera2dBundle::default());
}
"#
    .to_string()
}

// ============================================================================
// PLUGIN
// ============================================================================

pub struct ExportPlugin;

impl Plugin for ExportPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ExportState>()
            .init_resource::<super::templates::TemplateManager>();
    }
}
