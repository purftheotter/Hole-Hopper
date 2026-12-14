use rapier2d::math::*;

use crate::entity::Entity;
use crate::physics_world::*;
use crate::components::player::*;

pub fn apply_player_movement(
    entity: &mut Entity,
    physics_world: &mut PhysicsWorld
) {
    if let Some(player_component) = &mut entity.player_component {

        if player_component.input.to_normal {
            player_component.form = PlayerForm::Normal;
        }else if player_component.input.to_blackhole {
            player_component.form = PlayerForm::BlackHole;
        } else if player_component.input.to_whitehole {
            player_component.form = PlayerForm::WhiteHole;
        }

        let rigid_body = physics_world.rigid_body_set
            .get_mut(entity.rigid_body_handle)
            .unwrap();

        rigid_body.reset_forces(true);

        let force = Vec2::new(player_component.input.lr, if player_component.input.jump {100.0} else {0.0});

        rigid_body.add_force(force, true);
    }
}

