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
    assets: &Assets,
) -> Entity {

    let controller = rapier2d::control::KinematicCharacterController {
        slide: true,
        max_slope_climb_angle: 60.0f32.to_radians(),
        ..Default::default()
    };

    let hitbox = SharedShape::cuboid(1.0, 3.0);

    let sprite = Sprite::new(assets, "player".to_string()).unwrap();

    let player_entity = Entity {
        entity_type: EntityType::Player,
        player_component: Some(
            player::PlayerComponent {
                controller,
                hitbox,
                position: spawn_pos,
                grounded: false,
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

pub fn create_platform(
    shape: SharedShape,
    destroyable: bool,
    moving: bool,
    positions: Vec<Vec2>,
    cycle_length: Option<f32>,
    respawn_time: f32,
) -> Entity {
    let controller = rapier2d::control::KinematicCharacterController {
        slide: true,
        max_slope_climb_angle: 60.0f32.to_radians(),
        ..Default::default()
    };

    let platform = Entity {
        entity_type: EntityType::Platform,
        platform_component: Some(PlatformComponent {
            controller,
            position: Pose2::new(positions[0], 0.0),
            shape: shape.clone(),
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
        player_component: None,
    };

    platform
}

