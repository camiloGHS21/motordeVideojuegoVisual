use bevy::prelude::*;
use bevy_egui::egui;
use bevy_rapier2d::prelude::*;

pub struct Physics2DPlugin;

impl Plugin for Physics2DPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, sync_physics_2d_components);
    }
}

/// Wrapper for Rapier2D RigidBody
#[derive(Component, Clone, Debug, PartialEq)]
pub struct RigidBody2D {
    pub body_type: RigidBody2DType,
    pub mass: f32,
    pub gravity_scale: f32,
    pub lock_rotation: bool,
    pub linear_damping: f32,
    pub angular_damping: f32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RigidBody2DType {
    Dynamic,
    Fixed,
    KinematicPositionBased,
    KinematicVelocityBased,
}

impl Default for RigidBody2D {
    fn default() -> Self {
        Self {
            body_type: RigidBody2DType::Dynamic,
            mass: 1.0,
            gravity_scale: 1.0,
            lock_rotation: false,
            linear_damping: 0.0,
            angular_damping: 0.0,
        }
    }
}

/// Wrapper for Rapier2D Collider
#[derive(Component, Clone, Debug)]
pub struct Collider2D {
    pub shape: Collider2DShape,
    pub friction: f32,
    pub restitution: f32, // Bounciness
    pub density: f32,
    pub is_sensor: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Collider2DShape {
    Cuboid { half_extents: Vec2 },
    Ball { radius: f32 },
    Capsule { half_height: f32, radius: f32 },
}

impl Default for Collider2D {
    fn default() -> Self {
        Self {
            shape: Collider2DShape::Cuboid {
                half_extents: Vec2::new(0.5, 0.5),
            },
            friction: 0.5,
            restitution: 0.0,
            density: 1.0,
            is_sensor: false,
        }
    }
}

/// System to sync our Editor components with actual Rapier components
fn sync_physics_2d_components(
    mut commands: Commands,
    query: Query<(Entity, &RigidBody2D, Option<&RigidBody>), Changed<RigidBody2D>>,
    collider_query: Query<(Entity, &Collider2D, Option<&Collider>), Changed<Collider2D>>,
) {
    // Sync RigidBody
    for (entity, rb_data, existing_rb) in query.iter() {
        let rapier_type = match rb_data.body_type {
            RigidBody2DType::Dynamic => RigidBody::Dynamic,
            RigidBody2DType::Fixed => RigidBody::Fixed,
            RigidBody2DType::KinematicPositionBased => RigidBody::KinematicPositionBased,
            RigidBody2DType::KinematicVelocityBased => RigidBody::KinematicVelocityBased,
        };

        let mut entity_cmds = commands.entity(entity);
        entity_cmds
            .insert(rapier_type)
            .insert(AdditionalMassProperties::Mass(rb_data.mass))
            .insert(GravityScale(rb_data.gravity_scale))
            .insert(Damping {
                linear_damping: rb_data.linear_damping,
                angular_damping: rb_data.angular_damping,
            });

        if rb_data.lock_rotation {
            entity_cmds.insert(LockedAxes::ROTATION_LOCKED);
        } else {
            entity_cmds.insert(LockedAxes::empty());
        }
    }

    // Sync Collider
    for (entity, col_data, existing_col) in collider_query.iter() {
        let collider = match col_data.shape {
            Collider2DShape::Cuboid { half_extents } => {
                Collider::cuboid(half_extents.x, half_extents.y)
            }
            Collider2DShape::Ball { radius } => Collider::ball(radius),
            Collider2DShape::Capsule {
                half_height,
                radius,
            } => Collider::capsule_y(half_height, radius),
        };

        commands
            .entity(entity)
            .insert(collider)
            .insert(Friction::coefficient(col_data.friction))
            .insert(Restitution::coefficient(col_data.restitution))
            .insert(ColliderMassProperties::Density(col_data.density));

        if col_data.is_sensor {
            commands.entity(entity).insert(Sensor);
        } else {
            commands.entity(entity).remove::<Sensor>();
        }
    }
}

/// Inspector UI for RigidBody2D
pub fn rigidbody2d_inspector(ui: &mut egui::Ui, rb: &mut RigidBody2D) {
    ui.collapsing("⚛️ RigidBody 2D", |ui| {
        ui.horizontal(|ui| {
            ui.label("Type:");
            egui::ComboBox::from_id_source("rb2d_type")
                .selected_text(format!("{:?}", rb.body_type))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut rb.body_type, RigidBody2DType::Dynamic, "Dynamic");
                    ui.selectable_value(&mut rb.body_type, RigidBody2DType::Fixed, "Fixed");
                    ui.selectable_value(
                        &mut rb.body_type,
                        RigidBody2DType::KinematicPositionBased,
                        "Kinematic (Pos)",
                    );
                    ui.selectable_value(
                        &mut rb.body_type,
                        RigidBody2DType::KinematicVelocityBased,
                        "Kinematic (Vel)",
                    );
                });
        });

        ui.horizontal(|ui| {
            ui.label("Mass:");
            ui.add(
                egui::DragValue::new(&mut rb.mass)
                    .speed(0.1)
                    .range(0.001..=1000.0),
            );
        });

        ui.horizontal(|ui| {
            ui.label("Gravity Scale:");
            ui.add(egui::DragValue::new(&mut rb.gravity_scale).speed(0.1));
        });

        ui.checkbox(&mut rb.lock_rotation, "Lock Rotation");

        ui.collapsing("Damping", |ui| {
            ui.horizontal(|ui| {
                ui.label("Linear:");
                ui.add(
                    egui::DragValue::new(&mut rb.linear_damping)
                        .speed(0.1)
                        .range(0.0..=100.0),
                );
            });
            ui.horizontal(|ui| {
                ui.label("Angular:");
                ui.add(
                    egui::DragValue::new(&mut rb.angular_damping)
                        .speed(0.1)
                        .range(0.0..=100.0),
                );
            });
        });
    });
}

/// Inspector UI for Collider2D
pub fn collider2d_inspector(ui: &mut egui::Ui, col: &mut Collider2D) {
    ui.collapsing("📦 Collider 2D", |ui| {
        ui.horizontal(|ui| {
            ui.label("Shape:");
            let current_shape = match col.shape {
                Collider2DShape::Cuboid { .. } => "Box",
                Collider2DShape::Ball { .. } => "Circle",
                Collider2DShape::Capsule { .. } => "Capsule",
            };

            egui::ComboBox::from_id_source("col2d_shape")
                .selected_text(current_shape)
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_label(
                            matches!(col.shape, Collider2DShape::Cuboid { .. }),
                            "Box",
                        )
                        .clicked()
                    {
                        col.shape = Collider2DShape::Cuboid {
                            half_extents: Vec2::new(0.5, 0.5),
                        };
                    }
                    if ui
                        .selectable_label(
                            matches!(col.shape, Collider2DShape::Ball { .. }),
                            "Circle",
                        )
                        .clicked()
                    {
                        col.shape = Collider2DShape::Ball { radius: 0.5 };
                    }
                    if ui
                        .selectable_label(
                            matches!(col.shape, Collider2DShape::Capsule { .. }),
                            "Capsule",
                        )
                        .clicked()
                    {
                        col.shape = Collider2DShape::Capsule {
                            half_height: 0.5,
                            radius: 0.25,
                        };
                    }
                });
        });

        match &mut col.shape {
            Collider2DShape::Cuboid { half_extents } => {
                ui.horizontal(|ui| {
                    ui.label("Half Extents:");
                    ui.add(egui::DragValue::new(&mut half_extents.x).speed(0.1));
                    ui.add(egui::DragValue::new(&mut half_extents.y).speed(0.1));
                });
            }
            Collider2DShape::Ball { radius } => {
                ui.horizontal(|ui| {
                    ui.label("Radius:");
                    ui.add(egui::DragValue::new(radius).speed(0.1));
                });
            }
            Collider2DShape::Capsule {
                half_height,
                radius,
            } => {
                ui.horizontal(|ui| {
                    ui.label("Half Height:");
                    ui.add(egui::DragValue::new(half_height).speed(0.1));
                });
                ui.horizontal(|ui| {
                    ui.label("Radius:");
                    ui.add(egui::DragValue::new(radius).speed(0.1));
                });
            }
        }

        ui.horizontal(|ui| {
            ui.label("Friction:");
            ui.add(
                egui::DragValue::new(&mut col.friction)
                    .speed(0.01)
                    .range(0.0..=1.0),
            );
        });

        ui.horizontal(|ui| {
            ui.label("Bounciness:");
            ui.add(
                egui::DragValue::new(&mut col.restitution)
                    .speed(0.01)
                    .range(0.0..=1.0),
            );
        });

        ui.horizontal(|ui| {
            ui.label("Density:");
            ui.add(
                egui::DragValue::new(&mut col.density)
                    .speed(0.1)
                    .range(0.001..=1000.0),
            );
        });

        ui.checkbox(&mut col.is_sensor, "Is Trigger (Sensor)");
    });
}
