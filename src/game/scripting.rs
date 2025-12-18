use crate::editor::animator::AnimatorController;
use crate::editor::console::{ConsoleLogs, LogType};
use crate::editor::nodes::{NodeGraph, NodeType, ScriptValue};
use crate::editor::{EditorState, EntityScript, ScriptRegistry, ScriptType};
use crate::editor::game_ui::{UILabel, UIButton, UIRect};
use crate::game::ui_loader::UITextField;
use crate::game::ui_loader::UIProgressBar;
use crate::game::ui_loader::{UIInteractionEvent, InteractionType};
use crate::editor::audio::{AudioManager, AudioSource as GameAudioSource};
use bevy::prelude::*;
use bevy::ecs::system::SystemParam;
use bevy_rapier3d::prelude::*;
use bevy_rapier2d::prelude as rapier2d;
use rustpython_vm as vm;

use std::collections::{HashMap, HashSet};
use std::cell::RefCell;
use rustpython_vm::function::PyMethodFlags;
use std::sync::mpsc::{channel, Receiver};
use std::sync::{Arc, Mutex};

thread_local! {
    static CURRENT_RAPIER_CONTEXT: RefCell<Option<&'static RapierContext>> = RefCell::new(None);
}

pub struct ScriptingPlugin;

impl Plugin for ScriptingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ScriptState>()
            .init_resource::<UICommandQueue>()
            .init_resource::<AudioCommandQueue>()
            .init_resource::<SaveCommandQueue>()
            .init_resource::<GameSaveData>()
            .init_resource::<DialogueCommandQueue>()
            .init_resource::<DialogueState>()
            .init_resource::<InventoryCommandQueue>()
            .init_resource::<InventoryState>()
            .init_resource::<SceneCommandQueue>()
            .init_resource::<CurrentSceneInfo>()
            .init_resource::<ParticleCommandQueue>()
            .init_resource::<CameraEffectCommandQueue>()
            .init_resource::<CameraEffectState>()
            .init_resource::<DebugDrawQueue>()
            .init_resource::<ObjectPool>()
            .init_resource::<PoolCommandQueue>()
            .init_non_send_resource::<ScriptInterpreter>()
            .add_systems(
                Update,
                (
                    handle_ui_interactions.run_if(game_is_running).before(execute_entity_scripts).before(execute_global_scripts),
                    execute_global_scripts.run_if(game_is_running),
                    execute_entity_scripts.run_if(game_is_running),
                    process_ui_commands.run_if(game_is_running),
                    process_audio_commands.run_if(game_is_running),
                    process_save_commands.run_if(game_is_running),
                    process_dialogue_commands.run_if(game_is_running),
                    process_inventory_commands.run_if(game_is_running),
                    process_scene_commands.run_if(game_is_running),
                    process_particle_commands.run_if(game_is_running),
                    process_camera_effect_commands.run_if(game_is_running),
                    apply_camera_effects.run_if(game_is_running),
                    process_debug_draw_commands.run_if(game_is_running),
                    process_pool_commands.run_if(game_is_running),
                    sync_python_output,
                    reset_script_state.run_if(game_is_stopped),
                ),
            )
            .add_systems(Last, clear_ui_events);
    }
}

fn game_is_stopped(game_control: Res<crate::editor::GameControl>) -> bool {
    game_control.state == crate::editor::GameState::Stopped
}

fn reset_script_state(mut script_state: ResMut<ScriptState>) {
    // Clear the python execution tracking when game is stopped
    // so @start functions will run again on next Play
    if !script_state.python_started.is_empty() {
        script_state.python_started.clear();
        println!("Reset Python script execution state");
    }
}

// ScriptInterpreter cannot be a Resource because rustpython_vm types are not Send/Sync
// So we use it as a NonSend resource (main thread only)
pub struct ScriptInterpreter {
    pub interpreter: vm::Interpreter,
    pub output_rx: Arc<Mutex<Receiver<String>>>,
}

impl FromWorld for ScriptInterpreter {
    fn from_world(_world: &mut World) -> Self {
        let (tx, rx) = channel();
        let settings = vm::Settings::default();

        let interpreter = vm::Interpreter::with_init(settings, |_vm| {
            // Init logic - using default Python builtins including print
        });

        // Store tx for future use (currently unused but keeping structure)
        let _tx = tx;

        Self {
            interpreter,
            output_rx: Arc::new(Mutex::new(rx)),
        }
    }
}

fn sync_python_output(interpreter: NonSend<ScriptInterpreter>, mut console: ResMut<ConsoleLogs>) {
    if let Ok(rx) = interpreter.output_rx.lock() {
        while let Ok(msg) = rx.try_recv() {
            println!("Received Python output: {}", msg);
            console.add(LogType::Info, msg);
        }
    }
}

fn game_is_running(game_control: Res<crate::editor::GameControl>) -> bool {
    game_control.state == crate::editor::GameState::Running
}

/// Process queued UI commands from Python scripts
fn process_ui_commands(
    mut command_queue: ResMut<UICommandQueue>,
    mut ui_queries: UIQueries,
    mut console: ResMut<ConsoleLogs>,
) {
    // Process all queued commands
    for command in command_queue.commands.drain(..) {
        match command {
            UICommand::SetText { element_name, text } => {
                let mut found = false;
                // Set text on UILabel
                for (mut label, label_name) in ui_queries.labels.iter_mut() {
                    if let Some(n) = label_name {
                        if n.as_str() == element_name {
                            label.text = text.clone();
                            found = true;
                        }
                    }
                }
                // Set text on UIButton
                for (mut btn, btn_name) in ui_queries.buttons.iter_mut() {
                    if let Some(n) = btn_name {
                        if n.as_str() == element_name {
                            btn.text = text.clone();
                            found = true;
                        }
                    }
                }
                // Set text on UITextField
                for (mut tf, tf_name) in ui_queries.textfields.iter_mut() {
                    if let Some(n) = tf_name {
                        if n.as_str() == element_name {
                            tf.text = text.clone();
                            found = true;
                        }
                    }
                }
                if found {
                    console.add(LogType::Info, format!("✅ [UI] Set text '{}' on '{}'", text, element_name));
                } else {
                    console.add(LogType::Warn, format!("⚠️ [UI] Element '{}' not found", element_name));
                }
            }
            UICommand::SetVisible { element_name, visible } => {
                let mut found = false;
                // Move off-screen to hide (temporary solution)
                for (mut rect, rect_name) in ui_queries.rects.iter_mut() {
                    if let Some(n) = rect_name {
                        if n.as_str() == element_name {
                            if !visible {
                                rect.position = Vec2::new(-10000.0, -10000.0);
                            }
                            found = true;
                        }
                    }
                }
                if found {
                    console.add(LogType::Info, format!("✅ [UI] Set visibility {} on '{}'", visible, element_name));
                } else {
                    console.add(LogType::Warn, format!("⚠️ [UI] Element '{}' not found", element_name));
                }
            }
            UICommand::SetProgress { element_name, value, max } => {
                let mut found = false;
                for (mut bar, bar_name) in ui_queries.progress_bars.iter_mut() {
                    if let Some(n) = bar_name {
                        if n.as_str() == element_name {
                            bar.value = value;
                            bar.max = max;
                            found = true;
                        }
                    }
                }
                if found {
                    console.add(LogType::Info, format!("✅ [UI] Set progress {} on '{}'", value, element_name));
                } else {
                    console.add(LogType::Warn, format!("⚠️ [UI] Element '{}' not found", element_name));
                }
            }
        }
    }
}

/// Process queued Audio commands from Python scripts
fn process_audio_commands(
    mut command_queue: ResMut<AudioCommandQueue>,
    mut audio_manager: ResMut<AudioManager>,
    mut audio_sources: Query<&mut GameAudioSource>,
    mut console: ResMut<ConsoleLogs>,
) {
    for command in command_queue.commands.drain(..) {
        match command {
            AudioCommand::PlaySound { clip, volume } => {
                audio_manager.play_sfx(&clip, volume);
                console.add(LogType::Info, format!("🔊 [Audio] Playing SFX: {} at volume {:.2}", clip, volume));
            }
            AudioCommand::PlayMusic { clip } => {
                audio_manager.play_music(&clip);
                console.add(LogType::Info, format!("🎵 [Audio] Playing music: {}", clip));
            }
            AudioCommand::StopMusic => {
                audio_manager.stop_music();
                console.add(LogType::Info, "🎵 [Audio] Music stopped".to_string());
            }
            AudioCommand::SetMasterVolume { volume } => {
                audio_manager.set_channel_volume(crate::editor::audio::AudioChannel::Master, volume.clamp(0.0, 1.0));
                console.add(LogType::Info, format!("🔊 [Audio] Master volume: {:.2}", volume));
            }
            AudioCommand::SetMusicVolume { volume } => {
                audio_manager.set_channel_volume(crate::editor::audio::AudioChannel::Music, volume.clamp(0.0, 1.0));
                console.add(LogType::Info, format!("🎵 [Audio] Music volume: {:.2}", volume));
            }
            AudioCommand::SetSfxVolume { volume } => {
                audio_manager.set_channel_volume(crate::editor::audio::AudioChannel::SFX, volume.clamp(0.0, 1.0));
                console.add(LogType::Info, format!("🔊 [Audio] SFX volume: {:.2}", volume));
            }
            AudioCommand::PlayOnEntity { entity } => {
                if let Ok(mut source) = audio_sources.get_mut(entity) {
                    source.play();
                    console.add(LogType::Info, format!("🔊 [Audio] Playing on entity {:?}", entity));
                }
            }
            AudioCommand::StopOnEntity { entity } => {
                if let Ok(mut source) = audio_sources.get_mut(entity) {
                    source.stop();
                    console.add(LogType::Info, format!("🔊 [Audio] Stopped on entity {:?}", entity));
                }
            }
            AudioCommand::PauseOnEntity { entity } => {
                if let Ok(mut source) = audio_sources.get_mut(entity) {
                    source.pause();
                    console.add(LogType::Info, format!("🔊 [Audio] Paused on entity {:?}", entity));
                }
            }
            AudioCommand::SetVolumeOnEntity { entity, volume } => {
                if let Ok(mut source) = audio_sources.get_mut(entity) {
                    source.volume = volume.clamp(0.0, 1.0);
                    console.add(LogType::Info, format!("🔊 [Audio] Set volume {:.2} on entity {:?}", volume, entity));
                }
            }
        }
    }
}

/// Process queued Save/Load commands from Python scripts
fn process_save_commands(
    mut command_queue: ResMut<SaveCommandQueue>,
    mut game_save_data: ResMut<GameSaveData>,
    mut console: ResMut<ConsoleLogs>,
) {
    for command in command_queue.commands.drain(..) {
        match command {
            SaveCommand::SaveGame { slot } => {
                // Create saves directory if it doesn't exist
                let save_dir = std::path::Path::new("saves");
                if !save_dir.exists() {
                    if let Err(e) = std::fs::create_dir_all(save_dir) {
                        console.add(LogType::Error, format!("❌ [Save] Failed to create saves directory: {}", e));
                        continue;
                    }
                }
                
                // Update timestamp (using Unix timestamp)
                game_save_data.timestamp = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs().to_string())
                    .unwrap_or_else(|_| "0".to_string());
                game_save_data.version = "1.0".to_string();
                
                // Save to file
                let save_path = format!("saves/slot_{}.json", slot);
                match serde_json::to_string_pretty(&*game_save_data) {
                    Ok(json) => {
                        match std::fs::write(&save_path, json) {
                            Ok(_) => {
                                console.add(LogType::Info, format!("💾 [Save] Game saved to slot {}", slot));
                            }
                            Err(e) => {
                                console.add(LogType::Error, format!("❌ [Save] Failed to write save file: {}", e));
                            }
                        }
                    }
                    Err(e) => {
                        console.add(LogType::Error, format!("❌ [Save] Failed to serialize save data: {}", e));
                    }
                }
            }
            SaveCommand::LoadGame { slot } => {
                let save_path = format!("saves/slot_{}.json", slot);
                match std::fs::read_to_string(&save_path) {
                    Ok(json) => {
                        match serde_json::from_str::<GameSaveData>(&json) {
                            Ok(loaded_data) => {
                                *game_save_data = loaded_data;
                                console.add(LogType::Info, format!("📂 [Load] Game loaded from slot {}", slot));
                            }
                            Err(e) => {
                                console.add(LogType::Error, format!("❌ [Load] Failed to parse save file: {}", e));
                            }
                        }
                    }
                    Err(e) => {
                        console.add(LogType::Warn, format!("⚠️ [Load] Save file not found: {}", e));
                    }
                }
            }
            SaveCommand::DeleteSave { slot } => {
                let save_path = format!("saves/slot_{}.json", slot);
                match std::fs::remove_file(&save_path) {
                    Ok(_) => {
                        console.add(LogType::Info, format!("🗑️ [Save] Deleted save slot {}", slot));
                    }
                    Err(e) => {
                        console.add(LogType::Warn, format!("⚠️ [Save] Could not delete save: {}", e));
                    }
                }
            }
            SaveCommand::SetVariable { key, value } => {
                game_save_data.variables.insert(key.clone(), value.clone());
                console.add(LogType::Info, format!("📝 [Save] Set variable '{}' = '{}'", key, value));
            }
        }
    }
}

/// Process queued Dialogue commands from Python scripts
fn process_dialogue_commands(
    mut command_queue: ResMut<DialogueCommandQueue>,
    mut dialogue_state: ResMut<DialogueState>,
    mut console: ResMut<ConsoleLogs>,
) {
    for command in command_queue.commands.drain(..) {
        match command {
            DialogueCommand::Show { text, speaker } => {
                dialogue_state.active = true;
                dialogue_state.text = text.clone();
                dialogue_state.speaker = speaker.clone();
                dialogue_state.choices.clear();
                dialogue_state.selected_choice = -1;
                if speaker.is_empty() {
                    console.add(LogType::Info, format!("💬 [Dialogue] \"{}\"", text));
                } else {
                    console.add(LogType::Info, format!("💬 [Dialogue] {}: \"{}\"", speaker, text));
                }
            }
            DialogueCommand::Hide => {
                dialogue_state.active = false;
                dialogue_state.text.clear();
                dialogue_state.speaker.clear();
                dialogue_state.choices.clear();
                dialogue_state.selected_choice = -1;
                console.add(LogType::Info, "💬 [Dialogue] Hidden".to_string());
            }
            DialogueCommand::ShowChoices { choices } => {
                dialogue_state.choices = choices.clone();
                dialogue_state.selected_choice = -1;
                let choices_str = choices.iter()
                    .enumerate()
                    .map(|(i, c)| format!("[{}] {}", i + 1, c))
                    .collect::<Vec<_>>()
                    .join(" | ");
                console.add(LogType::Info, format!("💬 [Dialogue] Choices: {}", choices_str));
            }
            DialogueCommand::SelectChoice { index } => {
                if index >= 0 && (index as usize) < dialogue_state.choices.len() {
                    dialogue_state.selected_choice = index;
                    console.add(LogType::Info, format!("💬 [Dialogue] Selected choice: {}", dialogue_state.choices[index as usize]));
                }
            }
        }
    }
}

/// Process queued Inventory commands from Python scripts
fn process_inventory_commands(
    mut command_queue: ResMut<InventoryCommandQueue>,
    mut inventory_state: ResMut<InventoryState>,
    mut console: ResMut<ConsoleLogs>,
) {
    for command in command_queue.commands.drain(..) {
        match command {
            InventoryCommand::AddItem { item, quantity } => {
                let current = inventory_state.items.get(&item).copied().unwrap_or(0);
                inventory_state.items.insert(item.clone(), current + quantity);
                console.add(LogType::Info, format!("🎒 [Inventory] Added {} x{} (total: {})", item, quantity, current + quantity));
            }
            InventoryCommand::RemoveItem { item, quantity } => {
                if let Some(current) = inventory_state.items.get_mut(&item) {
                    if *current >= quantity {
                        *current -= quantity;
                        console.add(LogType::Info, format!("🎒 [Inventory] Removed {} x{} (remaining: {})", item, quantity, *current));
                        if *current == 0 {
                            inventory_state.items.remove(&item);
                        }
                    } else {
                        console.add(LogType::Warn, format!("⚠️ [Inventory] Not enough {} (have: {}, need: {})", item, *current, quantity));
                    }
                } else {
                    console.add(LogType::Warn, format!("⚠️ [Inventory] Item '{}' not in inventory", item));
                }
            }
            InventoryCommand::ClearInventory => {
                inventory_state.items.clear();
                console.add(LogType::Info, "🎒 [Inventory] Cleared all items".to_string());
            }
        }
    }
}

/// Process queued Scene commands from Python scripts
fn process_scene_commands(
    mut command_queue: ResMut<SceneCommandQueue>,
    mut current_scene: ResMut<CurrentSceneInfo>,
    mut console: ResMut<ConsoleLogs>,
) {
    for command in command_queue.commands.drain(..) {
        match command {
            SceneCommand::LoadScene { scene_name } => {
                console.add(LogType::Info, format!("🎬 [Scene] Loading scene: {}", scene_name));
                current_scene.scene_name = scene_name;
                // Note: Actual scene loading would require integration with the scene/asset system
            }
            SceneCommand::ReloadScene => {
                console.add(LogType::Info, format!("🎬 [Scene] Reloading scene: {}", current_scene.scene_name));
                // Note: Actual scene reloading would require integration with the scene/asset system
            }
        }
    }
}

/// Process queued Particle commands from Python scripts
fn process_particle_commands(
    mut command_queue: ResMut<ParticleCommandQueue>,
    mut console: ResMut<ConsoleLogs>,
) {
    for command in command_queue.commands.drain(..) {
        match command {
            ParticleCommand::Spawn { effect, x, y, z, count } => {
                console.add(LogType::Info, format!("✨ [Particles] Spawning {} x{} at ({:.1}, {:.1}, {:.1})", effect, count, x, y, z));
                // Note: Actual particle spawning would require a particle system
            }
            ParticleCommand::EmitOnEntity { effect, entity } => {
                console.add(LogType::Info, format!("✨ [Particles] Emitting {} on entity {:?}", effect, entity));
            }
            ParticleCommand::StopOnEntity { entity } => {
                console.add(LogType::Info, format!("✨ [Particles] Stopped on entity {:?}", entity));
            }
        }
    }
}

/// Process queued Camera Effect commands from Python scripts
fn process_camera_effect_commands(
    mut command_queue: ResMut<CameraEffectCommandQueue>,
    mut effect_state: ResMut<CameraEffectState>,
    mut console: ResMut<ConsoleLogs>,
) {
    for command in command_queue.commands.drain(..) {
        match command {
            CameraEffectCommand::Shake { intensity, duration } => {
                effect_state.shake_intensity = intensity;
                effect_state.shake_duration = duration;
                effect_state.shake_timer = 0.0;
                console.add(LogType::Info, format!("📸 [Camera] Shake intensity={:.2} duration={:.2}s", intensity, duration));
            }
            CameraEffectCommand::Zoom { factor, duration } => {
                effect_state.zoom_target = factor;
                effect_state.zoom_duration = duration;
                effect_state.zoom_timer = 0.0;
                console.add(LogType::Info, format!("📸 [Camera] Zoom to {:.2}x over {:.2}s", factor, duration));
            }
            CameraEffectCommand::ResetZoom => {
                effect_state.zoom_target = 1.0;
                effect_state.zoom_duration = 0.3;
                effect_state.zoom_timer = 0.0;
                console.add(LogType::Info, "📸 [Camera] Reset zoom".to_string());
            }
            CameraEffectCommand::FadeIn { duration } => {
                effect_state.fade_target = 0.0; // Fully transparent
                effect_state.fade_duration = duration;
                effect_state.fade_timer = 0.0;
                console.add(LogType::Info, format!("📸 [Camera] Fade in over {:.2}s", duration));
            }
            CameraEffectCommand::FadeOut { duration } => {
                effect_state.fade_target = 1.0; // Fully opaque (black)
                effect_state.fade_duration = duration;
                effect_state.fade_timer = 0.0;
                console.add(LogType::Info, format!("📸 [Camera] Fade out over {:.2}s", duration));
            }
            CameraEffectCommand::Flash { r, g, b, duration } => {
                effect_state.flash_color = (r, g, b);
                effect_state.flash_alpha = 1.0;
                effect_state.flash_duration = duration;
                effect_state.flash_timer = 0.0;
                console.add(LogType::Info, format!("📸 [Camera] Flash ({:.0}, {:.0}, {:.0}) for {:.2}s", r * 255.0, g * 255.0, b * 255.0, duration));
            }
        }
    }
}

/// Apply camera effects (shake, zoom, fade) each frame
fn apply_camera_effects(
    mut effect_state: ResMut<CameraEffectState>,
    time: Res<Time>,
    mut cameras: Query<&mut Transform, With<Camera3d>>,
) {
    let dt = time.delta_seconds();
    
    // Update shake
    if effect_state.shake_timer < effect_state.shake_duration {
        effect_state.shake_timer += dt;
        let shake_amount = effect_state.shake_intensity * (1.0 - effect_state.shake_timer / effect_state.shake_duration);
        for mut transform in cameras.iter_mut() {
            // Apply random shake offset
            let shake_x = (effect_state.shake_timer * 50.0).sin() * shake_amount;
            let shake_y = (effect_state.shake_timer * 70.0).cos() * shake_amount;
            transform.translation.x += shake_x * 0.01;
            transform.translation.y += shake_y * 0.01;
        }
    }
    
    // Update zoom
    if effect_state.zoom_timer < effect_state.zoom_duration {
        effect_state.zoom_timer += dt;
        let t = (effect_state.zoom_timer / effect_state.zoom_duration).min(1.0);
        effect_state.zoom_factor = effect_state.zoom_factor + (effect_state.zoom_target - effect_state.zoom_factor) * t;
    }
    
    // Update fade
    if effect_state.fade_timer < effect_state.fade_duration {
        effect_state.fade_timer += dt;
        let t = (effect_state.fade_timer / effect_state.fade_duration).min(1.0);
        effect_state.fade_alpha = effect_state.fade_alpha + (effect_state.fade_target - effect_state.fade_alpha) * t;
    }
    
    // Update flash
    if effect_state.flash_timer < effect_state.flash_duration {
        effect_state.flash_timer += dt;
        let t = effect_state.flash_timer / effect_state.flash_duration;
        effect_state.flash_alpha = 1.0 - t;
    }
}

/// Process queued Debug Draw commands from Python scripts
fn process_debug_draw_commands(
    mut debug_queue: ResMut<DebugDrawQueue>,
    mut console: ResMut<ConsoleLogs>,
    time: Res<Time>,
    mut gizmos: Gizmos,
) {
    let dt = time.delta_seconds();
    let mut should_clear = false;
    let mut new_persistent: Vec<(DebugDrawCommand, f32)> = Vec::new();
    
    // Process new commands
    for command in debug_queue.commands.drain(..) {
        match &command {
            DebugDrawCommand::Line { start, end, color, duration } => {
                gizmos.line(*start, *end, *color);
                if *duration > 0.0 {
                    new_persistent.push((command.clone(), *duration));
                }
                console.add(LogType::Info, format!("🔍 [Debug] Line ({:.1},{:.1},{:.1}) to ({:.1},{:.1},{:.1})", 
                    start.x, start.y, start.z, end.x, end.y, end.z));
            }
            DebugDrawCommand::Box { center, size, color, duration } => {
                gizmos.cuboid(
                    Transform::from_translation(*center).with_scale(*size),
                    *color
                );
                if *duration > 0.0 {
                    new_persistent.push((command.clone(), *duration));
                }
            }
            DebugDrawCommand::Sphere { center, radius, color, duration } => {
                gizmos.sphere(*center, Quat::IDENTITY, *radius, *color);
                if *duration > 0.0 {
                    new_persistent.push((command.clone(), *duration));
                }
            }
            DebugDrawCommand::Circle { center, radius, color, duration } => {
                gizmos.circle(*center, Dir3::Y, *radius, *color);
                if *duration > 0.0 {
                    new_persistent.push((command.clone(), *duration));
                }
            }
            DebugDrawCommand::Clear => {
                should_clear = true;
                console.add(LogType::Info, "🔍 [Debug] Cleared all debug shapes".to_string());
            }
        }
    }
    
    // Handle clear after the loop
    if should_clear {
        debug_queue.persistent.clear();
    }
    
    // Add new persistent items
    debug_queue.persistent.extend(new_persistent);
    
    // Draw persistent shapes and update timers
    debug_queue.persistent.retain_mut(|(cmd, remaining)| {
        *remaining -= dt;
        if *remaining > 0.0 {
            match cmd {
                DebugDrawCommand::Line { start, end, color, .. } => {
                    gizmos.line(*start, *end, *color);
                }
                DebugDrawCommand::Box { center, size, color, .. } => {
                    gizmos.cuboid(Transform::from_translation(*center).with_scale(*size), *color);
                }
                DebugDrawCommand::Sphere { center, radius, color, .. } => {
                    gizmos.sphere(*center, Quat::IDENTITY, *radius, *color);
                }
                DebugDrawCommand::Circle { center, radius, color, .. } => {
                    gizmos.circle(*center, Dir3::Y, *radius, *color);
                }
                _ => {}
            }
            true
        } else {
            false
        }
    });
}

/// Process queued Pool commands from Python scripts
fn process_pool_commands(
    mut command_queue: ResMut<PoolCommandQueue>,
    mut object_pool: ResMut<ObjectPool>,
    mut console: ResMut<ConsoleLogs>,
) {
    for command in command_queue.commands.drain(..) {
        match command {
            PoolCommand::Get { pool_name } => {
                let maybe_entity = object_pool.pools.get_mut(&pool_name).and_then(|p| p.pop());
                if let Some(entity) = maybe_entity {
                    let remaining = object_pool.pools.get(&pool_name).map(|p| p.len()).unwrap_or(0);
                    object_pool.active.insert(entity, pool_name.clone());
                    console.add(LogType::Info, format!("🔄 [Pool] Got entity from pool '{}' ({} remaining)", pool_name, remaining));
                } else if object_pool.pools.contains_key(&pool_name) {
                    console.add(LogType::Warn, format!("⚠️ [Pool] Pool '{}' is empty", pool_name));
                } else {
                    console.add(LogType::Warn, format!("⚠️ [Pool] Pool '{}' does not exist", pool_name));
                }
            }
            PoolCommand::Release { entity } => {
                if let Some(pool_name) = object_pool.active.remove(&entity) {
                    object_pool.pools.entry(pool_name.clone()).or_default().push(entity);
                    console.add(LogType::Info, format!("🔄 [Pool] Released entity back to pool '{}'", pool_name));
                }
            }
            PoolCommand::Prewarm { pool_name, count } => {
                console.add(LogType::Info, format!("🔄 [Pool] Prewarm '{}' x{} (not implemented - requires prefab system)", pool_name, count));
                // Actual implementation would spawn entities and add to pool
            }
            PoolCommand::Clear { pool_name } => {
                if let Some(pool) = object_pool.pools.get_mut(&pool_name) {
                    let count = pool.len();
                    pool.clear();
                    console.add(LogType::Info, format!("🔄 [Pool] Cleared pool '{}' ({} entities)", pool_name, count));
                }
            }
        }
    }
}

fn handle_ui_interactions(
    mut events: EventReader<UIInteractionEvent>,
    mut script_state: ResMut<ScriptState>,
    mut console: ResMut<ConsoleLogs>,
) {
    for event in events.read() {
        script_state.ui_events.push(event.clone());
        console.add(LogType::Info, format!("UI Interaction: {} -> {}", event.element_name, event.function_name));
    }
}

fn clear_ui_events(mut script_state: ResMut<ScriptState>) {
    script_state.ui_events.clear();
}

/// Runtime state for scripts
#[derive(Resource, Default)]
pub struct ScriptState {
    pub variables: HashMap<String, ScriptValue>,
    pub timers: HashMap<usize, f32>,
    pub do_once_flags: HashMap<usize, bool>,
    pub flip_flop_state: HashMap<usize, bool>,
    pub delay_timers: HashMap<usize, f32>,
    pub first_frame: bool,
    pub entity_first_frames: HashMap<Entity, bool>,
    /// Track which entities have had their @start functions called
    pub python_started: HashSet<Entity>,
    /// Python timer accumulators per entity: entity -> (interval -> accumulated_time)
    pub python_timers: HashMap<Entity, HashMap<String, f32>>,
    /// Simulated velocities for entities without RigidBody
    pub simulated_velocities: HashMap<Entity, Vec3>,
    pub ui_events: Vec<UIInteractionEvent>,
    /// Store outputs from action nodes: (node_id, pin_index) -> Value
    pub node_outputs: HashMap<(usize, usize), ScriptValue>,
}

#[derive(SystemParam)]
pub struct Physics2DQueries<'w, 's> {
    pub velocities: Query<'w, 's, &'static mut rapier2d::Velocity>,
    pub external_forces: Query<'w, 's, &'static mut rapier2d::ExternalForce>,
    pub external_impulses: Query<'w, 's, &'static mut rapier2d::ExternalImpulse>,
}

#[derive(SystemParam)]
pub struct UIQueries<'w, 's> {
    pub labels: Query<'w, 's, (&'static mut UILabel, Option<&'static Name>)>,
    pub buttons: Query<'w, 's, (&'static mut UIButton, Option<&'static Name>)>,
    pub rects: Query<'w, 's, (&'static mut UIRect, Option<&'static Name>)>,
    pub textfields: Query<'w, 's, (&'static mut UITextField, Option<&'static Name>)>,
    pub progress_bars: Query<'w, 's, (&'static mut UIProgressBar, Option<&'static Name>)>,
}

#[derive(SystemParam)]
pub struct Components2DQueries<'w, 's> {
    pub controllers: Query<'w, 's, &'static mut crate::game::PlayerController2D>,
    pub cameras: Query<'w, 's, &'static mut crate::game::CameraFollow2D>,
    pub parallax: Query<'w, 's, &'static mut crate::game::ParallaxLayer>,
    pub anim_states: Query<'w, 's, &'static mut crate::game::AnimationStateMachine>,
}

#[derive(SystemParam)]
pub struct ScriptSystemParams<'w, 's> {
    pub meshes: ResMut<'w, Assets<Mesh>>,
    pub materials: ResMut<'w, Assets<StandardMaterial>>,
    pub animators: Query<'w, 's, &'static mut AnimatorController>,
    pub rapier_context: Res<'w, RapierContext>,
    pub ui_command_queue: ResMut<'w, UICommandQueue>,
    pub audio_command_queue: ResMut<'w, AudioCommandQueue>,
    pub save_command_queue: ResMut<'w, SaveCommandQueue>,
    pub game_save_data: ResMut<'w, GameSaveData>,
    pub dialogue_command_queue: ResMut<'w, DialogueCommandQueue>,
    pub inventory_command_queue: ResMut<'w, InventoryCommandQueue>,
    pub scene_command_queue: ResMut<'w, SceneCommandQueue>,
    pub inventory_state: Res<'w, InventoryState>,
    pub dialogue_state: Res<'w, DialogueState>,
    pub particle_command_queue: ResMut<'w, ParticleCommandQueue>,
    pub camera_effect_command_queue: ResMut<'w, CameraEffectCommandQueue>,
    pub debug_draw_queue: ResMut<'w, DebugDrawQueue>,
    pub pool_command_queue: ResMut<'w, PoolCommandQueue>,
}

/// Enum for UI commands from Python scripts
#[derive(Clone, Debug)]
pub enum UICommand {
    SetText { element_name: String, text: String },
    SetVisible { element_name: String, visible: bool },
    SetProgress { element_name: String, value: f32, max: f32 },
}

/// Resource to queue UI commands from Python scripts
#[derive(Resource, Default)]
pub struct UICommandQueue {
    pub commands: Vec<UICommand>,
}

/// Enum for Audio commands from Python scripts
#[derive(Clone, Debug)]
pub enum AudioCommand {
    PlaySound { clip: String, volume: f32 },
    PlayMusic { clip: String },
    StopMusic,
    SetMasterVolume { volume: f32 },
    SetMusicVolume { volume: f32 },
    SetSfxVolume { volume: f32 },
    PlayOnEntity { entity: Entity },
    StopOnEntity { entity: Entity },
    PauseOnEntity { entity: Entity },
    SetVolumeOnEntity { entity: Entity, volume: f32 },
}

/// Resource to queue Audio commands from Python scripts
#[derive(Resource, Default)]
pub struct AudioCommandQueue {
    pub commands: Vec<AudioCommand>,
}

/// Enum for Save/Load commands from Python scripts
#[derive(Clone, Debug)]
pub enum SaveCommand {
    SaveGame { slot: u32 },
    LoadGame { slot: u32 },
    DeleteSave { slot: u32 },
    SetVariable { key: String, value: String },
}

/// Resource to queue Save commands from Python scripts
#[derive(Resource, Default)]
pub struct SaveCommandQueue {
    pub commands: Vec<SaveCommand>,
}

/// Resource to store game save data (variables, etc.)
#[derive(Resource, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct GameSaveData {
    pub variables: HashMap<String, String>,
    pub timestamp: String,
    pub version: String,
}

// ============================================================================
// DIALOGUE SYSTEM
// ============================================================================

/// Resource to store dialogue state
#[derive(Resource, Default, Clone)]
pub struct DialogueState {
    pub active: bool,
    pub text: String,
    pub speaker: String,
    pub choices: Vec<String>,
    pub selected_choice: i32,  // -1 = no choice made
}

/// Enum for Dialogue commands from Python scripts
#[derive(Clone, Debug)]
pub enum DialogueCommand {
    Show { text: String, speaker: String },
    Hide,
    ShowChoices { choices: Vec<String> },
    SelectChoice { index: i32 },
}

/// Resource to queue Dialogue commands from Python scripts
#[derive(Resource, Default)]
pub struct DialogueCommandQueue {
    pub commands: Vec<DialogueCommand>,
}

// ============================================================================
// INVENTORY SYSTEM
// ============================================================================

/// Resource to store inventory state
#[derive(Resource, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct InventoryState {
    pub items: HashMap<String, u32>,
}

/// Enum for Inventory commands from Python scripts
#[derive(Clone, Debug)]
pub enum InventoryCommand {
    AddItem { item: String, quantity: u32 },
    RemoveItem { item: String, quantity: u32 },
    ClearInventory,
}

/// Resource to queue Inventory commands from Python scripts
#[derive(Resource, Default)]
pub struct InventoryCommandQueue {
    pub commands: Vec<InventoryCommand>,
}

// ============================================================================
// SCENE MANAGEMENT
// ============================================================================

/// Enum for Scene commands from Python scripts
#[derive(Clone, Debug)]
pub enum SceneCommand {
    LoadScene { scene_name: String },
    ReloadScene,
}

/// Resource to queue Scene commands from Python scripts
#[derive(Resource, Default)]
pub struct SceneCommandQueue {
    pub commands: Vec<SceneCommand>,
}

/// Resource to store current scene info
#[derive(Resource, Default, Clone)]
pub struct CurrentSceneInfo {
    pub scene_name: String,
}

// ============================================================================
// PARTICLE EFFECTS
// ============================================================================

/// Enum for Particle commands from Python scripts
#[derive(Clone, Debug)]
pub enum ParticleCommand {
    Spawn { effect: String, x: f32, y: f32, z: f32, count: u32 },
    EmitOnEntity { effect: String, entity: Entity },
    StopOnEntity { entity: Entity },
}

/// Resource to queue Particle commands from Python scripts
#[derive(Resource, Default)]
pub struct ParticleCommandQueue {
    pub commands: Vec<ParticleCommand>,
}

// ============================================================================
// CAMERA EFFECTS
// ============================================================================

/// Resource to store camera effect state
#[derive(Resource, Clone)]
pub struct CameraEffectState {
    pub shake_intensity: f32,
    pub shake_duration: f32,
    pub shake_timer: f32,
    pub zoom_factor: f32,
    pub zoom_target: f32,
    pub zoom_duration: f32,
    pub zoom_timer: f32,
    pub fade_alpha: f32,
    pub fade_target: f32,
    pub fade_duration: f32,
    pub fade_timer: f32,
    pub flash_alpha: f32,
    pub flash_color: (f32, f32, f32),
    pub flash_duration: f32,
    pub flash_timer: f32,
}

impl Default for CameraEffectState {
    fn default() -> Self {
        Self {
            shake_intensity: 0.0,
            shake_duration: 0.0,
            shake_timer: 0.0,
            zoom_factor: 1.0,
            zoom_target: 1.0,
            zoom_duration: 0.0,
            zoom_timer: 0.0,
            fade_alpha: 0.0,
            fade_target: 0.0,
            fade_duration: 0.0,
            fade_timer: 0.0,
            flash_alpha: 0.0,
            flash_color: (1.0, 1.0, 1.0),
            flash_duration: 0.0,
            flash_timer: 0.0,
        }
    }
}

/// Enum for Camera Effect commands from Python scripts
#[derive(Clone, Debug)]
pub enum CameraEffectCommand {
    Shake { intensity: f32, duration: f32 },
    Zoom { factor: f32, duration: f32 },
    ResetZoom,
    FadeIn { duration: f32 },
    FadeOut { duration: f32 },
    Flash { r: f32, g: f32, b: f32, duration: f32 },
}

/// Resource to queue Camera Effect commands from Python scripts
#[derive(Resource, Default)]
pub struct CameraEffectCommandQueue {
    pub commands: Vec<CameraEffectCommand>,
}

// ============================================================================
// DEBUG DRAWING
// ============================================================================

/// Debug draw shape types
#[derive(Clone, Debug)]
pub enum DebugDrawCommand {
    Line { start: Vec3, end: Vec3, color: Color, duration: f32 },
    Box { center: Vec3, size: Vec3, color: Color, duration: f32 },
    Sphere { center: Vec3, radius: f32, color: Color, duration: f32 },
    Circle { center: Vec3, radius: f32, color: Color, duration: f32 },
    Clear,
}

/// Resource to queue Debug Draw commands from Python scripts
#[derive(Resource, Default)]
pub struct DebugDrawQueue {
    pub commands: Vec<DebugDrawCommand>,
    pub persistent: Vec<(DebugDrawCommand, f32)>, // (command, remaining_time)
}

// ============================================================================
// OBJECT POOLING
// ============================================================================

/// Resource to manage object pools
#[derive(Resource, Default)]
pub struct ObjectPool {
    pub pools: HashMap<String, Vec<Entity>>,
    pub active: HashMap<Entity, String>, // Track which pool an entity belongs to
}

/// Enum for Object Pool commands from Python scripts
#[derive(Clone, Debug)]
pub enum PoolCommand {
    Get { pool_name: String },
    Release { entity: Entity },
    Prewarm { pool_name: String, count: u32 },
    Clear { pool_name: String },
}

/// Resource to queue Pool commands from Python scripts
#[derive(Resource, Default)]
pub struct PoolCommandQueue {
    pub commands: Vec<PoolCommand>,
}

/// Context passed during script execution
pub struct ScriptContext<'a> {
    pub delta_time: f32,
    pub elapsed_time: f32,
    pub keyboard: &'a ButtonInput<KeyCode>,
    pub mouse: &'a ButtonInput<MouseButton>,
    pub target_entity: Option<Entity>,
    pub console: &'a mut ConsoleLogs,
    pub state: &'a mut ScriptState,
}

// Execute the global NodeGraph (for testing/development)
fn execute_global_scripts(
    node_graph: Res<NodeGraph>,
    mut console: ResMut<ConsoleLogs>,
    mut script_state: ResMut<ScriptState>,
    time: Res<Time>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    editor_state: Res<EditorState>,
    mut transforms: Query<(&mut Transform, Option<&Name>)>,
    mut velocities: Query<&mut Velocity>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut animator_query: Query<&mut AnimatorController>,
    rapier_context: Res<RapierContext>,
) {
    if node_graph.nodes.is_empty() {
        return;
    }

    let mut context = ScriptContext {
        delta_time: time.delta_seconds(),
        elapsed_time: time.elapsed_seconds(),
        keyboard: &keyboard,
        mouse: &mouse,
        target_entity: editor_state.selected_entity,
        console: &mut console,
        state: &mut script_state,
    };

    // Execute event nodes
    execute_graph_events(
        &node_graph,
        &mut context,
        &mut transforms,
        &mut velocities,
        &mut commands,
        &mut meshes,
        &mut materials,
        &mut animator_query,
        &rapier_context,
    );
}

// Python-exposed raycast function
fn py_raycast(args: vm::function::FuncArgs, vm: &vm::VirtualMachine) -> vm::PyResult {
    let args_vec = args.args;
    if args_vec.len() < 7 {
        return Err(vm.new_type_error("raycast() takes at least 7 arguments (ox, oy, oz, dx, dy, dz, max_dist)".to_string()));
    }

    let ox = args_vec[0].try_float(vm)?.to_f64() as f32;
    let oy = args_vec[1].try_float(vm)?.to_f64() as f32;
    let oz = args_vec[2].try_float(vm)?.to_f64() as f32;
    let dx = args_vec[3].try_float(vm)?.to_f64() as f32;
    let dy = args_vec[4].try_float(vm)?.to_f64() as f32;
    let dz = args_vec[5].try_float(vm)?.to_f64() as f32;
    let max_dist = args_vec[6].try_float(vm)?.to_f64() as f32;

    let origin = Vec3::new(ox, oy, oz);
    let direction = Vec3::new(dx, dy, dz).normalize_or_zero();

    let mut result = None;

    CURRENT_RAPIER_CONTEXT.with(|ctx_cell| {
        if let Some(ctx) = *ctx_cell.borrow() {
            if let Some((entity, toi)) = ctx.cast_ray(
                origin,
                direction,
                max_dist,
                true,
                QueryFilter::default(),
            ) {
                let hit_point = origin + direction * toi;
                // Return (hit=True, entity_bits, px, py, pz)
                result = Some((true, entity.to_bits(), hit_point.x, hit_point.y, hit_point.z));
            }
        }
    });

    if let Some((hit, e_bits, px, py, pz)) = result {
        Ok(vm.ctx.new_tuple(vec![
            vm.ctx.new_bool(hit).into(),
            vm.ctx.new_int(e_bits).into(),
            vm.ctx.new_float(px as f64).into(),
            vm.ctx.new_float(py as f64).into(),
            vm.ctx.new_float(pz as f64).into(),
        ]).into())
    } else {
        Ok(vm.ctx.none())
    }
}

// Execute scripts attached to entities via EntityScript component
fn execute_entity_scripts(
    script_query: Query<(Entity, &EntityScript)>,
    script_registry: Res<ScriptRegistry>,
    mut console: ResMut<ConsoleLogs>,
    mut script_state: ResMut<ScriptState>,
    time: Res<Time>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut transforms: Query<(&mut Transform, Option<&Name>)>,
    mut velocities: Query<&mut Velocity>,
    mut velocities_2d: Physics2DQueries,
    mut components_2d: Components2DQueries,
    mut ui_queries: UIQueries,
    mut commands: Commands,
    mut script_params: ScriptSystemParams,
    mut collision_events: EventReader<CollisionEvent>,
    interpreter: NonSend<ScriptInterpreter>,
) {
    // Pre-process collision events
    let mut entity_collisions: HashMap<Entity, Vec<(String, Entity)>> = HashMap::new();
    for event in collision_events.read() {
        match event {
            CollisionEvent::Started(e1, e2, _) => {
                entity_collisions.entry(*e1).or_default().push(("enter".to_string(), *e2));
                entity_collisions.entry(*e2).or_default().push(("enter".to_string(), *e1));
            }
            CollisionEvent::Stopped(e1, e2, _) => {
                entity_collisions.entry(*e1).or_default().push(("exit".to_string(), *e2));
                entity_collisions.entry(*e2).or_default().push(("exit".to_string(), *e1));
            }
        }
    }

    for (entity, entity_script) in script_query.iter() {
        // === Simulated Physics for objects without RigidBody ===
        if let Some(vel) = script_state.simulated_velocities.get_mut(&entity) {
            // Only apply if no real physics
            if velocities.get(entity).is_err() {
                // Apply Gravity
                vel.y -= 9.81 * time.delta_seconds();
                
                // Apply Velocity to Transform
                if let Ok((mut transform, _)) = transforms.get_mut(entity) {
                    transform.translation += *vel * time.delta_seconds();
                    
                    // Simple ground collision (y=0)
                    if transform.translation.y < 0.5 {
                        transform.translation.y = 0.5;
                        vel.y = 0.0;
                        // Friction
                        vel.x *= 0.9;
                        vel.z *= 0.9;
                    }
                }
            }
        }

        if !entity_script.enabled {
            continue;
        }

        if let Some(script_id) = entity_script.script_id {
            if let Some(script_asset) = script_registry.get_script(script_id) {
                match script_asset.script_type {
                    ScriptType::Visual => {
                        let mut context = ScriptContext {
                            delta_time: time.delta_seconds(),
                            elapsed_time: time.elapsed_seconds(),
                            keyboard: &keyboard,
                            mouse: &mouse,
                            target_entity: Some(entity),
                            console: &mut console,
                            state: &mut script_state,
                        };

                        execute_graph_events(
                            &script_asset.graph,
                            &mut context,
                            &mut transforms,
                            &mut velocities,
                            &mut commands,

                            &mut script_params.meshes,
                            &mut script_params.materials,
                            &mut script_params.animators,
                            &script_params.rapier_context,
                        );
                    }
                    ScriptType::Python => {
                        // Python decorator-based execution system
                        // Each frame: re-register decorators, call @start on first frame,
                        // call @update every frame, check @keypressed

                        let has_started = script_state.python_started.contains(&entity);
                        let delta_time = time.delta_seconds();

                        // Get entity's current Transform
                        let (entity_pos, entity_rot, entity_scale) =
                            if let Ok((transform, _)) = transforms.get(entity) {
                                let euler = transform.rotation.to_euler(bevy::math::EulerRot::XYZ);
                                (
                                    transform.translation,
                                    Vec3::new(
                                        euler.0.to_degrees(),
                                        euler.1.to_degrees(),
                                        euler.2.to_degrees(),
                                    ),
                                    transform.scale,
                                )
                            } else {
                                (Vec3::ZERO, Vec3::ZERO, Vec3::ONE)
                            };

                        // Get entity's velocity if it has physics
                        // Get entity's velocity if it has physics, otherwise check simulated
                        let entity_vel = if let Ok(velocity) = velocities.get(entity) {
                            velocity.linvel
                        } else if let Ok(velocity_2d) = velocities_2d.velocities.get(entity) {
                            Vec3::new(velocity_2d.linvel.x, velocity_2d.linvel.y, 0.0)
                        } else {
                            script_state.simulated_velocities.get(&entity).cloned().unwrap_or(Vec3::ZERO)
                        };

                        // Define all supported keys
                        let all_keys = [
                            (KeyCode::KeyW, "w"),
                            (KeyCode::KeyA, "a"),
                            (KeyCode::KeyS, "s"),
                            (KeyCode::KeyD, "d"),
                            (KeyCode::KeyE, "e"),
                            (KeyCode::KeyQ, "q"),
                            (KeyCode::KeyR, "r"),
                            (KeyCode::KeyF, "f"),
                            (KeyCode::Space, "space"),
                            (KeyCode::Enter, "enter"),
                            (KeyCode::ArrowUp, "up"),
                            (KeyCode::ArrowDown, "down"),
                            (KeyCode::ArrowLeft, "left"),
                            (KeyCode::ArrowRight, "right"),
                            (KeyCode::Escape, "escape"),
                            (KeyCode::Tab, "tab"),
                            (KeyCode::ShiftLeft, "shift"),
                            (KeyCode::ControlLeft, "ctrl"),
                            (KeyCode::Digit1, "1"),
                            (KeyCode::Digit2, "2"),
                            (KeyCode::Digit3, "3"),
                            (KeyCode::Digit4, "4"),
                            (KeyCode::Digit5, "5"),
                            (KeyCode::Digit6, "6"),
                            (KeyCode::Digit7, "7"),
                            (KeyCode::Digit8, "8"),
                            (KeyCode::Digit9, "9"),
                            (KeyCode::Digit0, "0"),
                        ];

                        // Get keys that are currently pressed for @keypressed
                        let pressed_keys: Vec<String> = all_keys
                            .iter()
                            .filter(|(k, _)| keyboard.just_pressed(*k))
                            .map(|(_, s)| s.to_string())
                            .collect();

                        // Get keys that were just released for @keyreleased
                        let released_keys: Vec<String> = all_keys
                            .iter()
                            .filter(|(k, _)| keyboard.just_released(*k))
                            .map(|(_, s)| s.to_string())
                            .collect();

                        // Get mouse buttons clicked
                        let mouse_clicks: Vec<String> = [
                            (MouseButton::Left, "left"),
                            (MouseButton::Right, "right"),
                            (MouseButton::Middle, "middle"),
                        ]
                        .iter()
                        .filter(|(b, _)| mouse.just_pressed(*b))
                        .map(|(_, s)| s.to_string())
                        .collect();

                        // Store spawn/destroy commands for processing outside closure
                        let spawn_commands: std::cell::RefCell<Vec<(String, f32, f32, f32)>> = std::cell::RefCell::new(Vec::new());
                        let should_destroy = std::cell::RefCell::new(false);
                

                        // Set thread-local RapierContext for Python access
                        // SAFETY: We are in a single-threaded system (NonSend<ScriptInterpreter>)
                        // and the reference is only valid for the duration of this system execution.
                        // We clear it immediately after.
                        let ctx_ref: &'static RapierContext = unsafe { 
                            std::mem::transmute(&*script_params.rapier_context) 
                        };
                        CURRENT_RAPIER_CONTEXT.with(|ctx| *ctx.borrow_mut() = Some(ctx_ref));

                        interpreter.interpreter.enter(|vm| {
                            let scope = vm.new_scope_with_builtins();

                            // Register raycast function
                            let raycast_func = vm.ctx.new_method_def(
                                "raycast_internal",
                                py_raycast,
                                PyMethodFlags::empty(),
                                None,
                            );
                            scope.globals.set_item("__raycast_internal__", raycast_func.into(), vm).unwrap();

                            // Decorator framework code - pass whether this is first frame
                            // Note: Python uses True/False, Rust uses true/false
                            let is_first_frame_str = if !has_started { "True" } else { "False" };

                            // Get 2D Component values
                            let (
                                controller_speed, controller_jump, controller_grounded,
                                camera_offset_x, camera_offset_y, camera_smooth,
                                parallax_speed_x, parallax_speed_y,
                                anim_state
                            ) = {
                                let speed = if let Ok(c) = components_2d.controllers.get(entity) { c.speed } else { 0.0 };
                                let jump = if let Ok(c) = components_2d.controllers.get(entity) { c.jump_force } else { 0.0 };
                                let grounded = if let Ok(c) = components_2d.controllers.get(entity) { c.is_grounded } else { false };
                                
                                let (cam_x, cam_y, cam_smooth) = if let Ok(c) = components_2d.cameras.get(entity) {
                                    (c.offset.x, c.offset.y, c.smooth_speed)
                                } else { (0.0, 0.0, 0.0) };

                                let (para_x, para_y) = if let Ok(p) = components_2d.parallax.get(entity) {
                                    (p.speed_multiplier.x, p.speed_multiplier.y)
                                } else { (0.0, 0.0) };

                                let anim = if let Ok(a) = components_2d.anim_states.get(entity) {
                                    a.current_state.clone()
                                } else { "".to_string() };

                                (speed, jump, grounded, cam_x, cam_y, cam_smooth, para_x, para_y, anim)
                            };

                            let decorator_code = format!(
                                r#"
# === Python Scripting Framework for 3D Game Engine ===
# This provides a complete API matching visual script nodes

# Math constants (no import needed)
PI = 3.141592653589793
E = 2.718281828459045

# === Internal State ===
__output__ = []
__commands__ = []  # Commands to execute in Rust
__start_funcs__ = []
__update_funcs__ = []
__fixed_update_funcs__ = []
__keypressed_funcs__ = {{}}
__keyreleased_funcs__ = {{}}
__mouseclick_funcs__ = {{}}
__timer_funcs__ = {{}}
__collision_enter_funcs__ = []
__collision_exit_funcs__ = []
__trigger_enter_funcs__ = []
__save_vars__ = {save_vars}
__dialogue_choice__ = {dialogue_choice}
__dialogue_active__ = {dialogue_active}
__inventory_items__ = {inventory_items}
__current_scene__ = "{current_scene}"

__is_first_frame__ = {is_first}
__delta_time__ = {dt}
__elapsed_time__ = {elapsed}
__seed__ = 12345  # Random seed

# === Entity Transform (REAL values from Bevy) ===
__entity_pos_x__ = {pos_x}
__entity_pos_y__ = {pos_y}
__entity_pos_z__ = {pos_z}
__entity_rot_x__ = {rot_x}
__entity_rot_y__ = {rot_y}
__entity_rot_z__ = {rot_z}
__entity_scale_x__ = {scale_x}
__entity_scale_y__ = {scale_y}
__entity_scale_z__ = {scale_z}
__entity_vel_x__ = {vel_x}
__entity_vel_y__ = {vel_y}
__entity_vel_z__ = {vel_z}
__controller_speed__ = {ctrl_speed}
__controller_jump__ = {ctrl_jump}
__controller_grounded__ = {ctrl_grounded}
__camera_offset_x__ = {cam_x}
__camera_offset_y__ = {cam_y}
__camera_smooth__ = {cam_smooth}
__parallax_speed_x__ = {para_x}
__parallax_speed_y__ = {para_y}
__anim_state__ = "{anim_state}""#,
                                is_first = is_first_frame_str,
                                dt = delta_time,
                                elapsed = time.elapsed_seconds(),
                                pos_x = entity_pos.x,
                                pos_y = entity_pos.y,
                                pos_z = entity_pos.z,
                                rot_x = entity_rot.x,
                                rot_y = entity_rot.y,
                                rot_z = entity_rot.z,
                                scale_x = entity_scale.x,
                                scale_y = entity_scale.y,
                                scale_z = entity_scale.z,
                                vel_x = entity_vel.x,
                                vel_y = entity_vel.y,
                                vel_z = entity_vel.z,
                                ctrl_speed = controller_speed,
                                ctrl_jump = controller_jump,
                                ctrl_grounded = if controller_grounded { "True" } else { "False" },
                                cam_x = camera_offset_x,
                                cam_y = camera_offset_y,
                                cam_smooth = camera_smooth,
                                para_x = parallax_speed_x,
                                para_y = parallax_speed_y,
                                anim_state = anim_state,
                                save_vars = {
                                    // Build Python dict string from GameSaveData
                                    let vars = &script_params.game_save_data.variables;
                                    if vars.is_empty() {
                                        "{}".to_string()
                                    } else {
                                        let pairs: Vec<String> = vars.iter()
                                            .map(|(k, v)| format!("\"{}\": \"{}\"", k, v.replace("\"", "\\\"")))
                                            .collect();
                                        format!("{{{}}}", pairs.join(", "))
                                    }
                                },
                                dialogue_choice = script_params.dialogue_state.selected_choice,
                                dialogue_active = if script_params.dialogue_state.active { "True" } else { "False" },
                                inventory_items = {
                                    // Build Python dict string from InventoryState
                                    let items = &script_params.inventory_state.items;
                                    if items.is_empty() {
                                        "{}".to_string()
                                    } else {
                                        let pairs: Vec<String> = items.iter()
                                            .map(|(k, v)| format!("\"{}\": {}", k, v))
                                            .collect();
                                        format!("{{{}}}", pairs.join(", "))
                                    }
                                },
                                current_scene = "", // Scene name would come from CurrentSceneInfo
                            );

                            // Inject UI events
                            // Inject UI events (Clicks)
                            let ui_clicks_str = script_state.ui_events.iter()
                                .filter(|e| matches!(e.interaction_type, InteractionType::Click))
                                .map(|e| format!("'{}'", e.function_name))
                                .collect::<Vec<_>>().join(",");
                            
                            // Inject UI events (Hovers)
                            let ui_hovers_str = script_state.ui_events.iter()
                                .filter(|e| matches!(e.interaction_type, InteractionType::Hover))
                                .map(|e| format!("'{}'", e.function_name))
                                .collect::<Vec<_>>().join(",");
                            
                            let ui_event_code = format!(
                                r#"
__ui_clicks__ = [{}]
for func_name in __ui_clicks__:
    if func_name in locals():
        locals()[func_name]()
    elif func_name in globals():
        globals()[func_name]()

__ui_hovers__ = [{}]
for func_name in __ui_hovers__:
    if func_name in locals():
        locals()[func_name]()
    elif func_name in globals():
        globals()[func_name]()
"#,
                                ui_clicks_str,
                                ui_hovers_str
                            );

                            let full_code = format!("{}{}{}", decorator_code, script_asset.python_code, ui_event_code);

                            // Rest of Python code (continued)
                            let decorator_code2 = r#"

# === Built-in Variables ===
delta_time = __delta_time__
elapsed_time = __elapsed_time__

# === Console Output ===
def print(*args, sep=' ', end='\n'):
    """Imprime texto en la consola del editor"""
    __output__.append(sep.join(str(a) for a in args) + end)

def log(message):
    """Registra un mensaje en la consola"""
    print(f"[LOG] {{message}}")

def warn(message):
    """Registra una advertencia"""
    print(f"[WARN] {{message}}")

def error(message):
    """Registra un error"""
    print(f"[ERROR] {{message}}")

# ============================================
# EVENT DECORATORS
# ============================================

def start(func):
    """Se ejecuta UNA VEZ cuando el juego inicia"""
    __start_funcs__.append(func)
    return func

def update(func):
    """Se ejecuta CADA FRAME del juego"""
    __update_funcs__.append(func)
    return func

def fixed_update(func):
    """Se ejecuta a tasa fija de física (60 FPS)"""
    __fixed_update_funcs__.append(func)
    return func

def keypressed(key):
    """Se ejecuta cuando se PRESIONA una tecla
    Teclas: w,a,s,d,e,q,r,f,space,enter,up,down,left,right,escape,tab,shift,ctrl,0-9"""
    def decorator(func):
        if key not in __keypressed_funcs__:
            __keypressed_funcs__[key] = []
        __keypressed_funcs__[key].append(func)
        return func
    return decorator

def keyreleased(key):
    """Se ejecuta cuando se SUELTA una tecla"""
    def decorator(func):
        if key not in __keyreleased_funcs__:
            __keyreleased_funcs__[key] = []
        __keyreleased_funcs__[key].append(func)
        return func
    return decorator

def mouseclick(button):
    """Se ejecuta con clic del mouse. Botones: left, right, middle"""
    def decorator(func):
        if button not in __mouseclick_funcs__:
            __mouseclick_funcs__[button] = []
        __mouseclick_funcs__[button].append(func)
        return func
    return decorator

def timer(interval):
    """Se ejecuta cada N segundos"""
    def decorator(func):
        key = str(interval)
        if key not in __timer_funcs__:
            __timer_funcs__[key] = []
        __timer_funcs__[key].append(func)
        return func
    return decorator

def collision_enter(func):
    """Se ejecuta cuando INICIA colisión. Recibe: other_entity"""
    __collision_enter_funcs__.append(func)
    return func

def collision_exit(func):
    """Se ejecuta cuando TERMINA colisión. Recibe: other_entity"""
    __collision_exit_funcs__.append(func)
    return func

def trigger_enter(func):
    """Se ejecuta al ENTRAR en trigger. Recibe: trigger_entity"""
    __trigger_enter_funcs__.append(func)
    return func

# ============================================
# VECTOR3 CLASS
# ============================================

class Vector3:
    """Vector 3D para posiciones, rotaciones y escalas"""
    def __init__(self, x=0.0, y=0.0, z=0.0):
        self.x = float(x)
        self.y = float(y)
        self.z = float(z)
    
    def __repr__(self):
        return f"Vector3({{self.x}}, {{self.y}}, {{self.z}})"
    
    def __add__(self, other):
        return Vector3(self.x + other.x, self.y + other.y, self.z + other.z)
    
    def __sub__(self, other):
        return Vector3(self.x - other.x, self.y - other.y, self.z - other.z)
    
    def __mul__(self, scalar):
        return Vector3(self.x * scalar, self.y * scalar, self.z * scalar)
    
    def __truediv__(self, scalar):
        return Vector3(self.x / scalar, self.y / scalar, self.z / scalar)
    
    def magnitude(self):
        """Longitud del vector"""
        return (self.x**2 + self.y**2 + self.z**2) ** 0.5
    
    def normalized(self):
        """Vector unitario (longitud 1)"""
        mag = self.magnitude()
        if mag > 0:
            return self / mag
        return Vector3()
    
    def dot(self, other):
        """Producto punto"""
        return self.x * other.x + self.y * other.y + self.z * other.z
    
    def cross(self, other):
        """Producto cruz"""
        return Vector3(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x
        )
    
    def distance(self, other):
        """Distancia a otro vector"""
        return (self - other).magnitude()
    
    def lerp(self, other, t):
        """Interpolación lineal hacia otro vector"""
        return self + (other - self) * t
    
    @staticmethod
    def zero():
        return Vector3(0, 0, 0)
    
    @staticmethod
    def one():
        return Vector3(1, 1, 1)
    
    @staticmethod
    def up():
        return Vector3(0, 1, 0)
    
    @staticmethod
    def forward():
        return Vector3(0, 0, 1)
    
    @staticmethod
    def right():
        return Vector3(1, 0, 0)

# ============================================
# MATH FUNCTIONS
# ============================================

def add(a, b):
    """Suma dos números"""
    return a + b

def subtract(a, b):
    """Resta dos números"""
    return a - b

def multiply(a, b):
    """Multiplica dos números"""
    return a * b

def divide(a, b):
    """Divide dos números"""
    return a / b if b != 0 else 0

def power(base, exp):
    """Potencia"""
    return base ** exp

def sqrt(x):
    """Raíz cuadrada"""
    return x ** 0.5

def abs_val(x):
    """Valor absoluto"""
    return abs(x)

def sin(x):
    """Seno (en radianes) - aproximación Taylor"""
    x = x % (2 * PI)
    if x > PI: x -= 2 * PI
    result = x
    term = x
    for i in range(1, 10):
        term *= -x * x / ((2*i) * (2*i + 1))
        result += term
    return result

def cos(x):
    """Coseno (en radianes)"""
    return sin(x + PI/2)

def tan(x):
    """Tangente (en radianes)"""
    c = cos(x)
    return sin(x) / c if c != 0 else 0

def random():
    """Número aleatorio entre 0 y 1"""
    # Simple LCG random (no import needed)
    global __seed__
    __seed__ = (__seed__ * 1103515245 + 12345) & 0x7fffffff
    return __seed__ / 0x7fffffff

def random_range(min_val, max_val):
    """Número aleatorio en rango"""
    return min_val + random() * (max_val - min_val)

def clamp(value, min_val, max_val):
    """Limita un valor entre mínimo y máximo"""
    return max(min_val, min(max_val, value))

def lerp(a, b, t):
    """Interpolación lineal entre a y b"""
    return a + (b - a) * clamp(t, 0, 1)

def min_val(*args):
    """Valor mínimo"""
    return min(args)

def max_val(*args):
    """Valor máximo"""
    return max(args)

def floor(x):
    """Redondea hacia abajo"""
    return int(x) if x >= 0 else int(x) - 1

def ceil(x):
    """Redondea hacia arriba"""
    return int(x) + (1 if x > int(x) else 0)

def round_val(x):
    """Redondea al entero más cercano"""
    return round(x)

def sign(x):
    """Signo del número (-1, 0, 1)"""
    if x > 0: return 1
    if x < 0: return -1
    return 0

def deg_to_rad(degrees):
    """Convierte grados a radianes"""
    return degrees * PI / 180

def rad_to_deg(radians):
    """Convierte radianes a grados"""
    return radians * 180 / PI

# ============================================
# INPUT FUNCTIONS (stubs - need Rust integration)
# ============================================

def get_key(key):
    """Retorna True si la tecla está presionada (stub)"""
    return False  # TODO: Implement via Rust

def get_key_down(key):
    """Retorna True si la tecla se acaba de presionar (stub)"""
    return False  # TODO: Implement via Rust

def get_key_up(key):
    """Retorna True si la tecla se acaba de soltar (stub)"""
    return False  # TODO: Implement via Rust

def get_axis(axis):
    """Retorna valor del eje (-1 a 1). Axes: horizontal, vertical (stub)"""
    return 0.0  # TODO: Implement via Rust

def get_mouse_position():
    """Retorna posición del mouse como Vector3 (stub)"""
    return Vector3()  # TODO: Implement via Rust

def get_mouse_button(button):
    """Retorna True si el botón del mouse está presionado (stub)"""
    return False  # TODO: Implement via Rust

# ============================================
# TRANSFORM FUNCTIONS (Connected to REAL entity)
# ============================================

# Initialize with REAL values from Bevy entity
_position = Vector3(__entity_pos_x__, __entity_pos_y__, __entity_pos_z__)
_rotation = Vector3(__entity_rot_x__, __entity_rot_y__, __entity_rot_z__)
_scale = Vector3(__entity_scale_x__, __entity_scale_y__, __entity_scale_z__)
_velocity = Vector3(__entity_vel_x__, __entity_vel_y__, __entity_vel_z__)

def get_position():
    """Obtiene la posición REAL de la entidad"""
    return _position

def set_position(pos):
    """Establece la posición de la entidad (se aplica en Rust)"""
    global _position
    _position = pos
    __commands__.append(("set_position", pos.x, pos.y, pos.z))

def get_rotation():
    """Obtiene la rotación REAL en grados (Euler)"""
    return _rotation

def set_rotation(rot):
    """Establece la rotación en grados (se aplica en Rust)"""
    global _rotation
    _rotation = rot
    __commands__.append(("set_rotation", rot.x, rot.y, rot.z))

def get_scale():
    """Obtiene la escala REAL"""
    return _scale

def set_scale(scale):
    """Establece la escala (se aplica en Rust)"""
    global _scale
    _scale = scale
    __commands__.append(("set_scale", scale.x, scale.y, scale.z))

def translate(direction, distance=1.0):
    """Mueve la entidad en una dirección"""
    global _position
    movement = direction * distance
    _position = _position + movement
    __commands__.append(("translate", movement.x, movement.y, movement.z))

def rotate(axis, angle):
    """Rota la entidad alrededor de un eje"""
    global _rotation
    rot_delta = axis * angle
    _rotation = _rotation + rot_delta
    __commands__.append(("rotate", rot_delta.x, rot_delta.y, rot_delta.z))

def look_at(target):
    """Mira hacia un punto objetivo"""
    __commands__.append(("look_at", target.x, target.y, target.z))

# ============================================
# PHYSICS FUNCTIONS (Connected to REAL entity)
# ============================================

def get_velocity():
    """Obtiene la velocidad REAL de la entidad"""
    return _velocity

def set_velocity(velocity):
    """Establece la velocidad (se aplica en Rust)"""
    global _velocity
    _velocity = velocity
    __commands__.append(("set_velocity", velocity.x, velocity.y, velocity.z))

def add_force(force, mode="force"):
    """Aplica fuerza a la entidad"""
    __commands__.append(("add_force", force.x, force.y, force.z))

def add_impulse(impulse):
    """Aplica impulso instantáneo"""
    __commands__.append(("add_impulse", impulse.x, impulse.y, impulse.z))

def raycast(origin, direction, max_distance=100):
    """Lanza un rayo y retorna información de impacto"""
    if "__raycast_internal__" in globals():
        result = __raycast_internal__(origin.x, origin.y, origin.z, direction.x, direction.y, direction.z, max_distance)
        if result:
            hit, e_bits, px, py, pz = result
            # Return (hit, entity_id, point)
            return (hit, e_bits, Vector3(px, py, pz))
    return None

# ============================================
# 2D PHYSICS FUNCTIONS (Connected to REAL entity)
# ============================================

def get_velocity_2d():
    """Obtiene la velocidad 2D REAL de la entidad"""
    return Vector3(_velocity.x, _velocity.y, 0.0)

def set_velocity_2d(x, y):
    """Establece la velocidad 2D (se aplica en Rust)"""
    global _velocity
    _velocity = Vector3(x, y, 0.0)
    __commands__.append(("set_velocity_2d", float(x), float(y), 0.0))

def add_force_2d(x, y):
    """Aplica fuerza 2D a la entidad"""
    __commands__.append(("add_force_2d", float(x), float(y), 0.0))

def add_impulse_2d(x, y):
    """Aplica impulso 2D instantáneo"""
    __commands__.append(("add_impulse_2d", float(x), float(y), 0.0))

def add_torque_2d(torque):
    """Aplica torque 2D"""
    __commands__.append(("add_torque_2d", float(torque), 0.0, 0.0))

def set_angular_velocity_2d(omega):
    """Establece velocidad angular 2D"""
    __commands__.append(("set_angular_velocity_2d", float(omega), 0.0, 0.0))

# ============================================
# 2D COMPONENTS FUNCTIONS
# ============================================

# --- PlayerController2D ---
def get_move_speed():
    return __controller_speed__

def set_move_speed(speed):
    global __controller_speed__
    __controller_speed__ = float(speed)
    __commands__.append(("set_move_speed", float(speed), 0.0, 0.0))

def get_jump_force():
    return __controller_jump__

def set_jump_force(force):
    global __controller_jump__
    __controller_jump__ = float(force)
    __commands__.append(("set_jump_force", float(force), 0.0, 0.0))

def is_grounded():
    return __controller_grounded__ == "True"

# --- CameraFollow2D ---
def set_camera_offset(x, y):
    global __camera_offset_x__, __camera_offset_y__
    __camera_offset_x__ = float(x)
    __camera_offset_y__ = float(y)
    __commands__.append(("set_camera_offset", float(x), float(y), 0.0))

def set_camera_smooth_speed(speed):
    global __camera_smooth__
    __camera_smooth__ = float(speed)
    __commands__.append(("set_camera_smooth_speed", float(speed), 0.0, 0.0))

# --- ParallaxLayer ---
def set_parallax_speed(x, y):
    global __parallax_speed_x__, __parallax_speed_y__
    __parallax_speed_x__ = float(x)
    __parallax_speed_y__ = float(y)
    __commands__.append(("set_parallax_speed", float(x), float(y), 0.0))

# --- AnimationStateMachine ---
def get_current_anim_state():
    return __anim_state__

def set_anim_state(state_name):
    global __anim_state__
    __anim_state__ = state_name
    __commands__.append(("set_anim_state", 0.0, 0.0, 0.0, state_name))

# ============================================
# ANIMATOR FUNCTIONS
# ============================================

def set_animator_float(name, value):
    """Establece un parámetro float en el Animator"""
    __commands__.append(("set_animator_float", float(value), 0.0, 0.0, name))

def set_animator_bool(name, value):
    """Establece un parámetro bool en el Animator"""
    val = 1.0 if value else 0.0
    __commands__.append(("set_animator_bool", val, 0.0, 0.0, name))

def set_animator_trigger(name):
    """Activa un trigger en el Animator"""
    __commands__.append(("set_animator_trigger", 0.0, 0.0, 0.0, name))

# ============================================
# ENTITY FUNCTIONS (Connected to Bevy)
# ============================================

def get_self():
    """Obtiene referencia a la entidad actual"""
    return "self"

def spawn(prefab_name, position=None):
    """Instancia un objeto en posición (Cube o Sphere)"""
    pos = position or Vector3()
    __commands__.append(("spawn", prefab_name, pos.x, pos.y, pos.z))
    return "spawned"

def destroy(entity=None):
    """Destruye esta entidad o la especificada"""
    if entity is None or entity == "self":
        __commands__.append(("destroy_self", 0, 0, 0))
    else:
        __commands__.append(("destroy", 0, 0, 0))

def set_active(active):
    """Activa/desactiva esta entidad"""
    __commands__.append(("set_active", 1 if active else 0, 0, 0))

# ============================================
# AUDIO FUNCTIONS (shows in console)
# ============================================

def play_sound(sound_name, volume=1.0):
    """Reproduce un sonido"""
    print(f"🔊 Sound: {{sound_name}}")

def play_music(music_name, volume=1.0, loop=True):
    """Reproduce música de fondo"""
    print(f"🎵 Music: {{music_name}}")

def stop_music():
    """Detiene la música"""
    print("⏹️ Music stopped")

def set_volume(volume):
    """Establece volumen global (0-1)"""
    print(f"🔊 Volume: {{int(volume*100)}}%")

# ============================================
# ANIMATION FUNCTIONS (shows in console)
# ============================================

def anim_play(animation_name):
    """Reproduce una animación"""
    print(f"▶️ Animation: {{animation_name}}")

def anim_stop():
    """Detiene la animación actual"""
    print("⏹️ Animation stopped")

def anim_set_speed(speed):
    """Establece velocidad de animación"""
    print(f"⏩ Animation speed: {{speed}}x")

def anim_set_bool(param, value):
    """Establece parámetro booleano del animator"""
    print(f"[Animation] {{param}} = {{value}}")

def anim_set_float(param, value):
    """Establece parámetro float del animator"""
    print(f"[Animation] {{param}} = {{value}}")

def anim_set_trigger(param):
    """Dispara un trigger del animator"""
    print(f"[Animation] Trigger: {{param}}")

# ============================================
# TIME FUNCTIONS
# ============================================

def get_delta_time():
    """Tiempo desde el último frame en segundos"""
    return __delta_time__

def get_elapsed_time():
    """Tiempo total transcurrido (stub)"""
    return elapsed_time

def get_time_scale():
    """Escala de tiempo actual (stub)"""
    return 1.0

def set_time_scale(scale):
    """Establece escala de tiempo (stub)"""
    print(f"[Time] Scale: {{scale}}")

# ============================================
# GAME FUNCTIONS (stubs)
# ============================================

def load_scene(scene_name):
    """Carga una escena"""
    print(f"[Game] Loading scene: {{scene_name}}")

def quit_game():
    """Cierra el juego"""
    print("[Game] Quitting...")

def pause_game():
    """Pausa el juego"""
    print("[Game] Paused")

def resume_game():
    """Reanuda el juego"""
    print("[Game] Resumed")

# ============================================
# UI FUNCTIONS (stubs)
# ============================================

def ui_set_text(element_name, text):
    __commands__.append(("ui_set_text", element_name, str(text)))

def ui_set_visible(element_name, visible):
    __commands__.append(("ui_set_visible", element_name, visible))

def ui_set_progress(element_name, value, max_value=100.0):
    __commands__.append(("ui_set_progress", element_name, float(value), float(max_value)))

def ui_show_text(text, x=0, y=0):
    """Muestra texto en pantalla (stub)"""
    print(f"[UI] Text: {{text}}")

def ui_hide_text():
    """Oculta texto de UI (stub)"""
    print("[UI] Text hidden")

def ui_set_health(value, max_value=100):
    """Actualiza barra de salud (stub)"""
    ui_set_progress("HealthBar", value, max_value)

def ui_set_score(score):
    ui_set_text("ScoreLabel", f"Score: {score}")
    """Actualiza puntuación (stub)"""
    print(f"[UI] Score: {{score}}")

def ui_set_text(element_name, text):
    """Establece el texto de un elemento de UI por nombre"""
    __commands__.append(("ui_set_text", element_name, str(text), ""))

def ui_set_visible(element_name, visible):
    """Establece la visibilidad de un elemento de UI por nombre"""
    val = 1.0 if visible else 0.0
    __commands__.append(("ui_set_visible", element_name, val, ""))

def ui_get_text(element_name):
    """Obtiene el texto de un elemento de UI (stub)"""
    return ""

# ============================================
# AUDIO FUNCTIONS
# ============================================

def play_sound(clip, volume=1.0):
    """Play a one-shot sound effect"""
    __commands__.append(("audio_play_sound", clip, float(volume), 0.0))

def play_music(clip):
    """Start playing background music"""
    __commands__.append(("audio_play_music", clip, 0.0, 0.0))

def stop_music():
    """Stop background music"""
    __commands__.append(("audio_stop_music", "", 0.0, 0.0))

def set_master_volume(volume):
    """Set master volume (0.0 - 1.0)"""
    __commands__.append(("audio_set_master_volume", float(volume), 0.0, 0.0))

def set_music_volume(volume):
    """Set music volume (0.0 - 1.0)"""
    __commands__.append(("audio_set_music_volume", float(volume), 0.0, 0.0))

def set_sfx_volume(volume):
    """Set sound effects volume (0.0 - 1.0)"""
    __commands__.append(("audio_set_sfx_volume", float(volume), 0.0, 0.0))

def audio_play():
    """Play the AudioSource on this entity"""
    __commands__.append(("audio_play_on_entity", 0.0, 0.0, 0.0))

def audio_stop():
    """Stop the AudioSource on this entity"""
    __commands__.append(("audio_stop_on_entity", 0.0, 0.0, 0.0))

def audio_pause():
    """Pause the AudioSource on this entity"""
    __commands__.append(("audio_pause_on_entity", 0.0, 0.0, 0.0))

def audio_set_volume(volume):
    """Set the volume of the AudioSource on this entity"""
    __commands__.append(("audio_set_volume_on_entity", float(volume), 0.0, 0.0))

# ============================================
# SAVE/LOAD FUNCTIONS
# ============================================

def save_game(slot=0):
    """Save game state to the specified slot"""
    __commands__.append(("save_game", int(slot), 0.0, 0.0))

def load_game(slot=0):
    """Load game state from the specified slot"""
    __commands__.append(("load_game", int(slot), 0.0, 0.0))

def delete_save(slot=0):
    """Delete the save file at the specified slot"""
    __commands__.append(("delete_save", int(slot), 0.0, 0.0))

def set_var(key, value):
    """Set a persistent variable (saved with game)"""
    __commands__.append(("set_var", str(key), str(value), 0.0))

def get_var(key, default=""):
    """Get a persistent variable (returns from __save_vars__)"""
    return __save_vars__.get(str(key), default)

def has_save(slot=0):
    """Check if a save file exists at the specified slot"""
    import os
    return os.path.exists(f"saves/slot_{slot}.json")

# ============================================
# DIALOGUE FUNCTIONS
# ============================================

def dialogue_show(text, speaker=""):
    """Show dialogue text with optional speaker name"""
    __commands__.append(("dialogue_show", str(text), str(speaker), 0.0))

def dialogue_hide():
    """Hide the dialogue box"""
    __commands__.append(("dialogue_hide", 0.0, 0.0, 0.0))

def dialogue_choices(choices):
    """Show dialogue choices (list of strings)"""
    choices_str = "|".join(str(c) for c in choices)
    __commands__.append(("dialogue_choices", choices_str, 0.0, 0.0))

def dialogue_select(index):
    """Select a dialogue choice by index"""
    __commands__.append(("dialogue_select", int(index), 0.0, 0.0))

def get_dialogue_choice():
    """Get the currently selected dialogue choice (-1 if none)"""
    return __dialogue_choice__

def is_dialogue_active():
    """Check if dialogue is currently active"""
    return __dialogue_active__

# ============================================
# INVENTORY FUNCTIONS
# ============================================

def add_item(item, quantity=1):
    """Add an item to the inventory"""
    __commands__.append(("inventory_add", str(item), int(quantity), 0.0))

def remove_item(item, quantity=1):
    """Remove an item from the inventory"""
    __commands__.append(("inventory_remove", str(item), int(quantity), 0.0))

def has_item(item):
    """Check if item is in inventory"""
    return __inventory_items__.get(str(item), 0) > 0

def get_item_count(item):
    """Get the quantity of an item in inventory"""
    return __inventory_items__.get(str(item), 0)

def get_inventory():
    """Get all inventory items as a dictionary"""
    return __inventory_items__.copy()

def clear_inventory():
    """Remove all items from inventory"""
    __commands__.append(("inventory_clear", 0.0, 0.0, 0.0))

# ============================================
# SCENE FUNCTIONS
# ============================================

def load_scene(scene_name):
    """Load a scene by name"""
    __commands__.append(("scene_load", str(scene_name), 0.0, 0.0))

def reload_scene():
    """Reload the current scene"""
    __commands__.append(("scene_reload", 0.0, 0.0, 0.0))

def get_current_scene():
    """Get the name of the current scene"""
    return __current_scene__

# ============================================
# PARTICLE EFFECTS
# ============================================

def spawn_particles(effect, x=0, y=0, z=0, count=10):
    """Spawn particles at position"""
    __commands__.append(("particle_spawn", str(effect), float(x), float(y), float(z), int(count)))

def emit_particles(effect="default"):
    """Emit particles on this entity"""
    __commands__.append(("particle_emit", str(effect), 0.0, 0.0))

def stop_particles():
    """Stop emitting particles on this entity"""
    __commands__.append(("particle_stop", 0.0, 0.0, 0.0))

# ============================================
# CAMERA EFFECTS
# ============================================

def camera_shake(intensity=0.5, duration=0.3):
    """Shake the camera"""
    __commands__.append(("camera_shake", float(intensity), float(duration), 0.0))

def camera_zoom(factor=1.5, duration=0.5):
    """Zoom the camera"""
    __commands__.append(("camera_zoom", float(factor), float(duration), 0.0))

def camera_reset_zoom():
    """Reset camera zoom to 1x"""
    __commands__.append(("camera_reset_zoom", 0.0, 0.0, 0.0))

def camera_fade_in(duration=1.0):
    """Fade in from black"""
    __commands__.append(("camera_fade_in", float(duration), 0.0, 0.0))

def camera_fade_out(duration=1.0):
    """Fade out to black"""
    __commands__.append(("camera_fade_out", float(duration), 0.0, 0.0))

def camera_flash(r=255, g=255, b=255, duration=0.1):
    """Flash the screen with a color"""
    __commands__.append(("camera_flash", float(r)/255.0, float(g)/255.0, float(b)/255.0, float(duration)))

# ============================================
# DEBUG DRAWING
# ============================================

def debug_line(x1, y1, z1, x2, y2, z2, r=255, g=0, b=0, duration=0):
    """Draw a debug line"""
    __commands__.append(("debug_line", float(x1), float(y1), float(z1), float(x2), float(y2), float(z2), 
                        float(r)/255.0, float(g)/255.0, float(b)/255.0, float(duration)))

def debug_box(x, y, z, w=1, h=1, d=1, r=255, g=255, b=0, duration=0):
    """Draw a debug box"""
    __commands__.append(("debug_box", float(x), float(y), float(z), float(w), float(h), float(d),
                        float(r)/255.0, float(g)/255.0, float(b)/255.0, float(duration)))

def debug_sphere(x, y, z, radius=1, r=0, g=255, b=255, duration=0):
    """Draw a debug sphere"""
    __commands__.append(("debug_sphere", float(x), float(y), float(z), float(radius),
                        float(r)/255.0, float(g)/255.0, float(b)/255.0, float(duration)))

def debug_circle(x, y, z, radius=1, r=255, g=0, b=255, duration=0):
    """Draw a debug circle (horizontal)"""
    __commands__.append(("debug_circle", float(x), float(y), float(z), float(radius),
                        float(r)/255.0, float(g)/255.0, float(b)/255.0, float(duration)))

def debug_clear():
    """Clear all debug drawings"""
    __commands__.append(("debug_clear", 0.0, 0.0, 0.0))

# ============================================
# OBJECT POOLING
# ============================================

def pool_get(pool_name):
    """Get an entity from pool (returns None if empty)"""
    __commands__.append(("pool_get", str(pool_name), 0.0, 0.0))
    return None  # Actual entity would be returned via callback

def pool_release():
    """Release current entity back to its pool"""
    __commands__.append(("pool_release", 0.0, 0.0, 0.0))

def pool_prewarm(pool_name, count=10):
    """Pre-create entities in pool"""
    __commands__.append(("pool_prewarm", str(pool_name), int(count), 0.0))

def pool_clear(pool_name):
    """Clear all entities from pool"""
    __commands__.append(("pool_clear", str(pool_name), 0.0, 0.0))

"#;
                            // Build full code with user script
                            // Inject UI events
                            let ui_clicks_str = script_state.ui_events.iter()
                                .filter(|e| matches!(e.interaction_type, InteractionType::Click))
                                .map(|e| format!("'{}'", e.function_name))
                                .collect::<Vec<_>>().join(",");
                            
                            let ui_event_code = format!(
                                r#"
__ui_clicks__ = [{}]
for func_name in __ui_clicks__:
    if func_name in locals():
        locals()[func_name]()
    elif func_name in globals():
        globals()[func_name]()
"#,
                                ui_clicks_str
                            );

                            // Build full code with user script
                            let full_code = format!(
                                "{}{}{}{}",
                                decorator_code, decorator_code2, script_asset.python_code, ui_event_code
                            );

                            // Execute user code EVERY frame to register decorators
                            // (scope is lost between frames)
                            let compile_result = vm.compile(
                                &full_code,
                                vm::compiler::Mode::Exec,
                                "<embedded>".to_owned(),
                            );

                            match compile_result {
                                Ok(code) => {
                                    if let Err(err) = vm.run_code_obj(code, scope.clone()) {
                                        console.add(
                                            LogType::Error,
                                            format!("Python Error: {:?}", err),
                                        );
                                        return;
                                    }
                                }
                                Err(err) => {
                                    console.add(
                                        LogType::Error,
                                        format!("Python Syntax Error: {}", err),
                                    );
                                    return;
                                }
                            }

                            // Phase 2: Call @start functions (only on first frame)
                            let call_start = r#"
if __is_first_frame__:
    for func in __start_funcs__:
        func()
"#;
                            if let Ok(code) = vm.compile(
                                call_start,
                                vm::compiler::Mode::Exec,
                                "<start>".to_owned(),
                            ) {
                                let _ = vm.run_code_obj(code, scope.clone());
                            }

                            // Phase 3: Call @update functions (every frame)
                            let call_update = r#"
for func in __update_funcs__:
    func()
"#;
                            if let Ok(code) = vm.compile(
                                call_update,
                                vm::compiler::Mode::Exec,
                                "<update>".to_owned(),
                            ) {
                                let _ = vm.run_code_obj(code, scope.clone());
                            }

                            // Phase 4: Check @keypressed functions
                            // We need to pass which keys are pressed to Python
                            for key in &pressed_keys {
                                let call_key = format!(
                                    r#"
if '{}' in __keypressed_funcs__:
    for func in __keypressed_funcs__['{}']:
        func()
"#,
                                    key, key
                                );
                                if let Ok(code) = vm.compile(
                                    &call_key,
                                    vm::compiler::Mode::Exec,
                                    "<keypressed>".to_owned(),
                                ) {
                                    let _ = vm.run_code_obj(code, scope.clone());
                                }
                            }

                            // Phase 5: Check @keyreleased functions
                            for key in &released_keys {
                                let call_key = format!(
                                    r#"
if '{}' in __keyreleased_funcs__:
    for func in __keyreleased_funcs__['{}']:
        func()
"#,
                                    key, key
                                );
                                if let Ok(code) = vm.compile(
                                    &call_key,
                                    vm::compiler::Mode::Exec,
                                    "<keyreleased>".to_owned(),
                                ) {
                                    let _ = vm.run_code_obj(code, scope.clone());
                                }
                            }

                            // Phase 6: Check @mouseclick functions
                            for button in &mouse_clicks {
                                let call_btn = format!(
                                    r#"
if '{}' in __mouseclick_funcs__:
    for func in __mouseclick_funcs__['{}']:
        func()
"#,
                                    button, button
                                );
                                if let Ok(code) = vm.compile(
                                    &call_btn,
                                    vm::compiler::Mode::Exec,
                                    "<mouseclick>".to_owned(),
                                ) {
                                    let _ = vm.run_code_obj(code, scope.clone());
                                }
                            }

                            // Phase 6.5: Process Collision Events
                            if let Some(events) = entity_collisions.get(&entity) {
                                for (event_type, other_entity) in events {
                                    let other_entity_id = other_entity.index(); // Simple ID for now
                                    let call_collision = if event_type == "enter" {
                                        format!(
                                            r#"
for func in __collision_enter_funcs__:
    func("{}")
"#,
                                            other_entity_id
                                        )
                                    } else {
                                        format!(
                                            r#"
for func in __collision_exit_funcs__:
    func("{}")
"#,
                                            other_entity_id
                                        )
                                    };
                                    
                                    if let Ok(code) = vm.compile(
                                        &call_collision,
                                        vm::compiler::Mode::Exec,
                                        "<collision>".to_owned(),
                                    ) {
                                        let _ = vm.run_code_obj(code, scope.clone());
                                    }
                                }
                            }

                            // Phase 7: Call @fixed_update functions
                            // (In a real game, this would be in FixedUpdate schedule)
                            let call_fixed = r#"
for func in __fixed_update_funcs__:
    func()
"#;
                            if let Ok(code) = vm.compile(
                                call_fixed,
                                vm::compiler::Mode::Exec,
                                "<fixed_update>".to_owned(),
                            ) {
                                let _ = vm.run_code_obj(code, scope.clone());
                            }

                            // Phase 8: Process @timer functions
                            let call_timers = r#"
for interval_str, funcs in __timer_funcs__.items():
    interval = float(interval_str)
    if interval > 0 and int(elapsed_time / interval) != int((elapsed_time - delta_time) / interval):
        for func in funcs:
            func()
"#;
                            if let Ok(code) = vm.compile(
                                call_timers,
                                vm::compiler::Mode::Exec,
                                "<timer>".to_owned(),
                            ) {
                                let _ = vm.run_code_obj(code, scope.clone());
                            }

                            // Collect print output
                            if let Ok(Some(output_obj)) =
                                scope.globals.get_item_opt("__output__", vm)
                            {
                                if let Ok(len_obj) = vm.call_method(&output_obj, "__len__", ()) {
                                    if let Ok(len) = len_obj.try_into_value::<usize>(vm) {
                                        for i in 0..len {
                                            if let Ok(item) =
                                                vm.call_method(&output_obj, "__getitem__", (i,))
                                            {
                                                if let Ok(s) = item.str(vm) {
                                                    let text = s
                                                        .as_str()
                                                        .trim_end_matches('\n')
                                                        .to_string();
                                                    if !text.is_empty() {
                                                        console.add(LogType::Info, text);
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                // Clear output list after collecting
                                let _ = vm.call_method(&output_obj, "clear", ());
                            }
                            
                            // Collect and process __commands__ list
                            if let Ok(Some(cmds_obj)) = scope.globals.get_item_opt("__commands__", vm) {
                                if let Ok(len_obj) = vm.call_method(&cmds_obj, "__len__", ()) {
                                    if let Ok(len) = len_obj.try_into_value::<usize>(vm) {
                                        for i in 0..len {
                                            if let Ok(cmd_tuple) = vm.call_method(&cmds_obj, "__getitem__", (i,)) {
                                                // Get command name
                                                if let Ok(cmd_name_obj) = vm.call_method(&cmd_tuple, "__getitem__", (0i32,)) {
                                                    if let Ok(cmd_name_str) = cmd_name_obj.str(vm) {
                                                        let cmd_name = cmd_name_str.as_str().to_string();
                                                        
                                                        // Get x, y, z values
                                                        let x = vm.call_method(&cmd_tuple, "__getitem__", (1i32,))
                                                            .ok().and_then(|v| v.try_into_value::<f64>(vm).ok())
                                                            .unwrap_or(0.0) as f32;
                                                        let y = vm.call_method(&cmd_tuple, "__getitem__", (2i32,))
                                                            .ok().and_then(|v| v.try_into_value::<f64>(vm).ok())
                                                            .unwrap_or(0.0) as f32;
                                                        let z = vm.call_method(&cmd_tuple, "__getitem__", (3i32,))
                                                            .ok().and_then(|v| v.try_into_value::<f64>(vm).ok())
                                                            .unwrap_or(0.0) as f32;
                                                        
                                                        // Apply command to entity
                                                        match cmd_name.as_str() {
                                                            "set_position" => {
                                                                if let Ok((mut transform, _)) = transforms.get_mut(entity) {
                                                                    transform.translation = Vec3::new(x, y, z);
                                                                }
                                                            },
                                                            "translate" => {
                                                                if let Ok((mut transform, _)) = transforms.get_mut(entity) {
                                                                    transform.translation += Vec3::new(x, y, z);
                                                                }
                                                            },
                                                            "set_rotation" => {
                                                                if let Ok((mut transform, _)) = transforms.get_mut(entity) {
                                                                    transform.rotation = Quat::from_euler(
                                                                        bevy::math::EulerRot::XYZ,
                                                                        x.to_radians(),
                                                                        y.to_radians(),
                                                                        z.to_radians()
                                                                    );
                                                                }
                                                            },
                                                            "rotate" => {
                                                                if let Ok((mut transform, _)) = transforms.get_mut(entity) {
                                                                    transform.rotate_x(x.to_radians());
                                                                    transform.rotate_y(y.to_radians());
                                                                    transform.rotate_z(z.to_radians());
                                                                }
                                                            },
                                                            "set_scale" => {
                                                                if let Ok((mut transform, _)) = transforms.get_mut(entity) {
                                                                    transform.scale = Vec3::new(x, y, z);
                                                                }
                                                            },
                                                            "set_velocity_2d" => {
                                                                if let Ok(mut velocity) = velocities_2d.velocities.get_mut(entity) {
                                                                    velocity.linvel = rapier2d::Vect::new(x, y);
                                                                }
                                                            },
                                                            "add_force_2d" => {
                                                                if let Ok(mut force) = velocities_2d.external_forces.get_mut(entity) {
                                                                    force.force += rapier2d::Vect::new(x, y);
                                                                }
                                                            },
                                                            "add_impulse_2d" => {
                                                                if let Ok(mut impulse) = velocities_2d.external_impulses.get_mut(entity) {
                                                                    impulse.impulse += rapier2d::Vect::new(x, y);
                                                                }
                                                            },
                                                            "add_torque_2d" => {
                                                                if let Ok(mut force) = velocities_2d.external_forces.get_mut(entity) {
                                                                    force.torque += x;
                                                                }
                                                            },
                                                            "set_angular_velocity_2d" => {
                                                                if let Ok(mut velocity) = velocities_2d.velocities.get_mut(entity) {
                                                                    velocity.angvel = x;
                                                                }
                                                            },
                                                            "set_move_speed" => {
                                                                if let Ok(mut controller) = components_2d.controllers.get_mut(entity) {
                                                                    controller.speed = x;
                                                                }
                                                            },
                                                            "set_jump_force" => {
                                                                if let Ok(mut controller) = components_2d.controllers.get_mut(entity) {
                                                                    controller.jump_force = x;
                                                                }
                                                            },
                                                            "set_camera_offset" => {
                                                                if let Ok(mut camera) = components_2d.cameras.get_mut(entity) {
                                                                    camera.offset = Vec2::new(x, y);
                                                                }
                                                            },
                                                            "set_camera_smooth_speed" => {
                                                                if let Ok(mut camera) = components_2d.cameras.get_mut(entity) {
                                                                    camera.smooth_speed = x;
                                                                }
                                                            },
                                                            "set_parallax_speed" => {
                                                                if let Ok(mut parallax) = components_2d.parallax.get_mut(entity) {
                                                                    parallax.speed_multiplier = Vec2::new(x, y);
                                                                }
                                                            },
                                                            "set_anim_state" => {
                                                                if let Ok(name_obj) = vm.call_method(&cmd_tuple, "__getitem__", (4i32,)) {
                                                                    if let Ok(name_str) = name_obj.str(vm) {
                                                                        if let Ok(mut anim_state) = components_2d.anim_states.get_mut(entity) {
                                                                            // We just update the string, the system will handle the rest if it matches a known state
                                                                            // Or the user can use this to store custom state
                                                                            anim_state.current_state = name_str.as_str().to_string();
                                                                        }
                                                                    }
                                                                }
                                                            },
                                                            "set_velocity" => {
                                                                if let Ok(mut velocity) = velocities.get_mut(entity) {
                                                                    velocity.linvel = Vec3::new(x, y, z);
                                                                } else {
                                                                    // No RigidBody - use simulated velocity
                                                                    script_state.simulated_velocities.insert(entity, Vec3::new(x, y, z));
                                                                }
                                                            },
                                                            "add_force" | "add_impulse" => {
                                                                if let Ok(mut velocity) = velocities.get_mut(entity) {
                                                                    velocity.linvel += Vec3::new(x, y, z);
                                                                } else {
                                                                    // No RigidBody - add to simulated velocity
                                                                    let current_vel = script_state.simulated_velocities.entry(entity).or_insert(Vec3::ZERO);
                                                                    *current_vel += Vec3::new(x, y, z);
                                                                    console.add(LogType::Info, format!("⚡ Simulated Impulse: ({:.1}, {:.1}, {:.1})", x, y, z));
                                                                }
                                                            },
                                                            "destroy_self" => {
                                                                *should_destroy.borrow_mut() = true;
                                                            },

                                                            "set_animator_float" => {
                                                                // Name is passed as 4th element (index 4 in tuple, but we read it from tuple)
                                                                if let Ok(name_obj) = vm.call_method(&cmd_tuple, "__getitem__", (4i32,)) {
                                                                    if let Ok(name_str) = name_obj.str(vm) {
                                                                        if let Ok(mut animator) = script_params.animators.get_mut(entity) {
                                                                            animator.set_float(name_str.as_str(), x);
                                                                        }
                                                                    }
                                                                }
                                                            },
                                                            "set_animator_bool" => {
                                                                if let Ok(name_obj) = vm.call_method(&cmd_tuple, "__getitem__", (4i32,)) {
                                                                    if let Ok(name_str) = name_obj.str(vm) {
                                                                        if let Ok(mut animator) = script_params.animators.get_mut(entity) {
                                                                            animator.set_bool(name_str.as_str(), x > 0.5);
                                                                        }
                                                                    }
                                                                }
                                                            },
                                                            "set_animator_trigger" => {
                                                                if let Ok(name_obj) = vm.call_method(&cmd_tuple, "__getitem__", (4i32,)) {
                                                                    if let Ok(name_str) = name_obj.str(vm) {
                                                                        if let Ok(mut animator) = script_params.animators.get_mut(entity) {
                                                                            animator.set_trigger(name_str.as_str());
                                                                        }
                                                                    }
                                                                }
                                                            },
                                                            "ui_set_text" => {
                                                                // Get element name (item 1) and text (item 2)
                                                                if let Ok(name_obj) = vm.call_method(&cmd_tuple, "__getitem__", (1i32,)) {
                                                                    if let Ok(name_str) = name_obj.str(vm) {
                                                                        let element_name = name_str.as_str().to_string();
                                                                        if let Ok(text_obj) = vm.call_method(&cmd_tuple, "__getitem__", (2i32,)) {
                                                                            if let Ok(text_str) = text_obj.str(vm) {
                                                                                script_params.ui_command_queue.commands.push(UICommand::SetText {
                                                                                    element_name,
                                                                                    text: text_str.as_str().to_string(),
                                                                                });
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            },
                                                            "ui_set_visible" => {
                                                                // Get element name (item 1) and visibility (item 2 as bool)
                                                                if let Ok(name_obj) = vm.call_method(&cmd_tuple, "__getitem__", (1i32,)) {
                                                                    if let Ok(name_str) = name_obj.str(vm) {
                                                                        let element_name = name_str.as_str().to_string();
                                                                        let visible = x > 0.5;
                                                                        script_params.ui_command_queue.commands.push(UICommand::SetVisible {
                                                                            element_name,
                                                                            visible,
                                                                        });
                                                                    }
                                                                }
                                                            },
                                                            "ui_set_progress" => {
                                                                // Get element name (item 1), value (item 2), max (item 3)
                                                                if let Ok(name_obj) = vm.call_method(&cmd_tuple, "__getitem__", (1i32,)) {
                                                                    if let Ok(name_str) = name_obj.str(vm) {
                                                                        let element_name = name_str.as_str().to_string();
                                                                        let value = vm.call_method(&cmd_tuple, "__getitem__", (2i32,))
                                                                            .ok().and_then(|v| v.try_into_value::<f64>(vm).ok())
                                                                            .unwrap_or(0.0) as f32;
                                                                        let max = vm.call_method(&cmd_tuple, "__getitem__", (3i32,))
                                                                            .ok().and_then(|v| v.try_into_value::<f64>(vm).ok())
                                                                            .unwrap_or(100.0) as f32;
                                                                        script_params.ui_command_queue.commands.push(UICommand::SetProgress {
                                                                            element_name,
                                                                            value,
                                                                            max,
                                                                        });
                                                                    }
                                                                }
                                                            },
                                                            // Audio commands
                                                            "audio_play_sound" => {
                                                                // Get clip (item 1) and volume (item 2)
                                                                if let Ok(clip_obj) = vm.call_method(&cmd_tuple, "__getitem__", (1i32,)) {
                                                                    if let Ok(clip_str) = clip_obj.str(vm) {
                                                                        let clip = clip_str.as_str().to_string();
                                                                        let volume = vm.call_method(&cmd_tuple, "__getitem__", (2i32,))
                                                                            .ok().and_then(|v| v.try_into_value::<f64>(vm).ok())
                                                                            .unwrap_or(1.0) as f32;
                                                                        script_params.audio_command_queue.commands.push(AudioCommand::PlaySound {
                                                                            clip,
                                                                            volume,
                                                                        });
                                                                    }
                                                                }
                                                            },
                                                            "audio_play_music" => {
                                                                if let Ok(clip_obj) = vm.call_method(&cmd_tuple, "__getitem__", (1i32,)) {
                                                                    if let Ok(clip_str) = clip_obj.str(vm) {
                                                                        let clip = clip_str.as_str().to_string();
                                                                        script_params.audio_command_queue.commands.push(AudioCommand::PlayMusic { clip });
                                                                    }
                                                                }
                                                            },
                                                            "audio_stop_music" => {
                                                                script_params.audio_command_queue.commands.push(AudioCommand::StopMusic);
                                                            },
                                                            "audio_set_master_volume" => {
                                                                let volume = vm.call_method(&cmd_tuple, "__getitem__", (1i32,))
                                                                    .ok().and_then(|v| v.try_into_value::<f64>(vm).ok())
                                                                    .unwrap_or(1.0) as f32;
                                                                script_params.audio_command_queue.commands.push(AudioCommand::SetMasterVolume { volume });
                                                            },
                                                            "audio_set_music_volume" => {
                                                                let volume = vm.call_method(&cmd_tuple, "__getitem__", (1i32,))
                                                                    .ok().and_then(|v| v.try_into_value::<f64>(vm).ok())
                                                                    .unwrap_or(1.0) as f32;
                                                                script_params.audio_command_queue.commands.push(AudioCommand::SetMusicVolume { volume });
                                                            },
                                                            "audio_set_sfx_volume" => {
                                                                let volume = vm.call_method(&cmd_tuple, "__getitem__", (1i32,))
                                                                    .ok().and_then(|v| v.try_into_value::<f64>(vm).ok())
                                                                    .unwrap_or(1.0) as f32;
                                                                script_params.audio_command_queue.commands.push(AudioCommand::SetSfxVolume { volume });
                                                            },
                                                            "audio_play_on_entity" => {
                                                                script_params.audio_command_queue.commands.push(AudioCommand::PlayOnEntity { entity });
                                                            },
                                                            "audio_stop_on_entity" => {
                                                                script_params.audio_command_queue.commands.push(AudioCommand::StopOnEntity { entity });
                                                            },
                                                            "audio_pause_on_entity" => {
                                                                script_params.audio_command_queue.commands.push(AudioCommand::PauseOnEntity { entity });
                                                            },
                                                            "audio_set_volume_on_entity" => {
                                                                let volume = vm.call_method(&cmd_tuple, "__getitem__", (1i32,))
                                                                    .ok().and_then(|v| v.try_into_value::<f64>(vm).ok())
                                                                    .unwrap_or(1.0) as f32;
                                                                script_params.audio_command_queue.commands.push(AudioCommand::SetVolumeOnEntity { entity, volume });
                                                            },
                                                            // Save/Load commands
                                                            "save_game" => {
                                                                let slot = vm.call_method(&cmd_tuple, "__getitem__", (1i32,))
                                                                    .ok().and_then(|v| v.try_into_value::<i64>(vm).ok())
                                                                    .unwrap_or(0) as u32;
                                                                script_params.save_command_queue.commands.push(SaveCommand::SaveGame { slot });
                                                            },
                                                            "load_game" => {
                                                                let slot = vm.call_method(&cmd_tuple, "__getitem__", (1i32,))
                                                                    .ok().and_then(|v| v.try_into_value::<i64>(vm).ok())
                                                                    .unwrap_or(0) as u32;
                                                                script_params.save_command_queue.commands.push(SaveCommand::LoadGame { slot });
                                                            },
                                                            "delete_save" => {
                                                                let slot = vm.call_method(&cmd_tuple, "__getitem__", (1i32,))
                                                                    .ok().and_then(|v| v.try_into_value::<i64>(vm).ok())
                                                                    .unwrap_or(0) as u32;
                                                                script_params.save_command_queue.commands.push(SaveCommand::DeleteSave { slot });
                                                            },
                                                            "set_var" => {
                                                                if let Ok(key_obj) = vm.call_method(&cmd_tuple, "__getitem__", (1i32,)) {
                                                                    if let Ok(key_str) = key_obj.str(vm) {
                                                                        let key = key_str.as_str().to_string();
                                                                        if let Ok(val_obj) = vm.call_method(&cmd_tuple, "__getitem__", (2i32,)) {
                                                                            if let Ok(val_str) = val_obj.str(vm) {
                                                                                let value = val_str.as_str().to_string();
                                                                                script_params.save_command_queue.commands.push(SaveCommand::SetVariable { key, value });
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            },
                                                            // Dialogue commands
                                                            "dialogue_show" => {
                                                                if let Ok(text_obj) = vm.call_method(&cmd_tuple, "__getitem__", (1i32,)) {
                                                                    if let Ok(text_str) = text_obj.str(vm) {
                                                                        let text = text_str.as_str().to_string();
                                                                        let speaker = vm.call_method(&cmd_tuple, "__getitem__", (2i32,))
                                                                            .ok().and_then(|v| v.str(vm).ok())
                                                                            .map(|s| s.as_str().to_string())
                                                                            .unwrap_or_default();
                                                                        script_params.dialogue_command_queue.commands.push(DialogueCommand::Show { text, speaker });
                                                                    }
                                                                }
                                                            },
                                                            "dialogue_hide" => {
                                                                script_params.dialogue_command_queue.commands.push(DialogueCommand::Hide);
                                                            },
                                                            "dialogue_choices" => {
                                                                if let Ok(choices_obj) = vm.call_method(&cmd_tuple, "__getitem__", (1i32,)) {
                                                                    if let Ok(choices_str) = choices_obj.str(vm) {
                                                                        let choices: Vec<String> = choices_str.as_str()
                                                                            .split('|')
                                                                            .map(|s| s.to_string())
                                                                            .collect();
                                                                        script_params.dialogue_command_queue.commands.push(DialogueCommand::ShowChoices { choices });
                                                                    }
                                                                }
                                                            },
                                                            "dialogue_select" => {
                                                                let index = vm.call_method(&cmd_tuple, "__getitem__", (1i32,))
                                                                    .ok().and_then(|v| v.try_into_value::<i64>(vm).ok())
                                                                    .unwrap_or(-1) as i32;
                                                                script_params.dialogue_command_queue.commands.push(DialogueCommand::SelectChoice { index });
                                                            },
                                                            // Inventory commands
                                                            "inventory_add" => {
                                                                if let Ok(item_obj) = vm.call_method(&cmd_tuple, "__getitem__", (1i32,)) {
                                                                    if let Ok(item_str) = item_obj.str(vm) {
                                                                        let item = item_str.as_str().to_string();
                                                                        let quantity = vm.call_method(&cmd_tuple, "__getitem__", (2i32,))
                                                                            .ok().and_then(|v| v.try_into_value::<i64>(vm).ok())
                                                                            .unwrap_or(1) as u32;
                                                                        script_params.inventory_command_queue.commands.push(InventoryCommand::AddItem { item, quantity });
                                                                    }
                                                                }
                                                            },
                                                            "inventory_remove" => {
                                                                if let Ok(item_obj) = vm.call_method(&cmd_tuple, "__getitem__", (1i32,)) {
                                                                    if let Ok(item_str) = item_obj.str(vm) {
                                                                        let item = item_str.as_str().to_string();
                                                                        let quantity = vm.call_method(&cmd_tuple, "__getitem__", (2i32,))
                                                                            .ok().and_then(|v| v.try_into_value::<i64>(vm).ok())
                                                                            .unwrap_or(1) as u32;
                                                                        script_params.inventory_command_queue.commands.push(InventoryCommand::RemoveItem { item, quantity });
                                                                    }
                                                                }
                                                            },
                                                            "inventory_clear" => {
                                                                script_params.inventory_command_queue.commands.push(InventoryCommand::ClearInventory);
                                                            },
                                                            // Scene commands
                                                            "scene_load" => {
                                                                if let Ok(name_obj) = vm.call_method(&cmd_tuple, "__getitem__", (1i32,)) {
                                                                    if let Ok(name_str) = name_obj.str(vm) {
                                                                        let scene_name = name_str.as_str().to_string();
                                                                        script_params.scene_command_queue.commands.push(SceneCommand::LoadScene { scene_name });
                                                                    }
                                                                }
                                                            },
                                                            "scene_reload" => {
                                                                script_params.scene_command_queue.commands.push(SceneCommand::ReloadScene);
                                                            },
                                                            // Particle commands
                                                            "particle_spawn" => {
                                                                if let Ok(effect_obj) = vm.call_method(&cmd_tuple, "__getitem__", (1i32,)) {
                                                                    if let Ok(effect_str) = effect_obj.str(vm) {
                                                                        let effect = effect_str.as_str().to_string();
                                                                        let x = vm.call_method(&cmd_tuple, "__getitem__", (2i32,))
                                                                            .ok().and_then(|v| v.try_into_value::<f64>(vm).ok())
                                                                            .unwrap_or(0.0) as f32;
                                                                        let y = vm.call_method(&cmd_tuple, "__getitem__", (3i32,))
                                                                            .ok().and_then(|v| v.try_into_value::<f64>(vm).ok())
                                                                            .unwrap_or(0.0) as f32;
                                                                        let z = vm.call_method(&cmd_tuple, "__getitem__", (4i32,))
                                                                            .ok().and_then(|v| v.try_into_value::<f64>(vm).ok())
                                                                            .unwrap_or(0.0) as f32;
                                                                        let count = vm.call_method(&cmd_tuple, "__getitem__", (5i32,))
                                                                            .ok().and_then(|v| v.try_into_value::<i64>(vm).ok())
                                                                            .unwrap_or(10) as u32;
                                                                        script_params.particle_command_queue.commands.push(ParticleCommand::Spawn { effect, x, y, z, count });
                                                                    }
                                                                }
                                                            },
                                                            "particle_emit" => {
                                                                if let Ok(effect_obj) = vm.call_method(&cmd_tuple, "__getitem__", (1i32,)) {
                                                                    if let Ok(effect_str) = effect_obj.str(vm) {
                                                                        let effect = effect_str.as_str().to_string();
                                                                        script_params.particle_command_queue.commands.push(ParticleCommand::EmitOnEntity { effect, entity });
                                                                    }
                                                                }
                                                            },
                                                            "particle_stop" => {
                                                                script_params.particle_command_queue.commands.push(ParticleCommand::StopOnEntity { entity });
                                                            },
                                                            // Camera effect commands
                                                            "camera_shake" => {
                                                                let intensity = vm.call_method(&cmd_tuple, "__getitem__", (1i32,))
                                                                    .ok().and_then(|v| v.try_into_value::<f64>(vm).ok())
                                                                    .unwrap_or(0.5) as f32;
                                                                let duration = vm.call_method(&cmd_tuple, "__getitem__", (2i32,))
                                                                    .ok().and_then(|v| v.try_into_value::<f64>(vm).ok())
                                                                    .unwrap_or(0.3) as f32;
                                                                script_params.camera_effect_command_queue.commands.push(CameraEffectCommand::Shake { intensity, duration });
                                                            },
                                                            "camera_zoom" => {
                                                                let factor = vm.call_method(&cmd_tuple, "__getitem__", (1i32,))
                                                                    .ok().and_then(|v| v.try_into_value::<f64>(vm).ok())
                                                                    .unwrap_or(1.5) as f32;
                                                                let duration = vm.call_method(&cmd_tuple, "__getitem__", (2i32,))
                                                                    .ok().and_then(|v| v.try_into_value::<f64>(vm).ok())
                                                                    .unwrap_or(0.5) as f32;
                                                                script_params.camera_effect_command_queue.commands.push(CameraEffectCommand::Zoom { factor, duration });
                                                            },
                                                            "camera_reset_zoom" => {
                                                                script_params.camera_effect_command_queue.commands.push(CameraEffectCommand::ResetZoom);
                                                            },
                                                            "camera_fade_in" => {
                                                                let duration = vm.call_method(&cmd_tuple, "__getitem__", (1i32,))
                                                                    .ok().and_then(|v| v.try_into_value::<f64>(vm).ok())
                                                                    .unwrap_or(1.0) as f32;
                                                                script_params.camera_effect_command_queue.commands.push(CameraEffectCommand::FadeIn { duration });
                                                            },
                                                            "camera_fade_out" => {
                                                                let duration = vm.call_method(&cmd_tuple, "__getitem__", (1i32,))
                                                                    .ok().and_then(|v| v.try_into_value::<f64>(vm).ok())
                                                                    .unwrap_or(1.0) as f32;
                                                                script_params.camera_effect_command_queue.commands.push(CameraEffectCommand::FadeOut { duration });
                                                            },
                                                            "camera_flash" => {
                                                                let r = vm.call_method(&cmd_tuple, "__getitem__", (1i32,))
                                                                    .ok().and_then(|v| v.try_into_value::<f64>(vm).ok())
                                                                    .unwrap_or(1.0) as f32;
                                                                let g = vm.call_method(&cmd_tuple, "__getitem__", (2i32,))
                                                                    .ok().and_then(|v| v.try_into_value::<f64>(vm).ok())
                                                                    .unwrap_or(1.0) as f32;
                                                                let b = vm.call_method(&cmd_tuple, "__getitem__", (3i32,))
                                                                    .ok().and_then(|v| v.try_into_value::<f64>(vm).ok())
                                                                    .unwrap_or(1.0) as f32;
                                                                let duration = vm.call_method(&cmd_tuple, "__getitem__", (4i32,))
                                                                    .ok().and_then(|v| v.try_into_value::<f64>(vm).ok())
                                                                    .unwrap_or(0.1) as f32;
                                                                script_params.camera_effect_command_queue.commands.push(CameraEffectCommand::Flash { r, g, b, duration });
                                                            },
                                                            // Debug Drawing commands
                                                            "debug_line" => {
                                                                let x1 = vm.call_method(&cmd_tuple, "__getitem__", (1i32,)).ok().and_then(|v| v.try_into_value::<f64>(vm).ok()).unwrap_or(0.0) as f32;
                                                                let y1 = vm.call_method(&cmd_tuple, "__getitem__", (2i32,)).ok().and_then(|v| v.try_into_value::<f64>(vm).ok()).unwrap_or(0.0) as f32;
                                                                let z1 = vm.call_method(&cmd_tuple, "__getitem__", (3i32,)).ok().and_then(|v| v.try_into_value::<f64>(vm).ok()).unwrap_or(0.0) as f32;
                                                                let x2 = vm.call_method(&cmd_tuple, "__getitem__", (4i32,)).ok().and_then(|v| v.try_into_value::<f64>(vm).ok()).unwrap_or(0.0) as f32;
                                                                let y2 = vm.call_method(&cmd_tuple, "__getitem__", (5i32,)).ok().and_then(|v| v.try_into_value::<f64>(vm).ok()).unwrap_or(0.0) as f32;
                                                                let z2 = vm.call_method(&cmd_tuple, "__getitem__", (6i32,)).ok().and_then(|v| v.try_into_value::<f64>(vm).ok()).unwrap_or(0.0) as f32;
                                                                let r = vm.call_method(&cmd_tuple, "__getitem__", (7i32,)).ok().and_then(|v| v.try_into_value::<f64>(vm).ok()).unwrap_or(1.0) as f32;
                                                                let g = vm.call_method(&cmd_tuple, "__getitem__", (8i32,)).ok().and_then(|v| v.try_into_value::<f64>(vm).ok()).unwrap_or(0.0) as f32;
                                                                let b = vm.call_method(&cmd_tuple, "__getitem__", (9i32,)).ok().and_then(|v| v.try_into_value::<f64>(vm).ok()).unwrap_or(0.0) as f32;
                                                                let duration = vm.call_method(&cmd_tuple, "__getitem__", (10i32,)).ok().and_then(|v| v.try_into_value::<f64>(vm).ok()).unwrap_or(0.0) as f32;
                                                                script_params.debug_draw_queue.commands.push(DebugDrawCommand::Line {
                                                                    start: Vec3::new(x1, y1, z1),
                                                                    end: Vec3::new(x2, y2, z2),
                                                                    color: Color::srgb(r, g, b),
                                                                    duration,
                                                                });
                                                            },
                                                            "debug_box" => {
                                                                let x = vm.call_method(&cmd_tuple, "__getitem__", (1i32,)).ok().and_then(|v| v.try_into_value::<f64>(vm).ok()).unwrap_or(0.0) as f32;
                                                                let y = vm.call_method(&cmd_tuple, "__getitem__", (2i32,)).ok().and_then(|v| v.try_into_value::<f64>(vm).ok()).unwrap_or(0.0) as f32;
                                                                let z = vm.call_method(&cmd_tuple, "__getitem__", (3i32,)).ok().and_then(|v| v.try_into_value::<f64>(vm).ok()).unwrap_or(0.0) as f32;
                                                                let w = vm.call_method(&cmd_tuple, "__getitem__", (4i32,)).ok().and_then(|v| v.try_into_value::<f64>(vm).ok()).unwrap_or(1.0) as f32;
                                                                let h = vm.call_method(&cmd_tuple, "__getitem__", (5i32,)).ok().and_then(|v| v.try_into_value::<f64>(vm).ok()).unwrap_or(1.0) as f32;
                                                                let d = vm.call_method(&cmd_tuple, "__getitem__", (6i32,)).ok().and_then(|v| v.try_into_value::<f64>(vm).ok()).unwrap_or(1.0) as f32;
                                                                let r = vm.call_method(&cmd_tuple, "__getitem__", (7i32,)).ok().and_then(|v| v.try_into_value::<f64>(vm).ok()).unwrap_or(1.0) as f32;
                                                                let g = vm.call_method(&cmd_tuple, "__getitem__", (8i32,)).ok().and_then(|v| v.try_into_value::<f64>(vm).ok()).unwrap_or(1.0) as f32;
                                                                let b_col = vm.call_method(&cmd_tuple, "__getitem__", (9i32,)).ok().and_then(|v| v.try_into_value::<f64>(vm).ok()).unwrap_or(0.0) as f32;
                                                                let duration = vm.call_method(&cmd_tuple, "__getitem__", (10i32,)).ok().and_then(|v| v.try_into_value::<f64>(vm).ok()).unwrap_or(0.0) as f32;
                                                                script_params.debug_draw_queue.commands.push(DebugDrawCommand::Box {
                                                                    center: Vec3::new(x, y, z),
                                                                    size: Vec3::new(w, h, d),
                                                                    color: Color::srgb(r, g, b_col),
                                                                    duration,
                                                                });
                                                            },
                                                            "debug_sphere" => {
                                                                let x = vm.call_method(&cmd_tuple, "__getitem__", (1i32,)).ok().and_then(|v| v.try_into_value::<f64>(vm).ok()).unwrap_or(0.0) as f32;
                                                                let y = vm.call_method(&cmd_tuple, "__getitem__", (2i32,)).ok().and_then(|v| v.try_into_value::<f64>(vm).ok()).unwrap_or(0.0) as f32;
                                                                let z = vm.call_method(&cmd_tuple, "__getitem__", (3i32,)).ok().and_then(|v| v.try_into_value::<f64>(vm).ok()).unwrap_or(0.0) as f32;
                                                                let radius = vm.call_method(&cmd_tuple, "__getitem__", (4i32,)).ok().and_then(|v| v.try_into_value::<f64>(vm).ok()).unwrap_or(1.0) as f32;
                                                                let r = vm.call_method(&cmd_tuple, "__getitem__", (5i32,)).ok().and_then(|v| v.try_into_value::<f64>(vm).ok()).unwrap_or(0.0) as f32;
                                                                let g = vm.call_method(&cmd_tuple, "__getitem__", (6i32,)).ok().and_then(|v| v.try_into_value::<f64>(vm).ok()).unwrap_or(1.0) as f32;
                                                                let b_col = vm.call_method(&cmd_tuple, "__getitem__", (7i32,)).ok().and_then(|v| v.try_into_value::<f64>(vm).ok()).unwrap_or(1.0) as f32;
                                                                let duration = vm.call_method(&cmd_tuple, "__getitem__", (8i32,)).ok().and_then(|v| v.try_into_value::<f64>(vm).ok()).unwrap_or(0.0) as f32;
                                                                script_params.debug_draw_queue.commands.push(DebugDrawCommand::Sphere {
                                                                    center: Vec3::new(x, y, z),
                                                                    radius,
                                                                    color: Color::srgb(r, g, b_col),
                                                                    duration,
                                                                });
                                                            },
                                                            "debug_circle" => {
                                                                let x = vm.call_method(&cmd_tuple, "__getitem__", (1i32,)).ok().and_then(|v| v.try_into_value::<f64>(vm).ok()).unwrap_or(0.0) as f32;
                                                                let y = vm.call_method(&cmd_tuple, "__getitem__", (2i32,)).ok().and_then(|v| v.try_into_value::<f64>(vm).ok()).unwrap_or(0.0) as f32;
                                                                let z = vm.call_method(&cmd_tuple, "__getitem__", (3i32,)).ok().and_then(|v| v.try_into_value::<f64>(vm).ok()).unwrap_or(0.0) as f32;
                                                                let radius = vm.call_method(&cmd_tuple, "__getitem__", (4i32,)).ok().and_then(|v| v.try_into_value::<f64>(vm).ok()).unwrap_or(1.0) as f32;
                                                                let r = vm.call_method(&cmd_tuple, "__getitem__", (5i32,)).ok().and_then(|v| v.try_into_value::<f64>(vm).ok()).unwrap_or(1.0) as f32;
                                                                let g = vm.call_method(&cmd_tuple, "__getitem__", (6i32,)).ok().and_then(|v| v.try_into_value::<f64>(vm).ok()).unwrap_or(0.0) as f32;
                                                                let b_col = vm.call_method(&cmd_tuple, "__getitem__", (7i32,)).ok().and_then(|v| v.try_into_value::<f64>(vm).ok()).unwrap_or(1.0) as f32;
                                                                let duration = vm.call_method(&cmd_tuple, "__getitem__", (8i32,)).ok().and_then(|v| v.try_into_value::<f64>(vm).ok()).unwrap_or(0.0) as f32;
                                                                script_params.debug_draw_queue.commands.push(DebugDrawCommand::Circle {
                                                                    center: Vec3::new(x, y, z),
                                                                    radius,
                                                                    color: Color::srgb(r, g, b_col),
                                                                    duration,
                                                                });
                                                            },
                                                            "debug_clear" => {
                                                                script_params.debug_draw_queue.commands.push(DebugDrawCommand::Clear);
                                                            },
                                                            // Object Pool commands
                                                            "pool_get" => {
                                                                if let Ok(name_obj) = vm.call_method(&cmd_tuple, "__getitem__", (1i32,)) {
                                                                    if let Ok(name_str) = name_obj.str(vm) {
                                                                        let pool_name = name_str.as_str().to_string();
                                                                        script_params.pool_command_queue.commands.push(PoolCommand::Get { pool_name });
                                                                    }
                                                                }
                                                            },
                                                            "pool_release" => {
                                                                script_params.pool_command_queue.commands.push(PoolCommand::Release { entity });
                                                            },
                                                            "pool_prewarm" => {
                                                                if let Ok(name_obj) = vm.call_method(&cmd_tuple, "__getitem__", (1i32,)) {
                                                                    if let Ok(name_str) = name_obj.str(vm) {
                                                                        let pool_name = name_str.as_str().to_string();
                                                                        let count = vm.call_method(&cmd_tuple, "__getitem__", (2i32,))
                                                                            .ok().and_then(|v| v.try_into_value::<i64>(vm).ok())
                                                                            .unwrap_or(10) as u32;
                                                                        script_params.pool_command_queue.commands.push(PoolCommand::Prewarm { pool_name, count });
                                                                    }
                                                                }
                                                            },
                                                            "pool_clear" => {
                                                                if let Ok(name_obj) = vm.call_method(&cmd_tuple, "__getitem__", (1i32,)) {
                                                                    if let Ok(name_str) = name_obj.str(vm) {
                                                                        let pool_name = name_str.as_str().to_string();
                                                                        script_params.pool_command_queue.commands.push(PoolCommand::Clear { pool_name });
                                                                    }
                                                                }
                                                            },
                                                            _ => {
                                                                // Check for spawn command with string parameter
                                                                if cmd_name == "spawn" {
                                                                    // Get prefab name (item 1 is string, items 2-4 are x,y,z)
                                                                    if let Ok(prefab_obj) = vm.call_method(&cmd_tuple, "__getitem__", (1i32,)) {
                                                                        if let Ok(prefab_str) = prefab_obj.str(vm) {
                                                                            let prefab = prefab_str.as_str().to_string();
                                                                            // Get position from items 2, 3, 4
                                                                            let px = vm.call_method(&cmd_tuple, "__getitem__", (2i32,))
                                                                                .ok().and_then(|v| v.try_into_value::<f64>(vm).ok())
                                                                                .unwrap_or(0.0) as f32;
                                                                            let py = vm.call_method(&cmd_tuple, "__getitem__", (3i32,))
                                                                                .ok().and_then(|v| v.try_into_value::<f64>(vm).ok())
                                                                                .unwrap_or(0.0) as f32;
                                                                            let pz = vm.call_method(&cmd_tuple, "__getitem__", (4i32,))
                                                                                .ok().and_then(|v| v.try_into_value::<f64>(vm).ok())
                                                                                .unwrap_or(0.0) as f32;
                                                                            spawn_commands.borrow_mut().push((prefab, px, py, pz));
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        });

                        // Clear thread-local context
                        CURRENT_RAPIER_CONTEXT.with(|ctx| *ctx.borrow_mut() = None);

                        // Clear thread-local context
                        CURRENT_RAPIER_CONTEXT.with(|ctx| *ctx.borrow_mut() = None);

                        // Process spawn commands outside the closure
                        for (prefab, x, y, z) in spawn_commands.borrow().iter() {
                            let mesh = match prefab.as_str() {
                                "Sphere" | "sphere" => script_params.meshes.add(Sphere::new(0.5).mesh().ico(5).unwrap()),
                                "Plane" | "plane" => script_params.meshes.add(Plane3d::default().mesh().size(2.0, 2.0)),
                                _ => script_params.meshes.add(Cuboid::new(1.0, 1.0, 1.0)),  // Default to cube
                            };
                            
                            commands.spawn((
                                PbrBundle {
                                    mesh,
                                    material: script_params.materials.add(Color::srgb(0.8, 0.3, 0.3)),
                                    transform: Transform::from_xyz(*x, *y, *z),
                                    ..default()
                                },
                                Name::new(format!("Spawned {}", prefab)),
                            ));
                            console.add(LogType::Info, format!("🎯 Python spawned {} at ({:.1}, {:.1}, {:.1})", prefab, x, y, z));
                        }

                        if *should_destroy.borrow() {
                            commands.entity(entity).despawn_recursive();
                            console.add(LogType::Info, "💥 Entity destroyed by script".to_string());
                        }

                        // Mark as started after first run
                        if !has_started {
                            script_state.python_started.insert(entity);
                        }
                    }
                }
            }
        }
    }
}

fn execute_graph_events(
    graph: &NodeGraph,
    context: &mut ScriptContext,
    transforms: &mut Query<(&mut Transform, Option<&Name>)>,
    velocities: &mut Query<&mut Velocity>,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    animators: &mut Query<&mut AnimatorController>,
    rapier_context: &Res<RapierContext>,
) {
    // Collect event nodes
    let event_nodes: Vec<(usize, NodeType)> = graph
        .nodes
        .iter()
        .filter_map(|n| match &n.node_type {
            NodeType::EventStart
            | NodeType::EventUpdate
            | NodeType::EventFixedUpdate
            | NodeType::EventKeyPressed
            | NodeType::EventKeyReleased
            | NodeType::EventMouseClick
            | NodeType::EventTimer
            | NodeType::EventCustom => Some((n.id, n.node_type.clone())),
            _ => None,
        })
        .collect();

    for (node_id, node_type) in event_nodes {
        let should_execute = match &node_type {
            NodeType::EventStart => {
                let entity_key = context.target_entity.unwrap_or(Entity::PLACEHOLDER);
                let ran = context
                    .state
                    .entity_first_frames
                    .entry(entity_key)
                    .or_insert(false);
                if !*ran {
                    *ran = true;
                    true
                } else {
                    false
                }
            }
            NodeType::EventUpdate | NodeType::EventFixedUpdate => true,
            NodeType::EventKeyPressed => context.keyboard.get_just_pressed().count() > 0,
            NodeType::EventKeyReleased => context.keyboard.get_just_released().count() > 0,
            NodeType::EventMouseClick => context.mouse.just_pressed(MouseButton::Left),
            NodeType::EventTimer => {
                let interval = get_node_value(graph, node_id, "interval")
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(1.0);
                let timer = context.state.timers.entry(node_id).or_insert(0.0);
                *timer += context.delta_time;
                if *timer >= interval {
                    *timer = 0.0;
                    true
                } else {
                    false
                }
            }
            NodeType::EventCustom => {
                let event_name = get_node_value(graph, node_id, "event_name").unwrap_or_default();
                context.state.ui_events.iter().any(|e| e.function_name == event_name)
            }
            _ => false,
        };

        if should_execute {
            execute_flow(
                node_id, graph, context, transforms, velocities, commands, meshes, materials,
                animators, rapier_context,
            );
        }
    }
}

fn execute_flow(
    start_node_id: usize,
    graph: &NodeGraph,
    context: &mut ScriptContext,
    transforms: &mut Query<(&mut Transform, Option<&Name>)>,
    velocities: &mut Query<&mut Velocity>,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    animators: &mut Query<&mut AnimatorController>,
    rapier_context: &Res<RapierContext>,
) {
    let mut current_node_id = Some(start_node_id);
    let mut steps = 0;
    let max_steps = 500;

    while let Some(node_id) = current_node_id {
        if steps >= max_steps {
            context
                .console
                .add(LogType::Error, "⚠️ Script limit reached!".to_string());
            break;
        }
        steps += 1;

        let node = match graph.nodes.iter().find(|n| n.id == node_id) {
            Some(n) => n,
            None => break,
        };

        match &node.node_type {
            // === FLOW CONTROL ===
            NodeType::FlowBranch => {
                let condition =
                    evaluate_bool(graph, node_id, 1, context, animators).unwrap_or(false);
                current_node_id = if condition {
                    get_connected_node(graph, node_id, 0)
                } else {
                    get_connected_node(graph, node_id, 1)
                };
                continue;
            }
            NodeType::FlowSequence => {
                for i in 0..3 {
                    if let Some(next_id) = get_connected_node(graph, node_id, i) {
                        execute_flow(
                            next_id, graph, context, transforms, velocities, commands, meshes,
                            materials, animators, rapier_context,
                        );
                    }
                }
                current_node_id = None;
                continue;
            }
            NodeType::FlowForLoop => {
                let start_val =
                    evaluate_number(graph, node_id, 1, context, animators).unwrap_or(0.0) as i32;
                let end_val =
                    evaluate_number(graph, node_id, 2, context, animators).unwrap_or(10.0) as i32;

                for i in start_val..end_val {
                    context
                        .state
                        .variables
                        .insert("_loop_index".to_string(), ScriptValue::Number(i as f32));
                    if let Some(loop_id) = get_connected_node(graph, node_id, 0) {
                        execute_flow(
                            loop_id, graph, context, transforms, velocities, commands, meshes,
                            materials, animators, rapier_context,
                        );
                    }
                }
                current_node_id = get_connected_node(graph, node_id, 2);
                continue;
            }
            NodeType::FlowDoOnce => {
                let done = context.state.do_once_flags.entry(node_id).or_insert(false);
                if *done {
                    current_node_id = None;
                    continue;
                }
                *done = true;
            }
            NodeType::FlowFlipFlop => {
                let is_a = context.state.flip_flop_state.entry(node_id).or_insert(true);
                *is_a = !*is_a;
                current_node_id = if *is_a {
                    get_connected_node(graph, node_id, 0)
                } else {
                    get_connected_node(graph, node_id, 1)
                };
                continue;
            }

            // === VARIABLES ===
            NodeType::VarSet => {
                let name = get_node_value(graph, node_id, "name").unwrap_or("var".to_string());
                let value = evaluate_number(graph, node_id, 2, context, animators).unwrap_or(0.0);
                context
                    .state
                    .variables
                    .insert(name, ScriptValue::Number(value));
            }

            // === TRANSFORM ===
            NodeType::TransformTranslate => {
                let x = evaluate_number(graph, node_id, 2, context, animators).unwrap_or(0.0);
                let y = evaluate_number(graph, node_id, 3, context, animators).unwrap_or(0.0);
                let z = evaluate_number(graph, node_id, 4, context, animators).unwrap_or(0.0);

                if let Some(entity) = context.target_entity {
                    if let Ok((mut transform, _)) = transforms.get_mut(entity) {
                        transform.translation += Vec3::new(x, y, z) * context.delta_time;
                    }
                }
            }
            NodeType::TransformSetPosition => {
                let x = evaluate_number(graph, node_id, 2, context, animators).unwrap_or(0.0);
                let y = evaluate_number(graph, node_id, 3, context, animators).unwrap_or(0.0);
                let z = evaluate_number(graph, node_id, 4, context, animators).unwrap_or(0.0);

                if let Some(entity) = context.target_entity {
                    if let Ok((mut transform, _)) = transforms.get_mut(entity) {
                        transform.translation = Vec3::new(x, y, z);
                    }
                }
            }
            NodeType::TransformRotate => {
                let x = evaluate_number(graph, node_id, 2, context, animators).unwrap_or(0.0);
                let y = evaluate_number(graph, node_id, 3, context, animators).unwrap_or(0.0);
                let z = evaluate_number(graph, node_id, 4, context, animators).unwrap_or(0.0);

                if let Some(entity) = context.target_entity {
                    if let Ok((mut transform, _)) = transforms.get_mut(entity) {
                        transform.rotate_x(x * context.delta_time);
                        transform.rotate_y(y * context.delta_time);
                        transform.rotate_z(z * context.delta_time);
                    }
                }
            }

            // === PHYSICS ===
            NodeType::PhysicsAddForce | NodeType::PhysicsAddImpulse => {
                let x = evaluate_number(graph, node_id, 2, context, animators).unwrap_or(0.0);
                let y = evaluate_number(graph, node_id, 3, context, animators).unwrap_or(0.0);
                let z = evaluate_number(graph, node_id, 4, context, animators).unwrap_or(0.0);

                if let Some(entity) = context.target_entity {
                    if let Ok(mut velocity) = velocities.get_mut(entity) {
                        velocity.linvel += Vec3::new(x, y, z);
                    }
                }
            }
            NodeType::PhysicsSetVelocity => {
                let x = evaluate_number(graph, node_id, 2, context, animators).unwrap_or(0.0);
                let y = evaluate_number(graph, node_id, 3, context, animators).unwrap_or(0.0);
                let z = evaluate_number(graph, node_id, 4, context, animators).unwrap_or(0.0);

                if let Some(entity) = context.target_entity {
                    if let Ok(mut velocity) = velocities.get_mut(entity) {
                        velocity.linvel = Vec3::new(x, y, z);
                    }
                }
            }
            NodeType::PhysicsRaycast => {
                let origin = evaluate_vector3(graph, node_id, 0, context, animators).unwrap_or(Vec3::ZERO);
                let direction = evaluate_vector3(graph, node_id, 1, context, animators).unwrap_or(Vec3::Z);
                let distance = evaluate_number(graph, node_id, 2, context, animators).unwrap_or(100.0);

                let ray_pos = origin;
                let ray_dir = direction.normalize_or_zero();
                let max_toi = distance;
                let solid = true;
                let filter = QueryFilter::default();

                if let Some((entity, toi)) = rapier_context.cast_ray(
                    ray_pos, ray_dir, max_toi, solid, filter
                ) {
                    let hit_point = ray_pos + ray_dir * toi;
                    context.state.node_outputs.insert((node_id, 0), ScriptValue::Bool(true));
                    context.state.node_outputs.insert((node_id, 1), ScriptValue::Entity(Some(entity)));
                    context.state.node_outputs.insert((node_id, 2), ScriptValue::Vector3(hit_point.x, hit_point.y, hit_point.z));
                } else {
                    context.state.node_outputs.insert((node_id, 0), ScriptValue::Bool(false));
                    context.state.node_outputs.insert((node_id, 1), ScriptValue::Entity(None));
                    context.state.node_outputs.insert((node_id, 2), ScriptValue::Vector3(0.0, 0.0, 0.0));
                }
            }

            // === ENTITY ===
            NodeType::EntitySpawn => {
                let spawn_type =
                    get_node_value(graph, node_id, "type").unwrap_or("Cube".to_string());
                let x = evaluate_number(graph, node_id, 2, context, animators).unwrap_or(0.0);
                let y = evaluate_number(graph, node_id, 3, context, animators).unwrap_or(0.0);
                let z = evaluate_number(graph, node_id, 4, context, animators).unwrap_or(0.0);

                let mesh = match spawn_type.as_str() {
                    "Sphere" => meshes.add(Sphere::new(0.5).mesh().ico(5).unwrap()),
                    _ => meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
                };

                commands.spawn((
                    PbrBundle {
                        mesh,
                        material: materials.add(Color::srgb(0.8, 0.3, 0.3)),
                        transform: Transform::from_xyz(x, y, z),
                        ..default()
                    },
                    Name::new(format!("Spawned {}", spawn_type)),
                ));
                context.console.add(
                    LogType::Info,
                    format!("🎯 Spawned at ({:.1}, {:.1}, {:.1})", x, y, z),
                );
            }
            NodeType::EntityDestroy => {
                if let Some(entity) = context.target_entity {
                    commands.entity(entity).despawn_recursive();
                    context
                        .console
                        .add(LogType::Info, "💥 Destroyed".to_string());
                }
            }

            // === DEBUG ===
            NodeType::DebugPrint | NodeType::DebugLog => {
                let message = get_node_value(graph, node_id, "message")
                    .or_else(|| evaluate_string(graph, node_id, 1, context))
                    .unwrap_or("Hello!".to_string());
                context
                    .console
                    .add(LogType::Info, format!("📝 {}", message));
            }

            // === GAME ===
            NodeType::GamePause => {
                context.console.add(LogType::Info, "⏸️ Paused".to_string());
            }

            // === AUDIO ===
            NodeType::AudioPlaySound => {
                let sound = get_node_value(graph, node_id, "sound").unwrap_or("beep".to_string());
                context.console.add(LogType::Info, format!("🔊 {}", sound));
            }

            // === UI ===
            NodeType::UISetScore => {
                let score = evaluate_number(graph, node_id, 1, context, animators).unwrap_or(0.0);
                context
                    .console
                    .add(LogType::Info, format!("🎮 Score: {}", score as i32));
            }

            // === ANIMATION ===
            NodeType::AnimSetFloat => {
                let target = context.target_entity; // TODO: Support target input pin
                let name = get_node_value(graph, node_id, "name").unwrap_or_default();
                let value = evaluate_number(graph, node_id, 3, context, animators).unwrap_or(0.0);

                if let Some(entity) = target {
                    if let Ok(mut animator) = animators.get_mut(entity) {
                        animator.set_float(&name, value);
                    }
                }
            }
            NodeType::AnimSetBool => {
                let target = context.target_entity; // TODO: Support target input pin
                let name = get_node_value(graph, node_id, "name").unwrap_or_default();
                let value = evaluate_bool(graph, node_id, 3, context, animators).unwrap_or(false);

                if let Some(entity) = target {
                    if let Ok(mut animator) = animators.get_mut(entity) {
                        animator.set_bool(&name, value);
                    }
                }
            }
            NodeType::AnimSetTrigger => {
                let target = context.target_entity; // TODO: Support target input pin
                let name = get_node_value(graph, node_id, "name").unwrap_or_default();

                if let Some(entity) = target {
                    if let Ok(mut animator) = animators.get_mut(entity) {
                        animator.set_trigger(&name);
                    }
                }
            }
            
            // === TRANSFORM - Additional ===
            NodeType::TransformLookAt => {
                let target_x = evaluate_number(graph, node_id, 2, context, animators).unwrap_or(0.0);
                let target_y = evaluate_number(graph, node_id, 3, context, animators).unwrap_or(0.0);
                let target_z = evaluate_number(graph, node_id, 4, context, animators).unwrap_or(0.0);

                if let Some(entity) = context.target_entity {
                    if let Ok((mut transform, _)) = transforms.get_mut(entity) {
                        let target_pos = Vec3::new(target_x, target_y, target_z);
                        let direction = (target_pos - transform.translation).normalize_or_zero();
                        if direction != Vec3::ZERO {
                            transform.look_to(direction, Vec3::Y);
                        }
                    }
                }
            }
            NodeType::TransformSetRotation => {
                let x = evaluate_number(graph, node_id, 2, context, animators).unwrap_or(0.0);
                let y = evaluate_number(graph, node_id, 3, context, animators).unwrap_or(0.0);
                let z = evaluate_number(graph, node_id, 4, context, animators).unwrap_or(0.0);

                if let Some(entity) = context.target_entity {
                    if let Ok((mut transform, _)) = transforms.get_mut(entity) {
                        transform.rotation = Quat::from_euler(
                            bevy::math::EulerRot::XYZ,
                            x.to_radians(),
                            y.to_radians(),
                            z.to_radians()
                        );
                    }
                }
            }
            NodeType::TransformSetScale => {
                let x = evaluate_number(graph, node_id, 2, context, animators).unwrap_or(1.0);
                let y = evaluate_number(graph, node_id, 3, context, animators).unwrap_or(1.0);
                let z = evaluate_number(graph, node_id, 4, context, animators).unwrap_or(1.0);

                if let Some(entity) = context.target_entity {
                    if let Ok((mut transform, _)) = transforms.get_mut(entity) {
                        transform.scale = Vec3::new(x, y, z);
                    }
                }
            }
            
            // === PHYSICS - Additional ===
            NodeType::PhysicsGetVelocity => {
                // Returns velocity via output pins (handled in evaluate functions)
            }

            
            // === ENTITY - Additional ===
            NodeType::EntitySetActive => {
                let active = evaluate_bool(graph, node_id, 2, context, animators).unwrap_or(true);
                if let Some(entity) = context.target_entity {
                    // Note: Bevy doesn't have built-in "active" - we use visibility
                    context.console.add(LogType::Info, format!("👁️ Active: {}", active));
                }
            }
            
            // === AUDIO - Additional ===
            NodeType::AudioPlayMusic => {
                let music = get_node_value(graph, node_id, "music").unwrap_or("theme".to_string());
                context.console.add(LogType::Info, format!("🎵 Music: {}", music));
            }
            NodeType::AudioStopMusic => {
                context.console.add(LogType::Info, "⏹️ Music stopped".to_string());
            }
            NodeType::AudioSetVolume => {
                let volume = evaluate_number(graph, node_id, 1, context, animators).unwrap_or(1.0);
                context.console.add(LogType::Info, format!("🔊 Volume: {:.0}%", volume * 100.0));
            }
            
            // === ANIMATION - Play/Stop ===
            NodeType::AnimPlay => {
                let anim_name = get_node_value(graph, node_id, "animation").unwrap_or("default".to_string());
                if let Some(entity) = context.target_entity {
                    if let Ok(mut animator) = animators.get_mut(entity) {
                        animator.set_trigger(&anim_name);
                    }
                }
                context.console.add(LogType::Info, format!("▶️ Animation: {}", anim_name));
            }
            NodeType::AnimStop => {
                context.console.add(LogType::Info, "⏹️ Animation stopped".to_string());
            }

            _ => {}
        }

        current_node_id = get_connected_node(graph, node_id, 0);
    }
}

// === HELPER FUNCTIONS ===

fn get_connected_node(graph: &NodeGraph, node_id: usize, output_pin: usize) -> Option<usize> {
    graph
        .connections
        .iter()
        .find(|(s_id, s_pin, _, _)| *s_id == node_id && *s_pin == output_pin)
        .map(|(_, _, e_id, _)| *e_id)
}

fn get_node_value(graph: &NodeGraph, node_id: usize, key: &str) -> Option<String> {
    graph
        .nodes
        .iter()
        .find(|n| n.id == node_id)
        .and_then(|n| n.values.get(key).cloned())
}

fn evaluate_number(
    graph: &NodeGraph,
    node_id: usize,
    input_pin: usize,
    context: &ScriptContext,
    animators: &mut Query<&mut AnimatorController>,
) -> Option<f32> {
    for (s_id, s_pin, e_id, e_pin) in &graph.connections {
        if *e_id == node_id && *e_pin == input_pin {
            if let Some(source) = graph.nodes.iter().find(|n| n.id == *s_id) {
                match &source.node_type {
                    NodeType::VarNumber => {
                        return source
                            .values
                            .get("value")
                            .and_then(|v| v.parse::<f32>().ok());
                    }
                    NodeType::MathAdd => {
                        let a = evaluate_number(graph, *s_id, 0, context, animators).unwrap_or(0.0);
                        let b = evaluate_number(graph, *s_id, 1, context, animators).unwrap_or(0.0);
                        return Some(a + b);
                    }
                    NodeType::MathSubtract => {
                        let a = evaluate_number(graph, *s_id, 0, context, animators).unwrap_or(0.0);
                        let b = evaluate_number(graph, *s_id, 1, context, animators).unwrap_or(0.0);
                        return Some(a - b);
                    }
                    NodeType::MathMultiply => {
                        let a = evaluate_number(graph, *s_id, 0, context, animators).unwrap_or(0.0);
                        let b = evaluate_number(graph, *s_id, 1, context, animators).unwrap_or(0.0);
                        return Some(a * b);
                    }
                    NodeType::MathDivide => {
                        let a = evaluate_number(graph, *s_id, 0, context, animators).unwrap_or(0.0);
                        let b = evaluate_number(graph, *s_id, 1, context, animators).unwrap_or(1.0);
                        return Some(if b != 0.0 { a / b } else { 0.0 });
                    }
                    NodeType::MathRandom => {
                        return Some(rand::random::<f32>());
                    }
                    NodeType::MathRandomRange => {
                        let min =
                            evaluate_number(graph, *s_id, 0, context, animators).unwrap_or(0.0);
                        let max =
                            evaluate_number(graph, *s_id, 1, context, animators).unwrap_or(1.0);
                        return Some(min + rand::random::<f32>() * (max - min));
                    }
                    NodeType::TimeGetDelta => {
                        return Some(context.delta_time);
                    }
                    NodeType::TimeGetElapsed => {
                        return Some(context.elapsed_time);
                    }
                    NodeType::InputGetAxis => {
                        let h = if context.keyboard.pressed(KeyCode::KeyD) {
                            1.0
                        } else if context.keyboard.pressed(KeyCode::KeyA) {
                            -1.0
                        } else {
                            0.0
                        };
                        let v = if context.keyboard.pressed(KeyCode::KeyW) {
                            1.0
                        } else if context.keyboard.pressed(KeyCode::KeyS) {
                            -1.0
                        } else {
                            0.0
                        };
                        return Some(if *s_pin == 0 { h } else { v });
                    }
                    NodeType::VarGet => {
                        let name = source.values.get("name").cloned().unwrap_or_default();
                        if let Some(ScriptValue::Number(v)) = context.state.variables.get(&name) {
                            return Some(*v);
                        }
                    }
                    NodeType::AnimGetFloat => {
                        let target = context.target_entity; // TODO: Support target input pin
                        let name = source.values.get("name").cloned().unwrap_or_default();
                        if let Some(entity) = target {
                            if let Ok(animator) = animators.get(entity) {
                                return Some(animator.get_float(&name));
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    None
}

fn evaluate_bool(
    graph: &NodeGraph,
    node_id: usize,
    input_pin: usize,
    context: &ScriptContext,
    animators: &mut Query<&mut AnimatorController>,
) -> Option<bool> {
    for (s_id, s_pin, e_id, e_pin) in &graph.connections {
        if *e_id == node_id && *e_pin == input_pin {
            if let Some(source) = graph.nodes.iter().find(|n| n.id == *s_id) {
                match &source.node_type {
                    NodeType::VarBool => {
                        return source.values.get("value").map(|v| v == "true");
                    }
                    NodeType::LogicAnd => {
                        let a = evaluate_bool(graph, *s_id, 0, context, animators).unwrap_or(false);
                        let b = evaluate_bool(graph, *s_id, 1, context, animators).unwrap_or(false);
                        return Some(a && b);
                    }
                    NodeType::LogicOr => {
                        let a = evaluate_bool(graph, *s_id, 0, context, animators).unwrap_or(false);
                        let b = evaluate_bool(graph, *s_id, 1, context, animators).unwrap_or(false);
                        return Some(a || b);
                    }
                    NodeType::LogicNot => {
                        let v = evaluate_bool(graph, *s_id, 0, context, animators).unwrap_or(false);
                        return Some(!v);
                    }
                    NodeType::LogicEquals => {
                        let a = evaluate_number(graph, *s_id, 0, context, animators).unwrap_or(0.0);
                        let b = evaluate_number(graph, *s_id, 1, context, animators).unwrap_or(0.0);
                        return Some((a - b).abs() < 0.0001);
                    }
                    NodeType::LogicGreater => {
                        let a = evaluate_number(graph, *s_id, 0, context, animators).unwrap_or(0.0);
                        let b = evaluate_number(graph, *s_id, 1, context, animators).unwrap_or(0.0);
                        return Some(a > b);
                    }
                    NodeType::LogicLess => {
                        let a = evaluate_number(graph, *s_id, 0, context, animators).unwrap_or(0.0);
                        let b = evaluate_number(graph, *s_id, 1, context, animators).unwrap_or(0.0);
                        return Some(a < b);
                    }
                    NodeType::InputGetKey | NodeType::InputGetKeyDown => {
                        let key = source.values.get("key").cloned().unwrap_or("W".to_string());
                        let key_code = string_to_keycode(&key);
                        return Some(context.keyboard.pressed(key_code));
                    }
                    NodeType::AnimGetBool => {
                        let target = context.target_entity; // TODO: Support target input pin
                        let name = source.values.get("name").cloned().unwrap_or_default();
                        if let Some(entity) = target {
                            if let Ok(animator) = animators.get(entity) {
                                return Some(animator.get_bool(&name));
                            }
                        }
                    }
                    NodeType::PhysicsRaycast => {
                        if let Some(ScriptValue::Bool(hit)) = context.state.node_outputs.get(&(*s_id, *s_pin)) {
                            return Some(*hit);
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    None
}

fn evaluate_string(
    graph: &NodeGraph,
    node_id: usize,
    input_pin: usize,
    _context: &ScriptContext,
) -> Option<String> {
    for (s_id, _s_pin, e_id, e_pin) in &graph.connections {
        if *e_id == node_id && *e_pin == input_pin {
            if let Some(source) = graph.nodes.iter().find(|n| n.id == *s_id) {
                if let NodeType::VarString = &source.node_type {
                    return source.values.get("value").cloned();
                }
            }
        }
    }
    None
}

fn evaluate_vector3(
    graph: &NodeGraph,
    node_id: usize,
    input_pin: usize,
    context: &ScriptContext,
    animators: &mut Query<&mut AnimatorController>,
) -> Option<Vec3> {
    for (s_id, s_pin, e_id, e_pin) in &graph.connections {
        if *e_id == node_id && *e_pin == input_pin {
            if let Some(source) = graph.nodes.iter().find(|n| n.id == *s_id) {
                match &source.node_type {
                    NodeType::VarVector3 => {
                        return source
                            .values
                            .get("value")
                            .and_then(|v| {
                                let parts: Vec<&str> = v.split(',').collect();
                                if parts.len() == 3 {
                                    Some(Vec3::new(
                                        parts[0].parse().unwrap_or(0.0),
                                        parts[1].parse().unwrap_or(0.0),
                                        parts[2].parse().unwrap_or(0.0),
                                    ))
                                } else {
                                    None
                                }
                            });
                    }
                    NodeType::VectorMake => {
                        let x = evaluate_number(graph, *s_id, 0, context, animators).unwrap_or(0.0);
                        let y = evaluate_number(graph, *s_id, 1, context, animators).unwrap_or(0.0);
                        let z = evaluate_number(graph, *s_id, 2, context, animators).unwrap_or(0.0);
                        return Some(Vec3::new(x, y, z));
                    }
                    NodeType::VectorAdd => {
                        let a = evaluate_vector3(graph, *s_id, 0, context, animators).unwrap_or(Vec3::ZERO);
                        let b = evaluate_vector3(graph, *s_id, 1, context, animators).unwrap_or(Vec3::ZERO);
                        return Some(a + b);
                    }
                    NodeType::VectorSubtract => {
                        let a = evaluate_vector3(graph, *s_id, 0, context, animators).unwrap_or(Vec3::ZERO);
                        let b = evaluate_vector3(graph, *s_id, 1, context, animators).unwrap_or(Vec3::ZERO);
                        return Some(a - b);
                    }
                    NodeType::VectorMultiply => {
                        let v = evaluate_vector3(graph, *s_id, 0, context, animators).unwrap_or(Vec3::ZERO);
                        let s = evaluate_number(graph, *s_id, 1, context, animators).unwrap_or(1.0);
                        return Some(v * s);
                    }
                    NodeType::VectorNormalize => {
                        let v = evaluate_vector3(graph, *s_id, 0, context, animators).unwrap_or(Vec3::ZERO);
                        return Some(v.normalize_or_zero());
                    }
                    NodeType::VectorCross => {
                        let a = evaluate_vector3(graph, *s_id, 0, context, animators).unwrap_or(Vec3::ZERO);
                        let b = evaluate_vector3(graph, *s_id, 1, context, animators).unwrap_or(Vec3::ZERO);
                        return Some(a.cross(b));
                    }
                    NodeType::VectorLerp => {
                        let a = evaluate_vector3(graph, *s_id, 0, context, animators).unwrap_or(Vec3::ZERO);
                        let b = evaluate_vector3(graph, *s_id, 1, context, animators).unwrap_or(Vec3::ZERO);
                        let t = evaluate_number(graph, *s_id, 2, context, animators).unwrap_or(0.0);
                        return Some(a.lerp(b, t));
                    }
                    NodeType::TransformGetPosition => {
                        let target = evaluate_entity(graph, *s_id, 0, context, animators).or(context.target_entity);
                        if let Some(_entity) = target {
                            // Note: We don't have direct access to transforms here easily without passing Query
                            // But we can try to use simulated_velocities or just return ZERO if not available
                            // Ideally, we should pass Transform query to evaluate functions
                            return Some(Vec3::ZERO); // Placeholder
                        }
                    }
                    NodeType::PhysicsRaycast => {
                        if let Some(ScriptValue::Vector3(x, y, z)) = context.state.node_outputs.get(&(*s_id, *s_pin)) {
                            return Some(Vec3::new(*x, *y, *z));
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    None
}

fn evaluate_entity(
    graph: &NodeGraph,
    node_id: usize,
    input_pin: usize,
    context: &ScriptContext,
    animators: &mut Query<&mut AnimatorController>,
) -> Option<Entity> {
    for (s_id, s_pin, e_id, e_pin) in &graph.connections {
        if *e_id == node_id && *e_pin == input_pin {
            if let Some(source) = graph.nodes.iter().find(|n| n.id == *s_id) {
                match &source.node_type {
                    NodeType::EntityGetSelf => {
                        return context.target_entity;
                    }
                    NodeType::PhysicsRaycast => {
                        if let Some(ScriptValue::Entity(e)) = context.state.node_outputs.get(&(*s_id, *s_pin)) {
                            return *e;
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    None
}

fn string_to_keycode(key: &str) -> KeyCode {
    match key.to_uppercase().as_str() {
        "W" => KeyCode::KeyW,
        "A" => KeyCode::KeyA,
        "S" => KeyCode::KeyS,
        "D" => KeyCode::KeyD,
        "SPACE" => KeyCode::Space,
        "SHIFT" => KeyCode::ShiftLeft,
        "CTRL" => KeyCode::ControlLeft,
        "UP" => KeyCode::ArrowUp,
        "DOWN" => KeyCode::ArrowDown,
        "LEFT" => KeyCode::ArrowLeft,
        "RIGHT" => KeyCode::ArrowRight,
        "E" => KeyCode::KeyE,
        "Q" => KeyCode::KeyQ,
        "F" => KeyCode::KeyF,
        "R" => KeyCode::KeyR,
        "1" => KeyCode::Digit1,
        "2" => KeyCode::Digit2,
        "3" => KeyCode::Digit3,
        _ => KeyCode::KeyW,
    }
}
