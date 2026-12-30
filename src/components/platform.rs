use serde::{Serialize, Deserialize};
use rapier2d::{control::KinematicCharacterController, geometry::{ActiveCollisionTypes, Collider, ColliderBuilder, ColliderHandle, ColliderSet}, math::{Pose, Pose2, Vec2}, pipeline::QueryFilter};

use crate::{components::player::PlayerForm, physics_world::PhysicsWorld};

#[derive(Debug)] #[allow(unused)]
pub struct PlatformComponent {
    pub controller: KinematicCharacterController,
    pub position: Pose,
    pub collider_handle: ColliderHandle,
    pub destroyable: bool,
    pub moving: bool,
    pub positions: Vec<Vec2>,
    pub offset: Vec2,
    pub next_pos_index: usize,
    pub cycle_length: Option<f32>,
    pub cycle_offset: Option<f32>,
    pub speed: Option<f32>,
    pub displacement: Vec2,
    pub destroyed: bool,
    pub respawn_length: f32,
    pub respawn_time_remaining: f32,
}

//offset is the offset caused by the player
//position is not the actual position of the platform it is just where it should be in the cycle
//to get the actual position you add offset and position

impl PlatformComponent {
    pub fn update(
        &mut self,
        dt: f32,
        physics_world: &mut PhysicsWorld,
        effector_handle: &ColliderHandle,
        player_form: &PlayerForm,
    ) {
        if self.destroyed {
            self.respawn_time_remaining += dt;

            if self.respawn_time_remaining >= self.respawn_length {
                self.destroyed = false;
                self.respawn_time_remaining = 0.0;
            }
        }

        let current = self.position.translation + self.offset;

        if self.moving {
            let length = self.cycle_length.unwrap();
            let count = self.positions.len();
            let mut elapsed = self.cycle_offset.unwrap() + dt;

            while elapsed >= length {
                elapsed -= length;
                self.next_pos_index = (self.next_pos_index + 1) % count;
            }
            self.cycle_offset = Some(elapsed);

            let prev_index = (self.next_pos_index + count - 1) % count;

            self.position.translation = self.positions[prev_index]
                .lerp(self.positions[self.next_pos_index], elapsed / length);
        }

        let strength = match player_form {
            PlayerForm::BlackHole => 1.0,  
            PlayerForm::WhiteHole => -1.0,
            PlayerForm::Normal => 0.0,
        };

        if self.destroyable && strength != 0.0 {
            let effector = physics_world.collider_set.get(*effector_handle).unwrap();
            let effector_position = effector.translation();

            if physics_world.narrow_phase
                .intersection_pair(*effector_handle, self.collider_handle) == Some(true)
            {
                let radius = effector.shape().as_ball().unwrap().radius;

                let platform = physics_world.collider_set.get(self.collider_handle).unwrap();
                let closest = platform
                    .shape()
                    .project_point(platform.position(), effector_position, true)
                    .point;

                let distance = closest.distance(effector_position);
                let t = (1.0 - distance / radius).clamp(0.0, 1.0);
                let amount = (t * strength * dt).min(1.0);

                self.offset = current.lerp(effector_position, amount) - self.position.translation;
            }
        }

        self.offset = self.offset.lerp(Vec2::ZERO, 0.005);
        let desired = self.position.translation + self.offset - current;

        let own_handle = self.collider_handle;
        let effector_handle = *effector_handle;
        let not_self_or_effector =
            |handle: ColliderHandle, _: &Collider| handle != own_handle && handle != effector_handle;
        let filter = QueryFilter::default()
            .exclude_sensors()
            .predicate(&not_self_or_effector);

        let movement = {
            let queries = physics_world.broad_phase.as_query_pipeline(
                physics_world.narrow_phase.query_dispatcher(),
                &physics_world.rigid_body_set,
                &physics_world.collider_set,
                filter,
            );
            let platform = physics_world.collider_set.get(own_handle).unwrap();

            self.controller.move_shape(
                dt,
                &queries,
                platform.shape(),
                platform.position(),
                desired,
                |_| {},
            )
        };

        let actual = current + movement.translation;
        self.offset = actual - self.position.translation;
        self.displacement = movement.translation;

        let mut new_pose = self.position;
        new_pose.translation = actual;

        physics_world
            .collider_set
            .get_mut(own_handle)
            .unwrap()
            .set_position(new_pose);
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
            snap_to_ground: None,
            ..Default::default()
        };

        let mut collider = self.shape.create_collider(Pose2::new( self.positions[0], 0.0));
        collider.set_active_collision_types(
                ActiveCollisionTypes::default()
            | ActiveCollisionTypes::FIXED_FIXED
            | ActiveCollisionTypes::KINEMATIC_FIXED,
        );

        let collider_handle = collider_set.insert(collider);

        let platform_component= PlatformComponent {
            controller,
            position: Pose2::new(self.positions[0], 0.0),
            collider_handle,
            destroyable: self.destroyable,
            moving: self.moving,
            positions: self.positions.clone(),
            offset: Vec2::ZERO,
            next_pos_index: 1 % self.positions.len(),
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
