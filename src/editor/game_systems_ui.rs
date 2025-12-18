// Game Systems UI - Editor panels for game systems
// Allows configuring Object Pooling, Camera Effects, Particle Effects, and Debug Drawing from the editor

use bevy::prelude::*;
use bevy_egui::egui;

use crate::game::scripting::{
    CameraEffectCommand, CameraEffectCommandQueue, CameraEffectState, DebugDrawCommand,
    DebugDrawQueue, ObjectPool, ParticleCommand, ParticleCommandQueue, PoolCommand,
    PoolCommandQueue,
};

// ============================================================================
// GAME SYSTEMS UI STATE
// ============================================================================

#[derive(Resource, Default)]
pub struct GameSystemsUIState {
    pub show_object_pooling: bool,
    pub show_camera_effects: bool,
    pub show_particle_effects: bool,
    pub show_debug_drawing: bool,

    // Object Pooling
    pub new_pool_name: String,
    pub prewarm_count: u32,

    // Camera Effects
    pub shake_intensity: f32,
    pub shake_duration: f32,
    pub zoom_factor: f32,
    pub zoom_duration: f32,
    pub fade_duration: f32,
    pub flash_color: [f32; 3],
    pub flash_duration: f32,

    // Debug Drawing
    pub debug_enabled: bool,
    pub debug_line_start: [f32; 3],
    pub debug_line_end: [f32; 3],
    pub debug_shape_pos: [f32; 3],
    pub debug_radius: f32,
    pub debug_color: [f32; 3],
    pub debug_duration: f32,

    // Particle Effects
    pub particle_effect: String,
    pub particle_position: [f32; 3],
    pub particle_count: u32,
}

impl GameSystemsUIState {
    pub fn new() -> Self {
        Self {
            shake_intensity: 0.5,
            shake_duration: 0.3,
            zoom_factor: 1.5,
            zoom_duration: 0.5,
            fade_duration: 1.0,
            flash_color: [1.0, 1.0, 1.0],
            flash_duration: 0.1,
            debug_radius: 1.0,
            debug_color: [1.0, 0.0, 0.0],
            debug_line_end: [5.0, 5.0, 0.0],
            prewarm_count: 10,
            particle_effect: "fire".to_string(),
            particle_count: 50,
            ..Default::default()
        }
    }
}

// ============================================================================
// OBJECT POOLING PANEL
// ============================================================================

pub fn object_pooling_window(
    mut egui_ctx: bevy_egui::EguiContexts,
    mut state: ResMut<GameSystemsUIState>,
    object_pool: Res<ObjectPool>,
    mut pool_commands: ResMut<PoolCommandQueue>,
) {
    if !state.show_object_pooling {
        return;
    }

    let Some(ctx) = egui_ctx.try_ctx_mut() else {
        return;
    };

    let mut open = state.show_object_pooling;

    egui::Window::new("🔄 Object Pooling")
        .open(&mut open)
        .default_size([350.0, 400.0])
        .resizable(true)
        .show(ctx, |ui| {
            ui.heading("Object Pools");
            ui.separator();

            // Create new pool
            ui.horizontal(|ui| {
                ui.label("Pool Name:");
                ui.text_edit_singleline(&mut state.new_pool_name);
            });

            ui.horizontal(|ui| {
                ui.label("Prewarm Count:");
                ui.add(egui::DragValue::new(&mut state.prewarm_count).range(1..=100));
            });

            ui.horizontal(|ui| {
                if ui.button("➕ Create Pool").clicked() && !state.new_pool_name.is_empty() {
                    pool_commands.commands.push(PoolCommand::Prewarm {
                        pool_name: state.new_pool_name.clone(),
                        count: state.prewarm_count,
                    });
                    state.new_pool_name.clear();
                }
            });

            ui.separator();
            ui.heading("Active Pools");

            egui::ScrollArea::vertical().show(ui, |ui| {
                if object_pool.pools.is_empty() {
                    ui.label("No pools created yet.");
                } else {
                    for (name, entities) in object_pool.pools.iter() {
                        ui.horizontal(|ui| {
                            ui.strong(name);
                            ui.label(format!("({} available)", entities.len()));

                            if ui.small_button("🗑 Clear").clicked() {
                                pool_commands.commands.push(PoolCommand::Clear {
                                    pool_name: name.clone(),
                                });
                            }
                        });
                    }
                }
            });

            ui.separator();
            ui.label(format!("Active entities: {}", object_pool.active.len()));
        });

    state.show_object_pooling = open;
}

// ============================================================================
// CAMERA EFFECTS PANEL
// ============================================================================

pub fn camera_effects_window(
    mut egui_ctx: bevy_egui::EguiContexts,
    mut state: ResMut<GameSystemsUIState>,
    effect_state: Res<CameraEffectState>,
    mut effect_commands: ResMut<CameraEffectCommandQueue>,
) {
    if !state.show_camera_effects {
        return;
    }

    let Some(ctx) = egui_ctx.try_ctx_mut() else {
        return;
    };

    let mut open = state.show_camera_effects;

    egui::Window::new("📸 Camera Effects")
        .open(&mut open)
        .default_size([320.0, 400.0])
        .resizable(true)
        .show(ctx, |ui| {
            // Screen Shake
            ui.collapsing("🔀 Screen Shake", |ui| {
                ui.horizontal(|ui| {
                    ui.label("Intensity:");
                    ui.add(egui::Slider::new(&mut state.shake_intensity, 0.0..=2.0));
                });
                ui.horizontal(|ui| {
                    ui.label("Duration:");
                    ui.add(egui::Slider::new(&mut state.shake_duration, 0.1..=2.0).suffix("s"));
                });
                if ui.button("▶ Shake").clicked() {
                    effect_commands.commands.push(CameraEffectCommand::Shake {
                        intensity: state.shake_intensity,
                        duration: state.shake_duration,
                    });
                }
            });

            ui.separator();

            // Zoom
            ui.collapsing("🔍 Zoom", |ui| {
                ui.horizontal(|ui| {
                    ui.label("Factor:");
                    ui.add(egui::Slider::new(&mut state.zoom_factor, 0.5..=3.0).suffix("x"));
                });
                ui.horizontal(|ui| {
                    ui.label("Duration:");
                    ui.add(egui::Slider::new(&mut state.zoom_duration, 0.1..=2.0).suffix("s"));
                });
                ui.horizontal(|ui| {
                    if ui.button("▶ Zoom").clicked() {
                        effect_commands.commands.push(CameraEffectCommand::Zoom {
                            factor: state.zoom_factor,
                            duration: state.zoom_duration,
                        });
                    }
                    if ui.button("↩ Reset").clicked() {
                        effect_commands
                            .commands
                            .push(CameraEffectCommand::ResetZoom);
                    }
                });
            });

            ui.separator();

            // Fade
            ui.collapsing("🌑 Fade", |ui| {
                ui.horizontal(|ui| {
                    ui.label("Duration:");
                    ui.add(egui::Slider::new(&mut state.fade_duration, 0.1..=3.0).suffix("s"));
                });
                ui.horizontal(|ui| {
                    if ui.button("▶ Fade In").clicked() {
                        effect_commands.commands.push(CameraEffectCommand::FadeIn {
                            duration: state.fade_duration,
                        });
                    }
                    if ui.button("▶ Fade Out").clicked() {
                        effect_commands.commands.push(CameraEffectCommand::FadeOut {
                            duration: state.fade_duration,
                        });
                    }
                });
            });

            ui.separator();

            // Flash
            ui.collapsing("⚡ Flash", |ui| {
                ui.horizontal(|ui| {
                    ui.label("Color:");
                    ui.color_edit_button_rgb(&mut state.flash_color);
                });
                ui.horizontal(|ui| {
                    ui.label("Duration:");
                    ui.add(egui::Slider::new(&mut state.flash_duration, 0.01..=1.0).suffix("s"));
                });
                if ui.button("▶ Flash").clicked() {
                    effect_commands.commands.push(CameraEffectCommand::Flash {
                        r: state.flash_color[0],
                        g: state.flash_color[1],
                        b: state.flash_color[2],
                        duration: state.flash_duration,
                    });
                }
            });

            ui.separator();

            // Current state
            ui.collapsing("📊 Current State", |ui| {
                ui.label(format!("Zoom: {:.2}x", effect_state.zoom_factor));
                ui.label(format!("Fade Alpha: {:.2}", effect_state.fade_alpha));
                ui.label(format!("Flash Alpha: {:.2}", effect_state.flash_alpha));
            });
        });

    state.show_camera_effects = open;
}

// ============================================================================
// DEBUG DRAWING PANEL
// ============================================================================

pub fn debug_drawing_window(
    mut egui_ctx: bevy_egui::EguiContexts,
    mut state: ResMut<GameSystemsUIState>,
    mut debug_queue: ResMut<DebugDrawQueue>,
) {
    if !state.show_debug_drawing {
        return;
    }

    let Some(ctx) = egui_ctx.try_ctx_mut() else {
        return;
    };

    let mut open = state.show_debug_drawing;

    egui::Window::new("🔍 Debug Drawing")
        .open(&mut open)
        .default_size([320.0, 400.0])
        .resizable(true)
        .show(ctx, |ui| {
            ui.checkbox(&mut state.debug_enabled, "Enable Debug Drawing");

            ui.separator();

            // Color picker
            ui.horizontal(|ui| {
                ui.label("Color:");
                ui.color_edit_button_rgb(&mut state.debug_color);
            });

            ui.horizontal(|ui| {
                ui.label("Duration:");
                ui.add(egui::Slider::new(&mut state.debug_duration, 0.0..=10.0).suffix("s"));
            });

            ui.separator();

            // Draw Line
            ui.collapsing("📏 Line", |ui| {
                ui.horizontal(|ui| {
                    ui.label("Start:");
                    ui.add(
                        egui::DragValue::new(&mut state.debug_line_start[0])
                            .prefix("X:")
                            .speed(0.1),
                    );
                    ui.add(
                        egui::DragValue::new(&mut state.debug_line_start[1])
                            .prefix("Y:")
                            .speed(0.1),
                    );
                    ui.add(
                        egui::DragValue::new(&mut state.debug_line_start[2])
                            .prefix("Z:")
                            .speed(0.1),
                    );
                });
                ui.horizontal(|ui| {
                    ui.label("End:");
                    ui.add(
                        egui::DragValue::new(&mut state.debug_line_end[0])
                            .prefix("X:")
                            .speed(0.1),
                    );
                    ui.add(
                        egui::DragValue::new(&mut state.debug_line_end[1])
                            .prefix("Y:")
                            .speed(0.1),
                    );
                    ui.add(
                        egui::DragValue::new(&mut state.debug_line_end[2])
                            .prefix("Z:")
                            .speed(0.1),
                    );
                });
                if ui.button("▶ Draw Line").clicked() {
                    debug_queue.commands.push(DebugDrawCommand::Line {
                        start: Vec3::from_array(state.debug_line_start),
                        end: Vec3::from_array(state.debug_line_end),
                        color: Color::srgb(
                            state.debug_color[0],
                            state.debug_color[1],
                            state.debug_color[2],
                        ),
                        duration: state.debug_duration,
                    });
                }
            });

            // Draw Shapes
            ui.collapsing("🔶 Shapes", |ui| {
                ui.horizontal(|ui| {
                    ui.label("Position:");
                    ui.add(
                        egui::DragValue::new(&mut state.debug_shape_pos[0])
                            .prefix("X:")
                            .speed(0.1),
                    );
                    ui.add(
                        egui::DragValue::new(&mut state.debug_shape_pos[1])
                            .prefix("Y:")
                            .speed(0.1),
                    );
                    ui.add(
                        egui::DragValue::new(&mut state.debug_shape_pos[2])
                            .prefix("Z:")
                            .speed(0.1),
                    );
                });
                ui.horizontal(|ui| {
                    ui.label("Radius:");
                    ui.add(
                        egui::DragValue::new(&mut state.debug_radius)
                            .speed(0.1)
                            .range(0.1..=10.0),
                    );
                });

                ui.horizontal(|ui| {
                    if ui.button("⬡ Box").clicked() {
                        debug_queue.commands.push(DebugDrawCommand::Box {
                            center: Vec3::from_array(state.debug_shape_pos),
                            size: Vec3::splat(state.debug_radius),
                            color: Color::srgb(
                                state.debug_color[0],
                                state.debug_color[1],
                                state.debug_color[2],
                            ),
                            duration: state.debug_duration,
                        });
                    }
                    if ui.button("⚫ Sphere").clicked() {
                        debug_queue.commands.push(DebugDrawCommand::Sphere {
                            center: Vec3::from_array(state.debug_shape_pos),
                            radius: state.debug_radius,
                            color: Color::srgb(
                                state.debug_color[0],
                                state.debug_color[1],
                                state.debug_color[2],
                            ),
                            duration: state.debug_duration,
                        });
                    }
                    if ui.button("⭕ Circle").clicked() {
                        debug_queue.commands.push(DebugDrawCommand::Circle {
                            center: Vec3::from_array(state.debug_shape_pos),
                            radius: state.debug_radius,
                            color: Color::srgb(
                                state.debug_color[0],
                                state.debug_color[1],
                                state.debug_color[2],
                            ),
                            duration: state.debug_duration,
                        });
                    }
                });
            });

            ui.separator();

            if ui.button("🗑 Clear All").clicked() {
                debug_queue.commands.push(DebugDrawCommand::Clear);
            }

            ui.label(format!(
                "Persistent shapes: {}",
                debug_queue.persistent.len()
            ));
        });

    state.show_debug_drawing = open;
}

// ============================================================================
// PARTICLE EFFECTS PANEL
// ============================================================================

pub fn particle_effects_window(
    mut egui_ctx: bevy_egui::EguiContexts,
    mut state: ResMut<GameSystemsUIState>,
    mut particle_commands: ResMut<ParticleCommandQueue>,
) {
    if !state.show_particle_effects {
        return;
    }

    let Some(ctx) = egui_ctx.try_ctx_mut() else {
        return;
    };

    let mut open = state.show_particle_effects;

    egui::Window::new("✨ Particle Effects")
        .open(&mut open)
        .default_size([320.0, 300.0])
        .resizable(true)
        .show(ctx, |ui| {
            ui.heading("Spawn Particles");

            ui.horizontal(|ui| {
                ui.label("Effect:");
                ui.text_edit_singleline(&mut state.particle_effect);
            });

            ui.horizontal(|ui| {
                ui.label("Position:");
                ui.add(
                    egui::DragValue::new(&mut state.particle_position[0])
                        .prefix("X:")
                        .speed(0.1),
                );
                ui.add(
                    egui::DragValue::new(&mut state.particle_position[1])
                        .prefix("Y:")
                        .speed(0.1),
                );
                ui.add(
                    egui::DragValue::new(&mut state.particle_position[2])
                        .prefix("Z:")
                        .speed(0.1),
                );
            });

            ui.horizontal(|ui| {
                ui.label("Count:");
                ui.add(egui::DragValue::new(&mut state.particle_count).range(1..=500));
            });

            if ui.button("▶ Spawn").clicked() {
                particle_commands.commands.push(ParticleCommand::Spawn {
                    effect: state.particle_effect.clone(),
                    x: state.particle_position[0],
                    y: state.particle_position[1],
                    z: state.particle_position[2],
                    count: state.particle_count,
                });
            }

            ui.separator();

            ui.heading("Preset Effects");
            ui.horizontal_wrapped(|ui| {
                let presets = ["fire", "explosion", "smoke", "spark", "dust", "magic"];
                for preset in presets {
                    if ui.button(preset).clicked() {
                        state.particle_effect = preset.to_string();
                    }
                }
            });
        });

    state.show_particle_effects = open;
}

// ============================================================================
// MENU BAR INTEGRATION
// ============================================================================

/// Shows menu items for game systems in the editor menu bar
pub fn game_systems_menu(ui: &mut egui::Ui, state: &mut GameSystemsUIState) {
    ui.menu_button("🎮 Game Systems", |ui| {
        if ui.button("🔄 Object Pooling").clicked() {
            state.show_object_pooling = !state.show_object_pooling;
            ui.close_menu();
        }
        if ui.button("📸 Camera Effects").clicked() {
            state.show_camera_effects = !state.show_camera_effects;
            ui.close_menu();
        }
        if ui.button("✨ Particle Effects").clicked() {
            state.show_particle_effects = !state.show_particle_effects;
            ui.close_menu();
        }
        if ui.button("🔍 Debug Drawing").clicked() {
            state.show_debug_drawing = !state.show_debug_drawing;
            ui.close_menu();
        }
    });
}
