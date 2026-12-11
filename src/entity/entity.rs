use rapier2d::dynamics::RigidBodyHandle;
use rapier2d::math::Pose2;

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
    One,
    Two,
    Three,
}

#[derive(Debug)]
pub struct Entity {
    pub id: EntityId,

    pub rigid_body_handle: RigidBodyHandle,

    pub position: Pose2,

    pub entity_type: EntityType,

}
