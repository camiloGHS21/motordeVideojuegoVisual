use bevy::prelude::*;
use bevy::render::mesh::Indices;
use bevy::render::render_resource::PrimitiveTopology;
use bevy_egui::EguiContexts;

/// Resource containing all available vegetation models
#[derive(Resource, Default)]
pub struct VegetationModelRegistry {
    /// Available tree models
    pub tree_models: Vec<String>,
    /// Available bush models
    pub bush_models: Vec<String>,
    /// Available grass models
    pub grass_models: Vec<String>,
    /// Available flower models
    pub flower_models: Vec<String>,
}

impl VegetationModelRegistry {
    pub fn new() -> Self {
        Self {
            tree_models: vec![
                "vegetation/tree.3ds#Mesh".to_string(),
                "vegetation/tree2.3ds#Mesh".to_string(),
            ],
            bush_models: vec![
                "vegetation/bush.3ds#Mesh".to_string(),
                "vegetation/bush2.3ds#Mesh".to_string(),
            ],
            grass_models: vec![
                "vegetation/grass.3ds#Mesh".to_string(),
                "vegetation/grass2.3ds#Mesh".to_string(),
            ],
            flower_models: vec![
                "vegetation/flowers.3ds#Mesh".to_string(),
                "vegetation/flowers2.3ds#Mesh".to_string(),
            ],
        }
    }
}

pub struct TerrainPlugin;

impl Plugin for TerrainPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TerrainTools>()
            .insert_resource(VegetationModelRegistry::new())
            .add_systems(Update, terrain_tools_ui_system)
            .add_systems(Update, terrain_sculpt_system)
            .add_systems(Update, terrain_material_system);
    }
}

fn terrain_material_system(
    mut materials: ResMut<Assets<StandardMaterial>>,
    query: Query<(&Terrain, &Handle<StandardMaterial>), Changed<Terrain>>,
) {
    for (terrain, material_handle) in query.iter() {
        if let Some(material) = materials.get_mut(material_handle) {
            if material.base_color_texture != terrain.diffuse_texture {
                material.base_color_texture = terrain.diffuse_texture.clone();
            }
        }
    }
}

/// Component attached to terrain entities.
#[derive(Component)]
pub struct Terrain {
    /// Size of the terrain in world units (width and depth).
    pub size: f32,
    /// Number of vertices along one edge (e.g., 64 means 64x64 vertices).
    pub resolution: u32,
    /// Maximum height multiplier.
    pub height_scale: f32,
    /// Heightmap data stored as row-major [0.0, 1.0] values.
    pub heightmap: Vec<f32>,
    /// Handle to the material used by the terrain.
    pub material_handle: Handle<StandardMaterial>,
    /// Handle to the diffuse texture (optional).
    pub diffuse_texture: Option<Handle<Image>>,
    /// Density of vegetation (0.0 to 1.0).
    pub vegetation_density: f32,
    /// Whether to auto-regenerate vegetation on change.
    pub auto_regenerate_vegetation: bool,
    /// Scale for trees
    pub tree_scale: f32,
    /// Scale for bushes
    pub bush_scale: f32,
    /// Scale for grass
    pub grass_scale: f32,
    /// Scale for flowers
    pub flowers_scale: f32,
    /// Minimum spacing between vegetation
    pub vegetation_spacing: f32,
    /// Maximum vegetation entities (for performance)
    pub max_vegetation: u32,
    /// Selected tree model paths
    pub tree_models: Vec<String>,
    /// Selected bush model paths
    pub bush_models: Vec<String>,
    /// Selected grass model paths
    pub grass_models: Vec<String>,
    /// Selected flower model paths
    pub flower_models: Vec<String>,
}

impl Default for Terrain {
    fn default() -> Self {
        let resolution = 64;
        Self {
            size: 100.0,
            resolution,
            height_scale: 20.0,
            heightmap: vec![0.0; (resolution * resolution) as usize],
            material_handle: Handle::default(),
            diffuse_texture: None,
            vegetation_density: 0.05, // Lower default for performance
            auto_regenerate_vegetation: false,
            tree_scale: 3.0,         // Increased from 0.3
            bush_scale: 2.0,         // Increased from 0.2
            grass_scale: 1.0,        // Increased from 0.1
            flowers_scale: 1.5,      // Increased from 0.15
            vegetation_spacing: 5.0, // More spacing for fewer objects
            max_vegetation: 200,     // Limit for performance
            tree_models: vec!["vegetation/tree.3ds#Mesh".to_string()],
            bush_models: vec!["vegetation/bush.3ds#Mesh".to_string()],
            grass_models: vec!["vegetation/grass.3ds#Mesh".to_string()],
            flower_models: vec!["vegetation/flowers.3ds#Mesh".to_string()],
        }
    }
}

#[derive(Component)]
pub struct Vegetation;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VegetationType {
    Tree,
    Bush,
    Grass,
}

/// Resource for terrain editing tools.
#[derive(Resource)]
pub struct TerrainTools {
    /// Is the terrain editor window open?
    pub is_open: bool,
    pub inspector_tab: TerrainInspectorTab,
    pub brush_size: f32,
    pub brush_strength: f32,
    pub tool_mode: TerrainToolMode,
    /// Is terrain editing mode active?
    pub active: bool,
}

impl Default for TerrainTools {
    fn default() -> Self {
        Self {
            is_open: false,
            inspector_tab: TerrainInspectorTab::Settings,
            brush_size: 5.0,
            brush_strength: 0.1,
            tool_mode: TerrainToolMode::Raise,
            active: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TerrainInspectorTab {
    #[default]
    Settings,
    Sculpt,
    Paint,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TerrainToolMode {
    #[default]
    Raise,
    Lower,
    Flatten,
    Smooth,
}

/// Spawns a new terrain entity with a generated mesh.
pub fn spawn_terrain(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Entity {
    let mut terrain = Terrain::default();
    let mesh = generate_terrain_mesh(&terrain);
    let mesh_handle = meshes.add(mesh);
    let material_handle = materials.add(StandardMaterial {
        base_color: Color::srgb(0.3, 0.6, 0.2), // Greenish color
        perceptual_roughness: 0.9,
        cull_mode: None, // Ensure visibility from both sides
        ..default()
    });

    terrain.material_handle = material_handle.clone();

    // Spawn a directional light for visibility
    commands.spawn(DirectionalLightBundle {
        directional_light: DirectionalLight {
            shadows_enabled: true,
            illuminance: 10000.0,
            ..default()
        },
        transform: Transform::from_xyz(50.0, 50.0, 50.0).looking_at(Vec3::ZERO, Vec3::Y),
        ..default()
    });

    let terrain_entity = commands
        .spawn((
            PbrBundle {
                mesh: mesh_handle,
                material: material_handle,
                transform: Transform::from_translation(Vec3::ZERO),
                ..default()
            },
            Name::new("Terrain"),
            terrain,
            super::EditorMode3D,
        ))
        .id();

    // Spawn initial vegetation
    // spawn_vegetation(
    //     commands,
    //     meshes,
    //     materials,
    //     terrain_entity,
    //     100.0,
    //     64,
    //     &vec![0.0; 64 * 64],
    //     0.1,
    // );

    terrain_entity
}

/// Spawns vegetation on the terrain using 3DS models.
pub fn spawn_vegetation(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    asset_server: &AssetServer,
    terrain_entity: Entity,
    size: f32,
    resolution: u32,
    heightmap: &[f32],
    density: f32,
    tree_scale: f32,
    bush_scale: f32,
    grass_scale: f32,
    flowers_scale: f32,
    spacing: f32,
) {
    // Hardcoded performance limit
    let max_vegetation: u32 = 300;

    let mut rng = rand::thread_rng();
    use rand::Rng;

    // Load actual 3DS models from assets/vegetation folder
    let tree_mesh: Handle<Mesh> = asset_server.load("vegetation/tree.3ds#Mesh");
    let bush_mesh: Handle<Mesh> = asset_server.load("vegetation/bush.3ds#Mesh");
    let grass_mesh: Handle<Mesh> = asset_server.load("vegetation/grass.3ds#Mesh");
    let flowers_mesh: Handle<Mesh> = asset_server.load("vegetation/flowers.3ds#Mesh");

    // Create materials with textures
    let tree_texture: Handle<Image> = asset_server.load("vegetation/Oak_Leav.jpg");
    let tree_material = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(tree_texture),
        perceptual_roughness: 0.8,
        double_sided: true,
        cull_mode: None,
        unlit: false,
        ..default()
    });

    let bush_texture: Handle<Image> = asset_server.load("vegetation/Bush_1.jpg");
    let bush_material = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(bush_texture),
        perceptual_roughness: 0.9,
        double_sided: true,
        cull_mode: None,
        unlit: false,
        ..default()
    });

    let grass_texture: Handle<Image> = asset_server.load("vegetation/Bright_G.jpg");
    let grass_material = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(grass_texture),
        perceptual_roughness: 0.95,
        double_sided: true,
        cull_mode: None,
        unlit: false,
        ..default()
    });

    let flowers_texture: Handle<Image> = asset_server.load("vegetation/Primrose.jpg");
    let flowers_material = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(flowers_texture),
        perceptual_roughness: 0.7,
        double_sided: true,
        cull_mode: None,
        unlit: false,
        ..default()
    });

    let half_size = size / 2.0;

    // Create a parent entity for vegetation using SpatialBundle
    let vegetation_parent = commands
        .spawn((
            SpatialBundle::default(),
            Name::new("Vegetation"),
            Vegetation,
        ))
        .set_parent(terrain_entity)
        .id();

    // Track total spawned for limit
    let mut total_spawned: u32 = 0;
    let max_grass = (max_vegetation as f32 * 0.6) as u32; // 60% for grass

    // Use grid-based placement
    let grid_step = spacing.max(2.0);
    let grid_count = (size / grid_step) as i32;

    // Step 1: Spawn grass covering the terrain
    let grass_step = (spacing * 0.4).max(0.8);
    let grass_grid_count = (size / grass_step) as i32;
    let mut grass_spawned: u32 = 0;

    for gx in 0..grass_grid_count {
        if grass_spawned >= max_grass {
            break;
        }
        for gz in 0..grass_grid_count {
            if grass_spawned >= max_grass {
                break;
            }
            if rng.gen::<f32>() > density * 2.0 {
                continue;
            }

            let cell_x = (gx as f32 * grass_step) - half_size + rng.gen_range(0.0..grass_step);
            let cell_z = (gz as f32 * grass_step) - half_size + rng.gen_range(0.0..grass_step);
            if cell_x < -half_size
                || cell_x > half_size
                || cell_z < -half_size
                || cell_z > half_size
            {
                continue;
            }

            let u = (cell_x + half_size) / size;
            let v = (cell_z + half_size) / size;
            if u < 0.0 || u >= 1.0 || v < 0.0 || v >= 1.0 {
                continue;
            }

            let grid_x = (u * (resolution - 1) as f32) as usize;
            let grid_z = (v * (resolution - 1) as f32) as usize;
            let idx = grid_z * resolution as usize + grid_x;
            if idx >= heightmap.len() {
                continue;
            }

            let height = heightmap[idx] * 20.0;
            let pos = Vec3::new(cell_x, height, cell_z);
            let scale = grass_scale * rng.gen_range(0.7..1.3);
            let rotation = rng.gen_range(0.0..std::f32::consts::TAU);

            commands
                .spawn((
                    PbrBundle {
                        mesh: grass_mesh.clone(),
                        material: grass_material.clone(),
                        transform: Transform::from_translation(pos)
                            .with_scale(Vec3::splat(scale))
                            .with_rotation(Quat::from_rotation_y(rotation)),
                        ..default()
                    },
                    Name::new("Grass"),
                ))
                .set_parent(vegetation_parent);
            grass_spawned += 1;
        }
    }

    total_spawned = grass_spawned;

    // Step 2: Place trees, bushes, and flowers with limit
    let mut occupied: Vec<(f32, f32)> = Vec::new();

    for gx in 0..grid_count {
        if total_spawned >= max_vegetation {
            break;
        }
        for gz in 0..grid_count {
            if total_spawned >= max_vegetation {
                break;
            }
            if rng.gen::<f32>() > density {
                continue;
            }

            let cell_x = (gx as f32 * grid_step) - half_size + rng.gen_range(0.0..grid_step);
            let cell_z = (gz as f32 * grid_step) - half_size + rng.gen_range(0.0..grid_step);
            if cell_x < -half_size
                || cell_x > half_size
                || cell_z < -half_size
                || cell_z > half_size
            {
                continue;
            }

            // Check min distance
            let too_close = occupied.iter().any(|(ox, oz)| {
                let dx = cell_x - ox;
                let dz = cell_z - oz;
                (dx * dx + dz * dz).sqrt() < spacing * 0.8
            });
            if too_close {
                continue;
            }
            occupied.push((cell_x, cell_z));

            let u = (cell_x + half_size) / size;
            let v = (cell_z + half_size) / size;
            if u < 0.0 || u >= 1.0 || v < 0.0 || v >= 1.0 {
                continue;
            }

            let grid_x = (u * (resolution - 1) as f32) as usize;
            let grid_z = (v * (resolution - 1) as f32) as usize;
            let idx = grid_z * resolution as usize + grid_x;
            if idx >= heightmap.len() {
                continue;
            }

            let height = heightmap[idx] * 20.0;
            let pos = Vec3::new(cell_x, height, cell_z);
            let veg_type = rng.gen_range(0..3);
            let scale_factor = rng.gen_range(0.8..1.2);
            let rotation = rng.gen_range(0.0..std::f32::consts::TAU);

            let (mesh, material, name, scale) = match veg_type {
                0 => (
                    tree_mesh.clone(),
                    tree_material.clone(),
                    "Tree",
                    tree_scale * scale_factor,
                ),
                1 => (
                    bush_mesh.clone(),
                    bush_material.clone(),
                    "Bush",
                    bush_scale * scale_factor,
                ),
                _ => (
                    flowers_mesh.clone(),
                    flowers_material.clone(),
                    "Flowers",
                    flowers_scale * scale_factor,
                ),
            };

            commands
                .spawn((
                    PbrBundle {
                        mesh,
                        material,
                        transform: Transform::from_translation(pos)
                            .with_scale(Vec3::splat(scale))
                            .with_rotation(Quat::from_rotation_y(rotation)),
                        ..default()
                    },
                    Name::new(name),
                ))
                .set_parent(vegetation_parent);
            total_spawned += 1;
        }
    }
}

/// Generates a mesh from the terrain heightmap.
pub fn generate_terrain_mesh(terrain: &Terrain) -> Mesh {
    let res = terrain.resolution;
    let size = terrain.size;
    let half_size = size / 2.0;
    let step = size / (res - 1) as f32;

    let mut positions = Vec::with_capacity((res * res) as usize);
    let mut normals = Vec::with_capacity((res * res) as usize);
    let mut uvs = Vec::with_capacity((res * res) as usize);

    for z in 0..res {
        for x in 0..res {
            let idx = (z * res + x) as usize;
            let height = terrain.heightmap[idx] * terrain.height_scale;
            let px = x as f32 * step - half_size;
            let pz = z as f32 * step - half_size;
            positions.push([px, height, pz]);
            normals.push([0.0, 1.0, 0.0]); // Will recalculate later
            uvs.push([x as f32 / (res - 1) as f32, z as f32 / (res - 1) as f32]);
        }
    }

    let mut indices = Vec::with_capacity(((res - 1) * (res - 1) * 6) as usize);
    for z in 0..(res - 1) {
        for x in 0..(res - 1) {
            let top_left = z * res + x;
            let top_right = top_left + 1;
            let bottom_left = (z + 1) * res + x;
            let bottom_right = bottom_left + 1;

            // First triangle (CCW)
            indices.push(top_left);
            indices.push(top_right);
            indices.push(bottom_left);
            // Second triangle (CCW)
            indices.push(top_right);
            indices.push(bottom_right);
            indices.push(bottom_left);
        }
    }

    // Recalculate normals
    let mut normal_sums = vec![Vec3::ZERO; positions.len()];
    for tri in indices.chunks(3) {
        let i0 = tri[0] as usize;
        let i1 = tri[1] as usize;
        let i2 = tri[2] as usize;
        let v0 = Vec3::from(positions[i0]);
        let v1 = Vec3::from(positions[i1]);
        let v2 = Vec3::from(positions[i2]);
        let normal = (v1 - v0).cross(v2 - v0).normalize_or_zero();
        normal_sums[i0] += normal;
        normal_sums[i1] += normal;
        normal_sums[i2] += normal;
    }
    for (i, n) in normal_sums.into_iter().enumerate() {
        let normalized = n.normalize_or_zero();
        normals[i] = [normalized.x, normalized.y, normalized.z];
    }

    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// UI system for terrain tools.
fn terrain_tools_ui_system(
    mut contexts: EguiContexts,
    mut terrain_tools: ResMut<TerrainTools>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    terrain_query: Query<Entity, With<Terrain>>,
) {
    // Floating window removed in favor of Inspector integration.
    // Logic moved to main menu and inspector.
}

/// System to handle terrain sculpting based on mouse input.
fn terrain_sculpt_system(
    terrain_tools: Res<TerrainTools>,
    mouse_button: Res<ButtonInput<MouseButton>>,
    windows: Query<&bevy::window::Window>,
    camera_query: Query<(&Camera, &GlobalTransform), With<super::camera::EditorCamera>>,
    mut terrain_query: Query<(&mut Terrain, &Transform, &Handle<Mesh>)>,
    mut meshes: ResMut<Assets<Mesh>>,
    time: Res<Time>,
) {
    if !terrain_tools.active {
        return;
    }

    if !mouse_button.pressed(MouseButton::Left) {
        return;
    }

    let Ok(window) = windows.get_single() else {
        return;
    };
    let Some(cursor_pos) = window.cursor_position() else {
        return;
    };
    let Ok((camera, camera_transform)) = camera_query.get_single() else {
        return;
    };

    // Cast ray from camera
    let Some(ray) = camera.viewport_to_world(camera_transform, cursor_pos) else {
        return;
    };

    for (mut terrain, transform, mesh_handle) in terrain_query.iter_mut() {
        // Simple ground plane intersection (Y = 0 for simplicity, could use actual terrain height)
        let plane_origin = transform.translation;
        let plane_normal = Vec3::Y;

        let denom = plane_normal.dot(*ray.direction);
        if denom.abs() < 1e-6 {
            continue; // Ray parallel to plane
        }

        let t = (plane_origin - ray.origin).dot(plane_normal) / denom;
        if t < 0.0 {
            continue; // Behind camera
        }

        let hit_point = ray.origin + *ray.direction * t;
        let local_hit = hit_point - transform.translation;

        // Convert to heightmap coordinates
        let half_size = terrain.size / 2.0;
        let u = (local_hit.x + half_size) / terrain.size;
        let v = (local_hit.z + half_size) / terrain.size;

        if u < 0.0 || u > 1.0 || v < 0.0 || v > 1.0 {
            continue; // Outside terrain bounds
        }

        let res = terrain.resolution;
        let center_x = (u * (res - 1) as f32) as i32;
        let center_z = (v * (res - 1) as f32) as i32;

        let brush_radius = (terrain_tools.brush_size / terrain.size * (res - 1) as f32) as i32;
        let strength = terrain_tools.brush_strength * time.delta_seconds();

        // Apply brush
        for dz in -brush_radius..=brush_radius {
            for dx in -brush_radius..=brush_radius {
                let x = center_x + dx;
                let z = center_z + dz;

                if x < 0 || x >= res as i32 || z < 0 || z >= res as i32 {
                    continue;
                }

                let dist = ((dx * dx + dz * dz) as f32).sqrt();
                if dist > brush_radius as f32 {
                    continue;
                }

                let falloff = 1.0 - (dist / brush_radius as f32);
                let idx = (z as u32 * res + x as u32) as usize;

                match terrain_tools.tool_mode {
                    TerrainToolMode::Raise => {
                        terrain.heightmap[idx] =
                            (terrain.heightmap[idx] + strength * falloff).min(1.0);
                    }
                    TerrainToolMode::Lower => {
                        terrain.heightmap[idx] =
                            (terrain.heightmap[idx] - strength * falloff).max(0.0);
                    }
                    TerrainToolMode::Flatten => {
                        let target = 0.5; // Middle height
                        let current = terrain.heightmap[idx];
                        terrain.heightmap[idx] = current + (target - current) * strength * falloff;
                    }
                    TerrainToolMode::Smooth => {
                        // Average with neighbors
                        let mut sum = 0.0;
                        let mut count = 0;
                        for sz in -1..=1 {
                            for sx in -1..=1 {
                                let nx = x + sx;
                                let nz = z + sz;
                                if nx >= 0 && nx < res as i32 && nz >= 0 && nz < res as i32 {
                                    let nidx = (nz as u32 * res + nx as u32) as usize;
                                    sum += terrain.heightmap[nidx];
                                    count += 1;
                                }
                            }
                        }
                        let avg = sum / count as f32;
                        let current = terrain.heightmap[idx];
                        terrain.heightmap[idx] = current + (avg - current) * strength * falloff;
                    }
                }
            }
        }

        // Regenerate mesh
        let new_mesh = generate_terrain_mesh(&terrain);
        if let Some(mesh) = meshes.get_mut(mesh_handle) {
            *mesh = new_mesh;
        }
    }
}
