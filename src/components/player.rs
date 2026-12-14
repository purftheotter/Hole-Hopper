use rapier2d::math::Vec2;

use crate::{components::sprite::Sprite, entity::Entity, physics_world::{self, PhysicsWorld}};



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
    pub form: PlayerForm,
    pub input: PlayerInput,
    pub sprite: Sprite,
}

