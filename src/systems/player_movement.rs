use rapier2d::glamx::vec2;
use rapier2d::math::*;

use crate::entity::Entity;
use crate::physics_world::collision_groups::player_groups;
use crate::physics_world::*;
use crate::components::player::*;

pub fn apply_player_inputs(
    entity: &mut Entity,
    dt: f32,
) {
    if let Some(player_component) = &mut entity.player_component{

        let air_straif_multi:f32;
        if player_component.grounded {
            air_straif_multi = 1.0;
        }else {
            air_straif_multi = 0.5;
        }

        player_component.velocity += Vec2::new(
            player_component.input.lr 
            * 100.0
            * air_straif_multi
            * dt,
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
            player_component.velocity += vec2(0.0, -500.0) * dt;
        }
    }
}

pub fn apply_player_velocity(
    entity: &mut Entity,
    physics_world: &mut PhysicsWorld,
    dt: f32,
) {
    if let Some(player_component) = &mut entity.player_component{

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
            player_component.velocity * dt,
            |_| {}
        );

        player_component.position.translation = 
            player_component.position.translation + ouput.translation;

        {
            let player_collider = physics_world.collider_set.get_mut(player_component.collider_handle).unwrap();
            player_collider.set_position(player_component.position);
        }

        player_component.grounded = ouput.grounded || ouput.is_sliding_down_slope;

        if player_component.grounded && player_component.velocity.y >= 0.0 {
            player_component.velocity.y = 0.0;
            player_component.velocity.x *= 0.90;
        }

        println!("vel: {:?}",player_component.velocity);
        println!("pos: {:?}",player_component.position.translation);
    }
}

