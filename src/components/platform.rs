use rapier2d::{control::KinematicCharacterController, geometry::{ColliderHandle, SharedShape}, math::{Pose, Vec2}};

#[derive(Debug)]
pub struct PlatformComponent {
    pub controller: KinematicCharacterController,
    pub position: Pose,
    pub collider_handle: ColliderHandle,
    pub destroyable: bool,
    pub moving: bool,
    pub positions: Vec<Vec2>,
    pub cycle_offset: Option<f32>,
    pub cycle_length: Option<f32>,
    pub destroyed: bool,
    pub respawn_time: f32,
    pub cooldown_remaining: f32,
}

impl PlatformComponent {
    pub fn update(&mut self, dt: f32) {
        if self.destroyed {
            self.cooldown_remaining += dt;

            if self.cooldown_remaining >= self.respawn_time {
                self.destroyed = false;
            }
        }
        if self.moving && self.cycle_length.is_some() {
            self.cycle_length = Some((self.cycle_length.unwrap() + dt) % self.cycle_length.unwrap());
        }
    }
}
