use serde::{Serialize, Deserialize};

use rapier2d::{control::KinematicCharacterController, geometry::{Collider, ColliderBuilder, ColliderHandle, ColliderSet}, math::{Pose, Pose2, Vec2}};

use crate::physics_world::{PhysicsWorld, collision_groups::platform_groups};

#[derive(Debug)] #[allow(unused)]
pub struct PlatformComponent {
    pub controller: KinematicCharacterController,
    pub position: Pose,
    pub collider_handle: ColliderHandle,
    pub destroyable: bool,
    pub moving: bool,
    pub positions: Vec<Vec2>,
    pub next_pos_index: usize,
    pub cycle_length: Option<f32>,
    pub cycle_offset: Option<f32>,
    pub speed: Option<f32>,
    pub displacement: Vec2,
    pub destroyed: bool,
    pub respawn_length: f32,
    pub respawn_time_remaining: f32,
}

impl PlatformComponent {
    pub fn update(
        &mut self,
        dt: f32,
        physics_world: &mut PhysicsWorld
    ) {
        if self.destroyed {
            self.respawn_time_remaining += dt;

            if self.respawn_time_remaining >= self.respawn_length {
                self.destroyed = false;
                self.respawn_time_remaining = 0.0;
            }
        }
        self.displacement = Vec2::ZERO;
        if self.moving {
            let length = self.cycle_length.unwrap();
            let elapsed = self.cycle_offset.unwrap() + dt;
            let t = (elapsed / length).min(1.0);

            let count = self.positions.len();
            let prev_index = (self.next_pos_index + count - 1) % count;

            let destination = self.positions[prev_index]
                .lerp(self.positions[self.next_pos_index], t);
            let delta_destination = destination - self.position.translation;

            let platform_collider = 
                physics_world.collider_set.get(self.collider_handle).unwrap();
                
            let ouput = self.controller.move_shape(
                dt,
                &physics_world.broad_phase.as_query_pipeline(
                    physics_world.narrow_phase.query_dispatcher(),
                    &physics_world.rigid_body_set,
                    &physics_world.collider_set,
                    rapier2d::pipeline::QueryFilter::default()
                        .groups(platform_groups())
                        .exclude_collider(self.collider_handle)
                ),
                platform_collider.shape(),
                &self.position,
                delta_destination,
                |_| {}
            );

            let prev_pos = self.position.translation;

            self.position.translation += ouput.translation;

            self.displacement = self.position.translation - prev_pos;

            {
                let platform_collider = physics_world.collider_set.get_mut(self.collider_handle).unwrap();
                platform_collider.set_position(self.position);
            }

            if t >= 1.0 {
                self.next_pos_index = (self.next_pos_index + 1) % count;
                self.cycle_offset = Some(0.0);
            } else {
                self.cycle_offset = Some(elapsed);
            }
            
            println!("{:?} c: {:?}", self.position.translation, t);
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RawPlatformComponent{
    pub destroyable: bool,
    pub moving: bool,
    pub positions: Vec<Vec2>,
    pub cycle_length: Option<f32>,
    pub speed: Option<f32>,
    pub respawn_length: f32,
    pub shape: PlatformShape,
}

impl RawPlatformComponent {
    pub fn build(
        self,
        collider_set: &mut ColliderSet,
    ) -> PlatformComponent {
        let controller = rapier2d::control::KinematicCharacterController {
            slide: true,
            max_slope_climb_angle: 60.0f32.to_radians(),
            offset: rapier2d::control::CharacterLength::Absolute(0.01),
            ..Default::default()
        };

        let collider = self.shape.create_collider(Pose2::new( self.positions[0], 0.0));

        let collider_handle = collider_set.insert(collider);

        let platform_component= PlatformComponent {
            controller,
            position: Pose2::new(self.positions[0], 0.0),
            collider_handle,
            destroyable: self.destroyable,
            moving: self.moving,
            positions: self.positions,
            next_pos_index: 0,
            cycle_length: self.cycle_length,
            cycle_offset: if self.moving { Some(0.0) } else { None },
            speed: self.speed,
            displacement: Vec2::ZERO,
            destroyed: false,
            respawn_length: self.respawn_length,
            respawn_time_remaining: self.respawn_length,
        };

        platform_component
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Copy)]
pub enum PlatformShape {
    Cuboid {
        half_extents: Vec2,
    },
    Ball {
        radius: f32,
    },
    Capsule {
        half_height: f32,
        radius: f32,
    },
    Triangle {
        p1: Vec2,
        p2: Vec2,
        p3: Vec2,
    }
}
#[allow(unused)]
impl PlatformShape {
    pub fn cuboid(half_extents: Vec2) -> PlatformShape {
        PlatformShape::Cuboid { half_extents }
    }
    pub fn ball(radius: f32) -> PlatformShape {
        PlatformShape::Ball { radius }
    }
    pub fn capsule(half_height: f32, radius: f32) -> PlatformShape {
        PlatformShape::Capsule { half_height, radius }
    }
    pub fn triangle(p1: Vec2, p2: Vec2, p3:Vec2) -> PlatformShape {
        PlatformShape::Triangle { p1, p2, p3 }
    }
    pub fn create_collider(&self, pos: Pose2) -> Collider {
        match self {
            PlatformShape::Cuboid { half_extents } => {
                ColliderBuilder::cuboid(
                    half_extents.x,
                    half_extents.y,
                )
                    .position(pos)
                    .build()
            }

            PlatformShape::Ball { radius } => {
                ColliderBuilder::ball(*radius)
                    .position(pos)
                    .build()
            }

            PlatformShape::Capsule {
                half_height,
                radius,
            } => {
                ColliderBuilder::capsule_y(
                    *half_height,
                    *radius,
                )
                    .position(pos)
                    .build()
            }

            PlatformShape::Triangle {
                p1,
                p2, 
                p3,
            } => {
                ColliderBuilder::triangle(
                    *p1,
                    *p2,
                    *p3
                )
                    .position(pos)
                    .build()
                
            }
        }
    }
}
