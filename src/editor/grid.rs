use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};

/// Marker for the 3D editor grid entity (on XZ plane)
#[derive(Component)]
pub struct EditorGrid3D;

/// Marker for the 2D editor grid entity (on XY plane)
#[derive(Component)]
pub struct EditorGrid2D;

/// Settings for the editor grid
#[derive(Resource)]
pub struct GridSettings {
    pub enabled: bool,
    pub spacing: f32,
    pub subdivisions: u32,
    pub color_major: Color,
    pub color_minor: Color,
    pub extent: f32,
}

impl Default for GridSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            spacing: 1.0,
            subdivisions: 10,
            color_major: Color::srgba(0.5, 0.5, 0.5, 0.5),
            color_minor: Color::srgba(0.3, 0.3, 0.3, 0.3),
            extent: 100.0,
        }
    }
}

/// Spawns both 3D and 2D grids
pub fn spawn_grid(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut materials_2d: ResMut<Assets<ColorMaterial>>,
    settings: Res<GridSettings>,
) {
    // Spawn 3D grid (on XZ plane, Y=0)
    let mesh_3d = create_grid_mesh_3d(&settings);
    commands.spawn((
        PbrBundle {
            mesh: meshes.add(mesh_3d),
            material: materials.add(StandardMaterial {
                base_color: settings.color_major,
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                double_sided: true,
                cull_mode: None,
                ..default()
            }),
            ..default()
        },
        EditorGrid3D,
        Name::new("Editor Grid 3D"),
    ));

    // Spawn 2D grid (on XY plane, Z=0)
    let mesh_2d = create_grid_mesh_2d(&settings);
    commands.spawn((
        bevy::sprite::MaterialMesh2dBundle {
            mesh: bevy::sprite::Mesh2dHandle(meshes.add(mesh_2d)),
            material: materials_2d.add(ColorMaterial::from(Color::WHITE)), // Use vertex colors from mesh
            visibility: Visibility::Hidden, // Hidden by default (3D mode is default)
            transform: Transform::from_xyz(0.0, 0.0, -100.0), // Behind sprites (z-index)
            ..default()
        },
        EditorGrid2D,
        Name::new("Editor Grid 2D"),
    ));
}

/// Creates 3D grid mesh (on XZ plane for 3D view)
fn create_grid_mesh_3d(settings: &GridSettings) -> Mesh {
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut colors: Vec<[f32; 4]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    let extent = settings.extent;
    let spacing = settings.spacing;
    let subdivisions = settings.subdivisions as i32;
    let lines = (extent / spacing) as i32;

    let major_color = [
        settings.color_major.to_srgba().red,
        settings.color_major.to_srgba().green,
        settings.color_major.to_srgba().blue,
        settings.color_major.to_srgba().alpha,
    ];
    let minor_color = [
        settings.color_minor.to_srgba().red,
        settings.color_minor.to_srgba().green,
        settings.color_minor.to_srgba().blue,
        settings.color_minor.to_srgba().alpha,
    ];

    // Generate grid lines along X axis
    for i in -lines..=lines {
        let x = i as f32 * spacing;
        let is_major = i % subdivisions == 0;
        let color = if is_major { major_color } else { minor_color };

        let idx = positions.len() as u32;
        positions.push([x, 0.0, -extent]);
        positions.push([x, 0.0, extent]);
        colors.push(color);
        colors.push(color);
        indices.push(idx);
        indices.push(idx + 1);
    }

    // Generate grid lines along Z axis
    for i in -lines..=lines {
        let z = i as f32 * spacing;
        let is_major = i % subdivisions == 0;
        let color = if is_major { major_color } else { minor_color };

        let idx = positions.len() as u32;
        positions.push([-extent, 0.0, z]);
        positions.push([extent, 0.0, z]);
        colors.push(color);
        colors.push(color);
        indices.push(idx);
        indices.push(idx + 1);
    }

    let mut mesh = Mesh::new(PrimitiveTopology::LineList, default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));

    mesh
}

/// Creates 2D grid mesh (on XY plane for 2D view)
fn create_grid_mesh_2d(settings: &GridSettings) -> Mesh {
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut colors: Vec<[f32; 4]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    let extent = settings.extent * 100.0; // Larger extent for 2D (pixel units)
    let spacing = settings.spacing * 16.0; // 16 pixel units per grid cell (standard tile size)
    let subdivisions = settings.subdivisions as i32;
    let lines = (extent / spacing) as i32;

    let major_color = [
        settings.color_major.to_srgba().red,
        settings.color_major.to_srgba().green,
        settings.color_major.to_srgba().blue,
        settings.color_major.to_srgba().alpha,
    ];
    let minor_color = [
        settings.color_minor.to_srgba().red,
        settings.color_minor.to_srgba().green,
        settings.color_minor.to_srgba().blue,
        settings.color_minor.to_srgba().alpha,
    ];

    // Generate grid lines along X axis (vertical lines)
    for i in -lines..=lines {
        let x = i as f32 * spacing;
        let is_major = i % subdivisions == 0;
        let color = if is_major { major_color } else { minor_color };

        let idx = positions.len() as u32;
        positions.push([x, -extent, 0.0]); // XY plane, Z=0
        positions.push([x, extent, 0.0]);
        colors.push(color);
        colors.push(color);
        indices.push(idx);
        indices.push(idx + 1);
    }

    // Generate grid lines along Y axis (horizontal lines)
    for i in -lines..=lines {
        let y = i as f32 * spacing;
        let is_major = i % subdivisions == 0;
        let color = if is_major { major_color } else { minor_color };

        let idx = positions.len() as u32;
        positions.push([-extent, y, 0.0]); // XY plane, Z=0
        positions.push([extent, y, 0.0]);
        colors.push(color);
        colors.push(color);
        indices.push(idx);
        indices.push(idx + 1);
    }

    let mut mesh = Mesh::new(PrimitiveTopology::LineList, default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));

    mesh
}

/// Updates the grid visibility and position based on editor mode
pub fn update_grid(
    editor_state: Res<super::EditorState>,
    camera_query: Query<&Transform, With<super::camera::EditorCamera>>,
    mut grid_3d_query: Query<
        (&mut Transform, &mut Visibility),
        (
            With<EditorGrid3D>,
            Without<super::camera::EditorCamera>,
            Without<EditorGrid2D>,
        ),
    >,
    mut grid_2d_query: Query<
        (&mut Transform, &mut Visibility),
        (
            With<EditorGrid2D>,
            Without<super::camera::EditorCamera>,
            Without<EditorGrid3D>,
        ),
    >,
    settings: Res<GridSettings>,
) {
    if !settings.enabled {
        return;
    }

    let camera_pos = camera_query
        .iter()
        .next()
        .map(|t| t.translation)
        .unwrap_or(Vec3::ZERO);

    let is_2d_mode = editor_state.active_view == super::EditorView::View2D;

    // Update 3D grid
    for (mut transform, mut visibility) in grid_3d_query.iter_mut() {
        *visibility = if is_2d_mode || !editor_state.show_grid {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };

        if !is_2d_mode {
            // Calculate scale based on camera height
            let camera_height = camera_pos.y.abs().max(1.0);
            let scale_factor = (camera_height / 10.0).max(1.0);

            // Snap grid to camera position
            let spacing = settings.spacing * settings.subdivisions as f32 * scale_factor;
            let snapped_x = (camera_pos.x / spacing).floor() * spacing;
            let snapped_z = (camera_pos.z / spacing).floor() * spacing;

            transform.translation.x = snapped_x;
            transform.translation.z = snapped_z;
            transform.scale = Vec3::splat(scale_factor);
        }
    }

    // Update 2D grid
    for (mut transform, mut visibility) in grid_2d_query.iter_mut() {
        *visibility = if is_2d_mode && editor_state.show_grid {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };

        if is_2d_mode {
            // Keep the 2D grid at origin, no dynamic scaling needed
            transform.translation.x = 0.0;
            transform.translation.y = 0.0;
            transform.translation.z = -1.0; // Behind sprites
            transform.scale = Vec3::ONE;
        }
    }
}
