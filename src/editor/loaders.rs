use bevy::{
    asset::{io::Reader, AssetLoader, AsyncReadExt, LoadContext},
    prelude::*,
    render::{
        mesh::{Indices, PrimitiveTopology},
        render_asset::RenderAssetUsages,
    },
    utils::{BoxedFuture, HashMap},
};
use byteorder::{LittleEndian, ReadBytesExt};
use std::io::Cursor;

#[derive(Default)]
pub struct ThreeDsLoader;

impl AssetLoader for ThreeDsLoader {
    type Asset = Scene;
    type Settings = ();
    type Error = anyhow::Error;

    fn load<'a>(
        &'a self,
        reader: &'a mut Reader,
        _settings: &'a (),
        load_context: &'a mut LoadContext,
    ) -> BoxedFuture<'a, Result<Self::Asset, Self::Error>> {
        Box::pin(async move {
            let mut bytes = Vec::new();
            reader.read_to_end(&mut bytes).await?;

            let mut parser = ThreeDsParser::new(&bytes);
            let scene_data = parser.parse()?;

            let mut world = World::default();

            // Process materials
            let mut material_handles = HashMap::new();
            let asset_path = load_context.path().to_path_buf();
            let asset_dir = asset_path
                .parent()
                .unwrap_or_else(|| std::path::Path::new(""));

            for (name, mat_data) in scene_data.materials {
                let mut material = StandardMaterial {
                    base_color: mat_data.diffuse_color,
                    double_sided: true,
                    alpha_mode: AlphaMode::Opaque,
                    ..default()
                };

                if let Some(texture_filename) = mat_data.texture_map {
                    let texture_path = asset_dir.join(&texture_filename);
                    let texture_handle = load_context.load(texture_path);
                    material.base_color_texture = Some(texture_handle);
                    material.base_color = Color::WHITE;
                }

                let handle = load_context.add_labeled_asset(format!("Material_{}", name), material);
                material_handles.insert(name, handle);
            }

            // Default material
            let default_material = load_context.add_labeled_asset(
                "Material_Default".to_string(),
                StandardMaterial {
                    base_color: Color::srgb(0.8, 0.8, 0.8),
                    double_sided: true,
                    ..default()
                },
            );

            let mut first_mesh_labeled = false;
            for object in scene_data.objects {
                // Log bounds
                let mut min = Vec3::splat(f32::MAX);
                let mut max = Vec3::splat(f32::MIN);

                for sub_mesh in &object.sub_meshes {
                    if let Some(bevy::render::mesh::VertexAttributeValues::Float32x3(positions)) =
                        sub_mesh.mesh.attribute(Mesh::ATTRIBUTE_POSITION)
                    {
                        for pos in positions {
                            let v = Vec3::from(*pos);
                            min = min.min(v);
                            max = max.max(v);
                        }
                    }
                }
                info!(
                    "Loaded 3DS Object '{}': Bounds Min({},{},{}) Max({},{},{})",
                    object.name, min.x, min.y, min.z, max.x, max.y, max.z
                );

                for (i, sub_mesh) in object.sub_meshes.iter().enumerate() {
                    let mesh_handle = load_context
                        .add_labeled_asset(format!("{}_{}", object.name, i), sub_mesh.mesh.clone());

                    // HACK: Label the very first mesh as "Mesh" to allow direct access like "file.3ds#Mesh"
                    if !first_mesh_labeled {
                        info!(
                            "3DS Loader: Labeling first mesh of '{}' as 'Mesh'",
                            object.name
                        );
                        load_context.add_labeled_asset("Mesh".to_string(), sub_mesh.mesh.clone());
                        first_mesh_labeled = true;
                    }

                    let material_handle = if let Some(mat_name) = &sub_mesh.material_name {
                        material_handles
                            .get(mat_name)
                            .unwrap_or(&default_material)
                            .clone()
                    } else {
                        default_material.clone()
                    };

                    world.spawn((
                        Name::new(format!("{}_{}", object.name, i)),
                        PbrBundle {
                            mesh: mesh_handle,
                            material: material_handle,
                            transform: Transform::from_translation(object.pivot),
                            ..default()
                        },
                    ));
                }
            }

            Ok(Scene::new(world))
        })
    }

    fn extensions(&self) -> &[&str] {
        &["3ds", "3DS"]
    }
}

#[derive(Clone)]
struct MaterialData {
    diffuse_color: Color,
    texture_map: Option<String>,
}

struct SubMesh {
    mesh: Mesh,
    material_name: Option<String>,
}

/// Keyframe data for animation
#[derive(Clone, Debug)]
struct KeyframeData {
    frame: u32,
    value: Vec3,
}

/// Animation track for an object
#[derive(Clone, Debug, Default)]
struct ObjectAnimation {
    object_name: String,
    position_keys: Vec<KeyframeData>,
    rotation_keys: Vec<KeyframeData>,
    scale_keys: Vec<KeyframeData>,
}

struct ObjectData {
    name: String,
    pivot: Vec3,
    sub_meshes: Vec<SubMesh>,
}

struct SceneData {
    materials: HashMap<String, MaterialData>,
    objects: Vec<ObjectData>,
    animations: Vec<ObjectAnimation>,
}

struct ThreeDsParser<'a> {
    data: &'a [u8],
    cursor: Cursor<&'a [u8]>,
    materials: HashMap<String, MaterialData>,
    objects: Vec<ObjectData>,
    animations: Vec<ObjectAnimation>,

    // Temp state for current object
    current_object_name: String,
    current_vertices: Vec<[f32; 3]>,
    current_uvs: Vec<[f32; 2]>,
    current_faces: Vec<(u16, u16, u16)>,
    current_face_materials: HashMap<String, Vec<usize>>, // Material Name -> List of Face Indices
    current_pivot: Vec3,                                 // Pivot point for current object

    // Temp state for current material
    current_mat_name: String,
    current_mat_diffuse: Color,
    current_mat_texture: Option<String>,

    // Temp state for animation
    current_anim_object: String,
    current_anim: ObjectAnimation,
}

impl<'a> ThreeDsParser<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            cursor: Cursor::new(data),
            materials: HashMap::new(),
            objects: Vec::new(),
            animations: Vec::new(),
            current_object_name: String::new(),
            current_vertices: Vec::new(),
            current_uvs: Vec::new(),
            current_faces: Vec::new(),
            current_face_materials: HashMap::new(),
            current_pivot: Vec3::ZERO,
            current_mat_name: String::new(),
            current_mat_diffuse: Color::WHITE,
            current_mat_texture: None,
            current_anim_object: String::new(),
            current_anim: ObjectAnimation::default(),
        }
    }

    fn parse(&mut self) -> anyhow::Result<SceneData> {
        self.parse_chunk(self.data.len() as u64)?;
        Ok(SceneData {
            materials: self.materials.clone(),
            objects: self.objects.drain(..).collect(),
            animations: self.animations.drain(..).collect(),
        })
    }

    fn parse_chunk(&mut self, end: u64) -> anyhow::Result<()> {
        while self.cursor.position() < end {
            let chunk_id = self.cursor.read_u16::<LittleEndian>()?;
            let chunk_len = self.cursor.read_u32::<LittleEndian>()? as u64;
            let next_chunk_pos = self.cursor.position() - 6 + chunk_len;

            match chunk_id {
                0x4D4D => self.parse_chunk(next_chunk_pos)?, // Main Chunk
                0x3D3D => self.parse_chunk(next_chunk_pos)?, // 3D Editor Chunk

                0x0011 => {
                    // RGB Color (Byte)
                    let r = self.cursor.read_u8()? as f32 / 255.0;
                    let g = self.cursor.read_u8()? as f32 / 255.0;
                    let b = self.cursor.read_u8()? as f32 / 255.0;
                    self.current_mat_diffuse = Color::srgb(r, g, b);
                }
                0xA200 => {
                    // Texture Map 1
                    self.parse_chunk(next_chunk_pos)?;
                }
                0xA300 => {
                    // Mapping Filename
                    self.current_mat_texture = Some(self.read_string()?);
                }

                // --- Object Block ---
                0x4000 => {
                    self.current_object_name = self.read_string()?;
                    info!("3DS Parser: Found Object '{}'", self.current_object_name);
                    self.current_vertices.clear();
                    self.current_uvs.clear();
                    self.current_faces.clear();
                    self.current_face_materials.clear();
                    self.parse_chunk(next_chunk_pos)?;
                    self.flush_object();
                }
                0x4100 => self.parse_chunk(next_chunk_pos)?, // Triangular Mesh
                0x4110 => {
                    // Vertices List
                    let count = self.cursor.read_u16::<LittleEndian>()?;
                    info!(
                        "3DS Parser: Reading {} vertices for '{}'",
                        count, self.current_object_name
                    );
                    for _ in 0..count {
                        let x = self.cursor.read_f32::<LittleEndian>()?;
                        let y = self.cursor.read_f32::<LittleEndian>()?;
                        let z = self.cursor.read_f32::<LittleEndian>()?;
                        // Convert coordinate system: 3DS (X right, Y forward, Z up) -> Bevy (X right, Y up, Z back)
                        // Actually Bevy is Y up. 3DS Z is up.
                        // So 3DS(x, y, z) -> Bevy(x, z, -y) usually works for max exports
                        self.current_vertices.push([x, z, -y]);
                    }
                }
                0x4120 => {
                    // Faces Description
                    let count = self.cursor.read_u16::<LittleEndian>()?;
                    info!(
                        "3DS Parser: Reading {} faces for '{}'",
                        count, self.current_object_name
                    );
                    for _ in 0..count {
                        let a = self.cursor.read_u16::<LittleEndian>()?;
                        let b = self.cursor.read_u16::<LittleEndian>()?;
                        let c = self.cursor.read_u16::<LittleEndian>()?;
                        let _flags = self.cursor.read_u16::<LittleEndian>()?;
                        self.current_faces.push((a, b, c));
                    }
                    self.parse_chunk(next_chunk_pos)?; // Parse sub-chunks (Face Materials)
                }
                0x4130 => {
                    // Face Material
                    let mat_name = self.read_string()?;
                    let count = self.cursor.read_u16::<LittleEndian>()?;
                    let mut face_indices = Vec::new();
                    for _ in 0..count {
                        face_indices.push(self.cursor.read_u16::<LittleEndian>()? as usize);
                    }
                    self.current_face_materials.insert(mat_name, face_indices);
                }
                0x4140 => {
                    // Mapping Coordinates List
                    let count = self.cursor.read_u16::<LittleEndian>()?;
                    for _ in 0..count {
                        let u = self.cursor.read_f32::<LittleEndian>()?;
                        let v = self.cursor.read_f32::<LittleEndian>()?;
                        self.current_uvs.push([u, 1.0 - v]); // Flip V
                    }
                }

                // --- Pivot Point / Mesh Matrix ---
                0x4160 => {
                    // Local coordinate system (mesh matrix) - 12 floats (4x3 matrix)
                    // The last row (translation) is the pivot point
                    let mut matrix = [[0.0f32; 3]; 4];
                    for row in &mut matrix {
                        for col in row.iter_mut() {
                            *col = self.cursor.read_f32::<LittleEndian>()?;
                        }
                    }
                    // Extract pivot from the translation row (4th row)
                    // Convert coordinates: 3DS (x, y, z) -> Bevy (x, z, -y)
                    self.current_pivot = Vec3::new(matrix[3][0], matrix[3][2], -matrix[3][1]);
                    info!(
                        "3DS Parser: Pivot for '{}': {:?}",
                        self.current_object_name, self.current_pivot
                    );
                }

                // --- Keyframer Chunks ---
                0xB000 => {
                    // Keyframer chunk - parse sub-chunks
                    self.parse_chunk(next_chunk_pos)?;
                }
                0xB002 => {
                    // Object node tag - contains object name for animation
                    self.parse_chunk(next_chunk_pos)?;
                    // Flush current animation if we have data
                    if !self.current_anim.position_keys.is_empty()
                        || !self.current_anim.rotation_keys.is_empty()
                        || !self.current_anim.scale_keys.is_empty()
                    {
                        self.animations.push(self.current_anim.clone());
                    }
                    self.current_anim = ObjectAnimation::default();
                }
                0xB010 => {
                    // Object node: Object name (instance name)
                    let name = self.read_string()?;
                    self.current_anim.object_name = name.clone();
                    info!("3DS Parser: Animation for object '{}'", name);
                }
                0xB020 => {
                    // Position track
                    let _flags = self.cursor.read_u16::<LittleEndian>()?;
                    let _unknown = self.cursor.read_u32::<LittleEndian>()?;
                    let _unknown2 = self.cursor.read_u32::<LittleEndian>()?;
                    let num_keys = self.cursor.read_u32::<LittleEndian>()?;
                    info!("3DS Parser: Reading {} position keys", num_keys);
                    for _ in 0..num_keys {
                        let frame = self.cursor.read_u32::<LittleEndian>()?;
                        let _spline_flags = self.cursor.read_u16::<LittleEndian>()?;
                        let x = self.cursor.read_f32::<LittleEndian>()?;
                        let y = self.cursor.read_f32::<LittleEndian>()?;
                        let z = self.cursor.read_f32::<LittleEndian>()?;
                        // Convert coordinates
                        self.current_anim.position_keys.push(KeyframeData {
                            frame,
                            value: Vec3::new(x, z, -y),
                        });
                    }
                }
                0xB021 => {
                    // Rotation track
                    let _flags = self.cursor.read_u16::<LittleEndian>()?;
                    let _unknown = self.cursor.read_u32::<LittleEndian>()?;
                    let _unknown2 = self.cursor.read_u32::<LittleEndian>()?;
                    let num_keys = self.cursor.read_u32::<LittleEndian>()?;
                    info!("3DS Parser: Reading {} rotation keys", num_keys);
                    for _ in 0..num_keys {
                        let frame = self.cursor.read_u32::<LittleEndian>()?;
                        let _spline_flags = self.cursor.read_u16::<LittleEndian>()?;
                        let angle = self.cursor.read_f32::<LittleEndian>()?;
                        let ax = self.cursor.read_f32::<LittleEndian>()?;
                        let ay = self.cursor.read_f32::<LittleEndian>()?;
                        let az = self.cursor.read_f32::<LittleEndian>()?;
                        // Store axis-angle as Vec3 (angle in x, axis in yz... simplified)
                        self.current_anim.rotation_keys.push(KeyframeData {
                            frame,
                            value: Vec3::new(angle, ax, ay), // Simplified storage
                        });
                    }
                }
                0xB022 => {
                    // Scale track
                    let _flags = self.cursor.read_u16::<LittleEndian>()?;
                    let _unknown = self.cursor.read_u32::<LittleEndian>()?;
                    let _unknown2 = self.cursor.read_u32::<LittleEndian>()?;
                    let num_keys = self.cursor.read_u32::<LittleEndian>()?;
                    info!("3DS Parser: Reading {} scale keys", num_keys);
                    for _ in 0..num_keys {
                        let frame = self.cursor.read_u32::<LittleEndian>()?;
                        let _spline_flags = self.cursor.read_u16::<LittleEndian>()?;
                        let x = self.cursor.read_f32::<LittleEndian>()?;
                        let y = self.cursor.read_f32::<LittleEndian>()?;
                        let z = self.cursor.read_f32::<LittleEndian>()?;
                        self.current_anim.scale_keys.push(KeyframeData {
                            frame,
                            value: Vec3::new(x, z, y), // Y and Z swapped for Bevy
                        });
                    }
                }

                _ => {
                    self.cursor.set_position(next_chunk_pos);
                }
            }
        }
        Ok(())
    }

    fn read_string(&mut self) -> anyhow::Result<String> {
        let mut bytes = Vec::new();
        loop {
            let byte = self.cursor.read_u8()?;
            if byte == 0 {
                break;
            }
            bytes.push(byte);
        }
        Ok(String::from_utf8_lossy(&bytes).to_string())
    }

    fn flush_object(&mut self) {
        if self.current_vertices.is_empty() {
            return;
        }

        // If no face materials defined, assign all faces to "default" (None)
        if self.current_face_materials.is_empty() && !self.current_faces.is_empty() {
            self.current_face_materials
                .insert("".to_string(), (0..self.current_faces.len()).collect());
        }

        let mut sub_meshes = Vec::new();

        for (mat_name, face_indices) in &self.current_face_materials {
            let mut positions = Vec::new();
            let mut normals = Vec::new();
            let mut uvs = Vec::new();
            let mut indices = Vec::new();

            // Re-index vertices for this sub-mesh
            let mut vertex_map = HashMap::new(); // Original Index -> New Index

            for &face_idx in face_indices {
                if face_idx >= self.current_faces.len() {
                    continue;
                }
                let (ia, ib, ic) = self.current_faces[face_idx];

                let tri = [ia, ib, ic];
                let mut new_tri = [0u32; 3];

                for (i, &orig_idx) in tri.iter().enumerate() {
                    let orig_idx = orig_idx as usize;
                    if let Some(&new_idx) = vertex_map.get(&orig_idx) {
                        new_tri[i] = new_idx;
                    } else {
                        let new_idx = positions.len() as u32;
                        vertex_map.insert(orig_idx, new_idx);

                        if orig_idx < self.current_vertices.len() {
                            positions.push(self.current_vertices[orig_idx]);
                            if orig_idx < self.current_uvs.len() {
                                uvs.push(self.current_uvs[orig_idx]);
                            } else {
                                uvs.push([0.0, 0.0]);
                            }
                        } else {
                            // Should not happen if file is valid
                            positions.push([0.0, 0.0, 0.0]);
                            uvs.push([0.0, 0.0]);
                        }
                        new_tri[i] = new_idx;
                    }
                }

                indices.extend_from_slice(&new_tri);
            }

            // Compute Normals
            normals.resize(positions.len(), Vec3::ZERO);
            for tri in indices.chunks(3) {
                if tri.len() < 3 {
                    continue;
                }
                let i0 = tri[0] as usize;
                let i1 = tri[1] as usize;
                let i2 = tri[2] as usize;

                let v0 = Vec3::from(positions[i0]);
                let v1 = Vec3::from(positions[i1]);
                let v2 = Vec3::from(positions[i2]);

                let normal = (v1 - v0).cross(v2 - v0).normalize_or_zero();
                normals[i0] += normal;
                normals[i1] += normal;
                normals[i2] += normal;
            }

            let normals_arr: Vec<[f32; 3]> = normals
                .iter()
                .map(|n| n.normalize_or_zero().to_array())
                .collect();

            // Skip empty meshes
            if positions.is_empty() || indices.is_empty() {
                continue;
            }

            let mut mesh = Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
            );
            mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions.clone());
            mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals_arr);
            mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs.clone());
            mesh.insert_indices(Indices::U32(indices.clone()));

            // Log mesh stats
            bevy::log::info!(
                "3DS SubMesh '{}' for material '{}': {} vertices, {} triangles",
                self.current_object_name,
                mat_name,
                positions.len(),
                indices.len() / 3
            );
            if !uvs.is_empty() {
                info!("First 3 UVs: {:?}", &uvs[0..3.min(uvs.len())]);
            }

            sub_meshes.push(SubMesh {
                mesh,
                material_name: if mat_name.is_empty() {
                    None
                } else {
                    Some(mat_name.clone())
                },
            });
        }

        self.objects.push(ObjectData {
            name: self.current_object_name.clone(),
            pivot: self.current_pivot,
            sub_meshes,
        });
        // Reset pivot for next object
        self.current_pivot = Vec3::ZERO;
    }
}
