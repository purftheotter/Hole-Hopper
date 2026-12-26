use rapier2d::{control::KinematicCharacterController, geometry::ColliderHandle, math::{Pose, Vec2}};

use crate::components::sprite::Sprite;

#[derive(Debug, Clone, Copy)]
pub enum PlayerForm {
    Normal,
    BlackHole,
    WhiteHole,
}

#[derive(Debug, Clone, Copy)]
pub struct PlayerInput {
    pub jump: bool,
    pub lr: f32,
    pub to_normal: bool,
    pub to_blackhole: bool,
    pub to_whitehole: bool,
}

impl PlayerInput {
    pub const fn zero(&mut self) { 
        self.jump = false;
        self.lr = 0.0;
        self.to_normal = false;
        self.to_blackhole = false;
        self.to_whitehole = false;
    }

    pub fn new() -> Self {
        PlayerInput {
            jump: false,
            lr: 0.0,
            to_normal: false,
            to_blackhole: false,
            to_whitehole: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct PlayerComponent{
    pub controller: KinematicCharacterController,
    pub position: Pose,
    pub velocity: Vec2,
    pub collider_handle: ColliderHandle,
    pub grounded: bool,
    pub standing_on: Option<ColliderHandle>,
    pub form: PlayerForm,
    pub input: PlayerInput,
    pub sprite: Sprite,
}

