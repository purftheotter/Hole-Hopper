use rapier2d::dynamics::RigidBodyHandle;
use rapier2d::math::Pose2;

use crate::components::platform::PlatformComponent;
use crate::components::player::PlayerComponent;
use crate::render_context::RenderContext;
use crate::rendering::render_player;
use crate::rendering::render_platform;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Slot {
    pub generation: u32,
    pub index: Option<usize>,
}
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct EntityId {
    pub slot: u32,
    pub generation: u32,
}

impl EntityId {
    pub const PLACEHOLDER: EntityId = EntityId {
        slot: u32::MAX,
        generation: u32::MAX
    };
}

#[derive(Debug, PartialEq, Eq)]
pub enum EntityType {
    Player,
    Platform,
}

#[derive(Debug)]
pub struct Entity {
    pub id: EntityId,

    pub rigid_body_handle: RigidBodyHandle,

    pub position: Pose2,

    pub entity_type: EntityType,

    pub player_component: Option<PlayerComponent>,

    pub platform_component: Option<PlatformComponent>,
}

impl Entity {
    pub fn render(&self, render_context: &mut RenderContext) {
        match self.entity_type {
            EntityType::Player => {
                render_player(&self, render_context);
            }
            EntityType::Platform => {
                render_platform(&self, render_context);
            }
        }
    }
}
