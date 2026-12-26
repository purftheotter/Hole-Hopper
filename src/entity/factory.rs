use rapier2d::prelude::*;

use crate::components::platform::PlatformComponent;
use crate::components::player::PlayerInput;
use crate::components::sprite::Sprite;
use crate::components::*;
use crate::entity::*;
use crate::physics_world::collision_groups::*;
use crate::rendering::Assets;
use crate::components::player::PlayerForm;

//spawning functions here
pub fn spawn_player(
    spawn_pos:Pose2,
    collider_set: &mut ColliderSet,
    assets: &Assets,
) -> Entity {
    let controller = rapier2d::control::KinematicCharacterController {
        slide: true,
        max_slope_climb_angle: 60.0f32.to_radians(),
        offset: rapier2d::control::CharacterLength::Absolute(0.01),
        up: -Vec2::NEG_Y,
        ..Default::default()
    };

    let collider = 
        ColliderBuilder::new(SharedShape::cuboid(1.0, 3.0))
        .collision_groups(player_groups())
        .build();

    let collider_handle = collider_set.insert(collider);

    let sprite = Sprite::new(assets, "player".to_string()).unwrap();

    let player_entity = Entity {
        entity_type: EntityType::Player,
        player_component: Some(
            player::PlayerComponent {
                controller,
                collider_handle,
                position: spawn_pos,
                velocity: Vec2::ZERO,
                grounded: false,
                standing_on: None,
                form: PlayerForm::Normal,
                input: PlayerInput::new(),
                sprite,
            }
        ),
        id: EntityId::PLACEHOLDER,
        platform_component: None,
    };

    player_entity
}

#[allow(unused)]
pub fn create_platform(
    shape: SharedShape,
    destroyable: bool,
    moving: bool,
    positions: Vec<Vec2>,
    cycle_length: Option<f32>,
    speed: Option<f32>,
    respawn_length: f32,
    collider_set: &mut ColliderSet,
) -> Entity {
    let controller = rapier2d::control::KinematicCharacterController {
        slide: true,
        max_slope_climb_angle: 60.0f32.to_radians(),
        offset: rapier2d::control::CharacterLength::Absolute(0.01),
        ..Default::default()
    };

    let collider = ColliderBuilder::new(shape)
        .collision_groups(platform_groups())
        .position(Pose2::new(positions[0], 0.0))
        .build();

    let collider_handle = collider_set.insert(collider);

    let platform = Entity {
        entity_type: EntityType::Platform,
        platform_component: Some(PlatformComponent {
            controller,
            position: Pose2::new(positions[0], 0.0),
            collider_handle,
            destroyable,
            moving,
            positions,
            next_pos_index: 0,
            cycle_length,
            cycle_offset: if moving { Some(0.0) } else { None },
            speed,
            displacement: Vec2::ZERO,
            destroyed: false,
            respawn_length,
            respawn_time_remaining: respawn_length,
        }),
        id: EntityId::PLACEHOLDER,
        player_component: None,
    };

    platform
}

pub fn create_platform_with_component(
    platform_component: PlatformComponent,
) -> Entity {

    let platform = Entity {
        entity_type: EntityType::Platform,
        platform_component: Some(platform_component),
        id: EntityId::PLACEHOLDER,
        player_component: None,
    };

    platform

}

