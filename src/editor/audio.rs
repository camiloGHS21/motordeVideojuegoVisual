// Audio System - Sound effects and music playback
// Similar to Unity AudioSource / Godot AudioStreamPlayer

use bevy::prelude::*;

use bevy_egui::egui;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ============================================================================
// AUDIO CHANNEL (for mixer)
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum AudioChannel {
    #[default]
    Master,
    Music,
    SFX,
    Ambient,
    Voice,
    UI,
}

impl AudioChannel {
    pub fn all() -> &'static [AudioChannel] {
        &[
            AudioChannel::Master,
            AudioChannel::Music,
            AudioChannel::SFX,
            AudioChannel::Ambient,
            AudioChannel::Voice,
            AudioChannel::UI,
        ]
    }

    pub fn name(&self) -> &'static str {
        match self {
            AudioChannel::Master => "Master",
            AudioChannel::Music => "Music",
            AudioChannel::SFX => "SFX",
            AudioChannel::Ambient => "Ambient",
            AudioChannel::Voice => "Voice",
            AudioChannel::UI => "UI",
        }
    }

    pub fn icon(&self) -> &'static str {
        match self {
            AudioChannel::Master => "🔊",
            AudioChannel::Music => "🎵",
            AudioChannel::SFX => "💥",
            AudioChannel::Ambient => "🌿",
            AudioChannel::Voice => "🗣️",
            AudioChannel::UI => "🖱️",
        }
    }
}

// ============================================================================
// AUDIO ROLLOFF MODE
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Default)]
pub enum AudioRolloffMode {
    #[default]
    Linear,
    Logarithmic,
    Custom(f32), // Custom exponent
}

impl AudioRolloffMode {
    pub fn calculate_attenuation(&self, distance: f32, min_dist: f32, max_dist: f32) -> f32 {
        if distance <= min_dist {
            return 1.0;
        }
        if distance >= max_dist {
            return 0.0;
        }

        let normalized = (distance - min_dist) / (max_dist - min_dist);

        match self {
            AudioRolloffMode::Linear => 1.0 - normalized,
            AudioRolloffMode::Logarithmic => {
                // Logarithmic falloff (more realistic)
                (1.0 - normalized.sqrt()).max(0.0)
            }
            AudioRolloffMode::Custom(exponent) => (1.0 - normalized.powf(*exponent)).max(0.0),
        }
    }
}

// ============================================================================
// AUDIO LISTENER COMPONENT
// ============================================================================

/// Marks an entity as the audio listener (usually the camera or player)
#[derive(Component, Default)]
pub struct AudioListener {
    pub velocity: Vec3, // For doppler effect
}

// ============================================================================
// AUDIO SOURCE COMPONENT
// ============================================================================

/// Component for playing audio on an entity
#[derive(Component)]
pub struct AudioSource {
    pub clip: String,
    pub volume: f32,
    pub pitch: f32,
    pub looping: bool,
    pub spatial: bool,
    pub min_distance: f32,
    pub max_distance: f32,
    pub play_on_awake: bool,
    pub is_playing: bool,
    pub current_time: f32,
    // New fields
    pub channel: AudioChannel,
    pub rolloff_mode: AudioRolloffMode,
    pub doppler_level: f32, // 0.0 = no doppler, 1.0 = full doppler
    pub spread: f32,        // Stereo spread angle (0-360)
    pub priority: u8,       // 0 = highest, 255 = lowest
    pub velocity: Vec3,     // For doppler effect
    pub reverb_mix: f32,    // 0.0-1.0 reverb blend
}

impl Default for AudioSource {
    fn default() -> Self {
        Self {
            clip: String::new(),
            volume: 1.0,
            pitch: 1.0,
            looping: false,
            spatial: true,
            min_distance: 1.0,
            max_distance: 50.0,
            play_on_awake: false,
            is_playing: false,
            current_time: 0.0,
            channel: AudioChannel::SFX,
            rolloff_mode: AudioRolloffMode::Linear,
            doppler_level: 1.0,
            spread: 0.0,
            priority: 128,
            velocity: Vec3::ZERO,
            reverb_mix: 0.0,
        }
    }
}

impl AudioSource {
    pub fn play(&mut self) {
        self.is_playing = true;
        self.current_time = 0.0;
    }

    pub fn stop(&mut self) {
        self.is_playing = false;
        self.current_time = 0.0;
    }

    pub fn pause(&mut self) {
        self.is_playing = false;
    }
}

// ============================================================================
// AUDIO MANAGER RESOURCE
// ============================================================================

/// Channel settings for the mixer
#[derive(Clone, Default)]
pub struct ChannelSettings {
    pub volume: f32,
    pub muted: bool,
    pub solo: bool,
}

impl ChannelSettings {
    pub fn new() -> Self {
        Self {
            volume: 1.0,
            muted: false,
            solo: false,
        }
    }
}

#[derive(Resource)]
pub struct AudioManager {
    pub channels: HashMap<AudioChannel, ChannelSettings>,
    pub loaded_clips: HashMap<String, AudioClipInfo>,
    pub current_music: Option<String>,
    pub music_playing: bool,
    // Global effects
    pub reverb_enabled: bool,
    pub reverb_room_size: f32,
    pub reverb_damping: f32,
    pub lowpass_cutoff: f32, // Hz, 0 = disabled
}

impl Default for AudioManager {
    fn default() -> Self {
        let mut channels = HashMap::new();
        for channel in AudioChannel::all() {
            channels.insert(*channel, ChannelSettings::new());
        }

        Self {
            channels,
            loaded_clips: HashMap::new(),
            current_music: None,
            music_playing: false,
            reverb_enabled: false,
            reverb_room_size: 0.5,
            reverb_damping: 0.5,
            lowpass_cutoff: 0.0,
        }
    }
}

impl AudioManager {
    pub fn new() -> Self {
        Self::default()
    }

    /// Get effective volume for a channel (considers master and mute/solo)
    pub fn get_channel_volume(&self, channel: AudioChannel) -> f32 {
        let master = self
            .channels
            .get(&AudioChannel::Master)
            .map(|s| if s.muted { 0.0 } else { s.volume })
            .unwrap_or(1.0);

        let default_settings = ChannelSettings::new();
        let channel_settings = self.channels.get(&channel).unwrap_or(&default_settings);

        // Check for solo - if any channel is soloed, only soloed channels play
        let any_solo = self.channels.values().any(|s| s.solo);
        if any_solo && !channel_settings.solo {
            return 0.0;
        }

        if channel_settings.muted {
            return 0.0;
        }

        master * channel_settings.volume
    }

    pub fn set_channel_volume(&mut self, channel: AudioChannel, volume: f32) {
        if let Some(settings) = self.channels.get_mut(&channel) {
            settings.volume = volume.clamp(0.0, 1.0);
        }
    }

    pub fn play_sfx(&mut self, clip: &str, volume: f32) {
        let channel_vol = self.get_channel_volume(AudioChannel::SFX);
        info!(
            "🔊 Playing SFX: {} at volume {}",
            clip,
            volume * channel_vol
        );
    }

    pub fn play_music(&mut self, clip: &str) {
        self.current_music = Some(clip.to_string());
        self.music_playing = true;
        info!("🎵 Playing Music: {}", clip);
    }

    pub fn stop_music(&mut self) {
        self.music_playing = false;
        info!("🎵 Music stopped");
    }
}

#[derive(Clone)]
pub struct AudioClipInfo {
    pub name: String,
    pub duration: f32,
    pub channels: u8,
    pub sample_rate: u32,
}

// ============================================================================
// AUDIO PRESETS
// ============================================================================

#[derive(Clone, Serialize, Deserialize)]
pub enum AudioPreset {
    SFX,
    Music,
    Ambient,
    Voice,
    UI,
}

impl AudioSource {
    pub fn sfx(clip: &str) -> Self {
        Self {
            clip: clip.to_string(),
            channel: AudioChannel::SFX,
            spatial: true,
            min_distance: 1.0,
            max_distance: 20.0,
            ..Default::default()
        }
    }

    pub fn music(clip: &str) -> Self {
        Self {
            clip: clip.to_string(),
            channel: AudioChannel::Music,
            volume: 0.7,
            looping: true,
            spatial: false,
            play_on_awake: true,
            ..Default::default()
        }
    }

    pub fn ambient(clip: &str) -> Self {
        Self {
            clip: clip.to_string(),
            channel: AudioChannel::Ambient,
            volume: 0.5,
            looping: true,
            spatial: true,
            min_distance: 5.0,
            max_distance: 50.0,
            play_on_awake: true,
            ..Default::default()
        }
    }

    pub fn voice(clip: &str) -> Self {
        Self {
            clip: clip.to_string(),
            channel: AudioChannel::Voice,
            spatial: true,
            priority: 64, // Higher priority for dialogue
            ..Default::default()
        }
    }

    pub fn ui_sound(clip: &str) -> Self {
        Self {
            clip: clip.to_string(),
            channel: AudioChannel::UI,
            spatial: false,
            priority: 32, // Highest priority for UI
            ..Default::default()
        }
    }
}

// ============================================================================
// AUDIO SYSTEMS
// ============================================================================

pub fn audio_startup_system(mut audio_query: Query<&mut AudioSource, Added<AudioSource>>) {
    for mut source in audio_query.iter_mut() {
        if source.play_on_awake && !source.clip.is_empty() {
            source.play();
        }
    }
}

pub fn audio_playback_system(
    time: Res<Time>,
    mut audio_query: Query<(&mut AudioSource, Option<&GlobalTransform>)>,
    listener_query: Query<(&GlobalTransform, Option<&AudioListener>)>,
    audio_manager: Res<AudioManager>,
) {
    // Find the audio listener (fallback to first camera position)
    let (listener_pos, listener_velocity) = listener_query
        .iter()
        .next()
        .map(|(t, l)| {
            (
                t.translation(),
                l.map(|al| al.velocity).unwrap_or(Vec3::ZERO),
            )
        })
        .unwrap_or((Vec3::ZERO, Vec3::ZERO));

    for (mut source, transform) in audio_query.iter_mut() {
        if !source.is_playing {
            continue;
        }

        // Get channel volume
        let channel_volume = audio_manager.get_channel_volume(source.channel);

        // Calculate spatial attenuation using rolloff mode
        let spatial_volume = if source.spatial {
            if let Some(t) = transform {
                let distance = t.translation().distance(listener_pos);
                source.rolloff_mode.calculate_attenuation(
                    distance,
                    source.min_distance,
                    source.max_distance,
                )
            } else {
                1.0
            }
        } else {
            1.0
        };

        // Calculate doppler effect (pitch shift based on relative velocity)
        let doppler_pitch = if source.spatial && source.doppler_level > 0.0 {
            if let Some(t) = transform {
                let relative_velocity = source.velocity - listener_velocity;
                let direction = (t.translation() - listener_pos).normalize_or_zero();
                let speed_of_sound = 343.0; // m/s
                let relative_speed = relative_velocity.dot(direction);
                let doppler = 1.0 - (relative_speed / speed_of_sound) * source.doppler_level;
                doppler.clamp(0.5, 2.0) // Limit doppler range
            } else {
                1.0
            }
        } else {
            1.0
        };

        let _final_volume = source.volume * spatial_volume * channel_volume;
        let _final_pitch = source.pitch * doppler_pitch;

        // Simulate audio time
        source.current_time += time.delta_seconds() * source.pitch * doppler_pitch;

        // In real implementation, you'd integrate with bevy_audio or kira
    }
}

// ============================================================================
// AUDIO INSPECTOR UI
// ============================================================================

pub fn audio_inspector_ui(ui: &mut egui::Ui, source: &mut AudioSource) {
    ui.collapsing("🔊 Audio Source", |ui| {
        // Clip name
        ui.horizontal(|ui| {
            ui.label("Clip:");
            ui.text_edit_singleline(&mut source.clip);
        });

        // Channel selector
        ui.horizontal(|ui| {
            ui.label("Channel:");
            egui::ComboBox::from_id_source("audio_channel")
                .selected_text(source.channel.name())
                .show_ui(ui, |ui| {
                    for channel in AudioChannel::all() {
                        if *channel != AudioChannel::Master {
                            if ui
                                .selectable_label(source.channel == *channel, channel.name())
                                .clicked()
                            {
                                source.channel = *channel;
                            }
                        }
                    }
                });
        });

        ui.separator();

        // Playback controls
        ui.horizontal(|ui| {
            if ui
                .button(if source.is_playing {
                    "⏸ Pause"
                } else {
                    "▶ Play"
                })
                .clicked()
            {
                if source.is_playing {
                    source.pause();
                } else {
                    source.play();
                }
            }
            if ui.button("⏹ Stop").clicked() {
                source.stop();
            }
        });

        ui.separator();

        // Volume
        ui.horizontal(|ui| {
            ui.label("Volume:");
            ui.add(egui::Slider::new(&mut source.volume, 0.0..=1.0));
        });

        // Pitch
        ui.horizontal(|ui| {
            ui.label("Pitch:");
            ui.add(egui::Slider::new(&mut source.pitch, 0.1..=3.0));
        });

        // Priority
        ui.horizontal(|ui| {
            ui.label("Priority:");
            let mut priority_i32 = source.priority as i32;
            if ui
                .add(egui::Slider::new(&mut priority_i32, 0..=255))
                .changed()
            {
                source.priority = priority_i32 as u8;
            }
        });

        ui.separator();

        // Options
        ui.checkbox(&mut source.looping, "Loop");
        ui.checkbox(&mut source.spatial, "3D Spatial");
        ui.checkbox(&mut source.play_on_awake, "Play on Awake");

        if source.spatial {
            ui.separator();
            ui.label("🔉 Spatial Settings:");

            // Rolloff mode
            ui.horizontal(|ui| {
                ui.label("Rolloff:");
                egui::ComboBox::from_id_source("rolloff_mode")
                    .selected_text(match source.rolloff_mode {
                        AudioRolloffMode::Linear => "Linear",
                        AudioRolloffMode::Logarithmic => "Logarithmic",
                        AudioRolloffMode::Custom(_) => "Custom",
                    })
                    .show_ui(ui, |ui| {
                        if ui
                            .selectable_label(
                                matches!(source.rolloff_mode, AudioRolloffMode::Linear),
                                "Linear",
                            )
                            .clicked()
                        {
                            source.rolloff_mode = AudioRolloffMode::Linear;
                        }
                        if ui
                            .selectable_label(
                                matches!(source.rolloff_mode, AudioRolloffMode::Logarithmic),
                                "Logarithmic",
                            )
                            .clicked()
                        {
                            source.rolloff_mode = AudioRolloffMode::Logarithmic;
                        }
                        if ui
                            .selectable_label(
                                matches!(source.rolloff_mode, AudioRolloffMode::Custom(_)),
                                "Custom",
                            )
                            .clicked()
                        {
                            source.rolloff_mode = AudioRolloffMode::Custom(1.0);
                        }
                    });
            });

            if let AudioRolloffMode::Custom(ref mut exp) = source.rolloff_mode {
                ui.horizontal(|ui| {
                    ui.label("Exponent:");
                    ui.add(egui::DragValue::new(exp).speed(0.1).range(0.1..=5.0));
                });
            }

            ui.horizontal(|ui| {
                ui.label("Min Distance:");
                ui.add(egui::DragValue::new(&mut source.min_distance).speed(0.1));
            });
            ui.horizontal(|ui| {
                ui.label("Max Distance:");
                ui.add(egui::DragValue::new(&mut source.max_distance).speed(1.0));
            });

            ui.separator();
            ui.label("🎚️ Doppler Effect:");
            ui.horizontal(|ui| {
                ui.label("Doppler Level:");
                ui.add(egui::Slider::new(&mut source.doppler_level, 0.0..=2.0));
            });

            ui.horizontal(|ui| {
                ui.label("Stereo Spread:");
                ui.add(egui::Slider::new(&mut source.spread, 0.0..=360.0).suffix("°"));
            });

            ui.horizontal(|ui| {
                ui.label("Reverb Mix:");
                ui.add(egui::Slider::new(&mut source.reverb_mix, 0.0..=1.0));
            });
        }

        ui.separator();
        ui.label(format!(
            "Status: {}",
            if source.is_playing {
                "Playing"
            } else {
                "Stopped"
            }
        ));
    });
}

// ============================================================================
// AUDIO MIXER UI
// ============================================================================

pub fn audio_mixer_ui(ui: &mut egui::Ui, manager: &mut AudioManager) {
    ui.heading("🎛️ Audio Mixer");
    ui.separator();

    // Channel strips
    for channel in AudioChannel::all() {
        if let Some(settings) = manager.channels.get_mut(channel) {
            ui.horizontal(|ui| {
                ui.label(format!("{} {}", channel.icon(), channel.name()));

                // Mute button
                let mute_text = if settings.muted { "🔇" } else { "🔊" };
                if ui.button(mute_text).clicked() {
                    settings.muted = !settings.muted;
                }

                // Solo button (only for non-master channels)
                if *channel != AudioChannel::Master {
                    let solo_color = if settings.solo {
                        egui::Color32::YELLOW
                    } else {
                        egui::Color32::GRAY
                    };
                    if ui.add(egui::Button::new("S").fill(solo_color)).clicked() {
                        settings.solo = !settings.solo;
                    }
                }

                // Volume slider
                ui.add(egui::Slider::new(&mut settings.volume, 0.0..=1.0).show_value(false));
                ui.label(format!("{:.0}%", settings.volume * 100.0));
            });
        }
    }

    ui.separator();
    ui.label("🎨 Global Effects:");

    // Reverb
    ui.checkbox(&mut manager.reverb_enabled, "Reverb");
    if manager.reverb_enabled {
        ui.horizontal(|ui| {
            ui.label("  Room Size:");
            ui.add(egui::Slider::new(&mut manager.reverb_room_size, 0.0..=1.0));
        });
        ui.horizontal(|ui| {
            ui.label("  Damping:");
            ui.add(egui::Slider::new(&mut manager.reverb_damping, 0.0..=1.0));
        });
    }

    // Low-pass filter
    ui.horizontal(|ui| {
        ui.label("Low-pass Cutoff:");
        ui.add(egui::Slider::new(&mut manager.lowpass_cutoff, 0.0..=20000.0).suffix(" Hz"));
    });

    ui.separator();

    // Current music display
    if let Some(music) = &manager.current_music {
        ui.label(format!("🎵 Now Playing: {}", music));
        if ui
            .button(if manager.music_playing {
                "⏸ Pause"
            } else {
                "▶ Resume"
            })
            .clicked()
        {
            manager.music_playing = !manager.music_playing;
        }
    } else {
        ui.label("🎵 No music playing");
    }
}

// ============================================================================
// AUDIO PLUGIN
// ============================================================================

pub struct AudioPlugin;

impl Plugin for AudioPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AudioManager>()
            .add_systems(Update, (audio_startup_system, audio_playback_system));
    }
}
