use rapier2d::prelude::*;

use crate::components::platform::PlatformComponent;
use crate::components::player::PlayerInput;
use crate::components::sprite::Sprite;
use crate::components::*;
use crate::entity::*;
use crate::rendering::Assets;
use crate::components::player::PlayerForm;

//spawning functions here
pub fn spawn_player(
    spawn_pos:Pose2,
    rigid_body_set: &mut RigidBodySet,
    collider_set: &mut ColliderSet,
    assets: &Assets,
) -> Entity {
    let rigid_body = RigidBodyBuilder::dynamic()
        .lock_rotations()
        .pose(spawn_pos)
        .build();

    let rigid_body_handle = rigid_body_set.insert(rigid_body);

    let sprite = Sprite::new(assets, "player".to_string()).unwrap();

    let player_entity = Entity {
        position: spawn_pos,
        entity_type: EntityType::Player,
        player_component: Some(
            player::PlayerComponent { 
                form: PlayerForm::Normal,
                input: PlayerInput::new(),
                sprite,
            }
        ),
        id: EntityId::PLACEHOLDER,
        rigid_body_handle: rigid_body_handle,
        platform_component: None,
    };

    let collider = ColliderBuilder::new(SharedShape::ball(3.0));

    collider_set.insert_with_parent(collider, rigid_body_handle, rigid_body_set);

    player_entity
}

pub fn create_platform(
    shape: SharedShape,
    destroyable: bool,
    moving: bool,
    positions: Vec<Vec2>,
    cycle_length: Option<f32>,
    respawn_time: f32,
    rigid_body_set: &mut RigidBodySet,
    collider_set: &mut ColliderSet,
    assets: &Assets,
) -> Entity {
    let rigid_body = RigidBodyBuilder::fixed()
        .translation(positions[0])
        .build();

    let rigid_body_handle = rigid_body_set.insert(rigid_body);

    let platform = Entity {
        position: Pose2::new(positions[0], 0.0),
        entity_type: EntityType::Platform,
        platform_component: Some(PlatformComponent {
            shape,
            destroyable,
            moving,
            positions,
            cycle_offset: if moving { Some(0.0) } else { None },
            cycle_length,
            destroyed: false,
            respawn_time,
            cooldown_remaining: respawn_time,
        }),
        id: EntityId::PLACEHOLDER,
        rigid_body_handle: rigid_body_handle,
        player_component: None,
    };

    
    let collider = ColliderBuilder::new(SharedShape::ball(3.0));

    collider_set.insert_with_parent(collider, rigid_body_handle, rigid_body_set);

    platform
}

