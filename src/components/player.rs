use crate::components::sprite::Sprite;



#[derive(Debug, Clone, Copy)]
pub enum PlayerForm {
    Normal,
    BlackHole,
    WhiteHole,
}

#[derive(Debug, Clone, Copy)]
pub struct PlayerInput {
    jump: bool,
    lr: f32,
    to_normal: bool,
    to_blackhole: bool,
    to_whitehole: bool,
}

impl PlayerInput {
    const fn zero(&mut self) { 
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


