// Frustum Culling System - Only render objects visible to the camera
// Similar to Unity's frustum culling / Unreal's visibility system

use bevy::prelude::*;
use bevy::render::primitives::Frustum;

/// Marker component for entities that should be frustum culled
/// Add this to any entity you want to be hidden when outside camera view
#[derive(Component, Default)]
pub struct FrustumCullable {
    /// Whether this entity is currently visible (for debugging/inspector)
    pub is_visible: bool,
    /// Custom bounding box size (if None, uses mesh AABB or default)
    pub custom_bounds: Option<Vec3>,
}

impl FrustumCullable {
    pub fn new() -> Self {
        Self {
            is_visible: true,
            custom_bounds: None,
        }
    }

    pub fn with_bounds(bounds: Vec3) -> Self {
        Self {
            is_visible: true,
            custom_bounds: Some(bounds),
        }
    }
}

/// Resource to track culling statistics
#[derive(Resource, Default)]
pub struct CullingStats {
    pub total_entities: u32,
    pub visible_entities: u32,
    pub culled_entities: u32,
    pub last_update: f64,
}

/// System that performs frustum culling on entities
/// This runs after camera updates and before rendering
pub fn frustum_culling_system(
    camera_query: Query<(&Camera, &GlobalTransform, &Frustum), With<Camera3d>>,
    mut cullable_query: Query<(
        Entity,
        &GlobalTransform,
        &mut FrustumCullable,
        &mut Visibility,
    )>,
    mut stats: ResMut<CullingStats>,
    time: Res<Time>,
) {
    // Only run if we have a 3D camera with a frustum
    let Ok((camera, camera_transform, frustum)) = camera_query.get_single() else {
        return;
    };

    // Skip if camera isn't active
    if !camera.is_active {
        return;
    }

    let mut total = 0u32;
    let mut visible = 0u32;
    let mut culled = 0u32;

    for (entity, transform, mut cullable, mut visibility) in cullable_query.iter_mut() {
        total += 1;

        // Get the entity's world position
        let entity_pos = transform.translation();

        // Determine bounding sphere radius
        // Use custom bounds or default to a reasonable size
        let radius = if let Some(bounds) = cullable.custom_bounds {
            bounds.length() * 0.5
        } else {
            // Default bounding sphere radius (adjust based on typical object sizes)
            2.0
        };

        // Simple sphere-frustum test
        let is_in_frustum = is_sphere_in_frustum(frustum, entity_pos, radius);

        // Update visibility
        if is_in_frustum {
            *visibility = Visibility::Inherited;
            cullable.is_visible = true;
            visible += 1;
        } else {
            *visibility = Visibility::Hidden;
            cullable.is_visible = false;
            culled += 1;
        }
    }

    // Update stats (throttled to avoid spam)
    if time.elapsed_seconds_f64() - stats.last_update > 0.5 {
        stats.total_entities = total;
        stats.visible_entities = visible;
        stats.culled_entities = culled;
        stats.last_update = time.elapsed_seconds_f64();
    }
}

/// Tests if a sphere is inside or intersecting the frustum
fn is_sphere_in_frustum(frustum: &Frustum, center: Vec3, radius: f32) -> bool {
    // The Frustum has 6 planes (near, far, left, right, top, bottom)
    // A sphere is outside if it's completely behind any plane
    for plane in &frustum.half_spaces {
        // Calculate signed distance from center to plane
        let distance = plane.normal_d().dot(center.extend(1.0));

        // If the sphere is completely behind this plane, it's culled
        if distance < -radius {
            return false;
        }
    }

    true
}

/// System to add FrustumCullable to vegetation entities automatically
pub fn auto_add_culling_to_vegetation(
    mut commands: Commands,
    query: Query<Entity, (With<super::terrain::Vegetation>, Without<FrustumCullable>)>,
) {
    for entity in query.iter() {
        commands.entity(entity).insert(FrustumCullable::new());
    }
}

/// System to add FrustumCullable to mesh entities without it
pub fn auto_add_culling_to_meshes(
    mut commands: Commands,
    query: Query<
        Entity,
        (
            With<Handle<Mesh>>,
            Without<FrustumCullable>,
            Without<Camera>,
        ),
    >,
) {
    for entity in query.iter() {
        commands.entity(entity).insert(FrustumCullable::new());
    }
}

/// Plugin to add frustum culling to the editor
pub struct FrustumCullingPlugin;

impl Plugin for FrustumCullingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CullingStats>().add_systems(
            Update,
            (
                auto_add_culling_to_vegetation,
                auto_add_culling_to_meshes,
                frustum_culling_system,
            )
                .chain(),
        );
    }
}
