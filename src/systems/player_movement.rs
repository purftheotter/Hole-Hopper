use rapier2d::glamx::vec2;
use rapier2d::math::*;

use crate::entity::Entity;
use crate::physics_world::*;
use crate::components::player::*;

pub fn apply_player_movement(
    entity: &mut Entity,
    physics_world: &mut PhysicsWorld,
    dt: f32,
) {
    if let Some(player_component) = &mut entity.player_component {
        
        let mut des_translation = Vec2::new(player_component.input.lr, 0.0);

        if player_component.input.to_normal {
            player_component.form = PlayerForm::Normal;
        } else if player_component.input.to_blackhole {
            player_component.form = PlayerForm::BlackHole;
        } else if player_component.input.to_whitehole {
            player_component.form = PlayerForm::WhiteHole;
        }

        if player_component.input.jump && !player_component.grounded {
            des_translation += vec2(0.0, -5.0);
        }
        let ouput = player_component.controller.move_shape(
            dt,
            &physics_world.broad_phase.as_query_pipeline(
                physics_world.narrow_phase.query_dispatcher(),
                &physics_world.rigid_body_set,
                &physics_world.collider_set,
                rapier2d::pipeline::QueryFilter::default()),
            player_component.hitbox.as_ref(),
            &player_component.position,
            des_translation,
            |_| {}
        );
 
            player_component.position = player_component.position * Pose2::new(ouput.translation, 0.0);
            player_component.grounded = ouput.grounded;
   }
}

