use rapier2d::glamx::vec2;
use rapier2d::math::*;

use crate::entity::Entity;
use crate::physics_world::collision_groups::player_groups;
use crate::physics_world::*;
use crate::components::player::*;

pub fn apply_player_movement(
    entity: &mut Entity,
    physics_world: &mut PhysicsWorld,
    dt: f32,
) {
    if let Some(player_component) = &mut entity.player_component{

        let mut des_translation = Vec2::new(
            player_component.input.lr * 15.0 * dt,
            9.81 * dt
        );

        if player_component.input.to_normal {
            player_component.form = PlayerForm::Normal;
        } else if player_component.input.to_blackhole {
            player_component.form = PlayerForm::BlackHole;
        } else if player_component.input.to_whitehole {
            player_component.form = PlayerForm::WhiteHole;
        }

        if player_component.input.jump && player_component.grounded {
            des_translation += vec2(0.0, -10.0);
        }

        let player_collider = physics_world.collider_set.get(player_component.collider_handle).unwrap();

        let ouput = player_component.controller.move_shape(
            dt,
            &physics_world.broad_phase.as_query_pipeline(
                physics_world.narrow_phase.query_dispatcher(),
                &physics_world.rigid_body_set,
                &physics_world.collider_set,
                rapier2d::pipeline::QueryFilter::default()
                    .groups(player_groups())
                    .exclude_collider(player_component.collider_handle)),
                player_collider.shape(),
            &player_component.position,
            des_translation,
            |_| {}
        );

        player_component.position.translation = 
            player_component.position.translation + ouput.translation;

        {
        let player_collider = physics_world.collider_set.get_mut(player_component.collider_handle).unwrap();
        player_collider.set_position(player_component.position);
        }

        player_component.grounded = ouput.grounded || ouput.is_sliding_down_slope;
        
    }
}

