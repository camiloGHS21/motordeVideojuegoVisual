use bevy::prelude::*;
use bevy_egui::EguiPlugin;
use bevy_mod_picking::prelude::*;

use motordeVideojuegoVisual::{editor, game, launcher, state, AppState};
use editor::EditorPlugin;
use launcher::LauncherPlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Rust Game Editor".into(),
                resolution: (1280., 720.).into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(EguiPlugin)
        .add_plugins(DefaultPickingPlugins)
        .add_plugins(bevy_obj::ObjPlugin)
        .init_state::<AppState>()
        .add_plugins(LauncherPlugin)
        .add_plugins(EditorPlugin)
        .init_resource::<editor::console::ConsoleLogs>()
        .init_resource::<editor::console::ConsoleState>()
        .add_plugins(game::GamePlugin)
        // 3D Physics
        .add_plugins(bevy_rapier3d::prelude::RapierPhysicsPlugin::<
            bevy_rapier3d::prelude::NoUserData,
        >::default())
        .add_plugins(bevy_rapier3d::prelude::RapierDebugRenderPlugin::default())
        // 2D Physics
        .add_plugins(bevy_rapier2d::prelude::RapierPhysicsPlugin::<
            bevy_rapier2d::prelude::NoUserData,
        >::pixels_per_meter(100.0))
        .add_plugins(bevy_rapier2d::prelude::RapierDebugRenderPlugin::default())
        .add_systems(Startup, setup_scene)
        .add_systems(Update, sync_physics_state)
        .run();
}

fn sync_physics_state(
    game_control: Res<editor::GameControl>,
    mut rapier_config_3d: ResMut<bevy_rapier3d::prelude::RapierConfiguration>,
    mut rapier_config_2d: ResMut<bevy_rapier2d::prelude::RapierConfiguration>,
) {
    let active = match game_control.state {
        editor::GameState::Running => true,
        _ => false,
    };
    rapier_config_3d.physics_pipeline_active = active;
    rapier_config_2d.physics_pipeline_active = active;
}

fn setup_scene(mut commands: Commands) {
    // 3D Scene Setup
    // Default objects removed as per user request
    // Main Camera
    commands.spawn((
        Camera3dBundle {
            transform: Transform::from_xyz(-2.0, 2.5, 5.0).looking_at(Vec3::ZERO, Vec3::Y),
            ..default()
        },
        editor::camera::EditorCamera::default(),
        editor::camera::CameraSettings::default(),
        Name::new("Main Camera"),
    ));
}
