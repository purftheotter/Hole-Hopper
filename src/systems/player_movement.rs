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
            air_straif_multi = 0.2;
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
            player_component.velocity += vec2(0.0, -8.5);
            player_component.grounded = false;
        }
    }
}

pub fn apply_player_movement(
    entity: &mut Entity,
    physics_world: &mut PhysicsWorld,
    platform_movement: Vec2,
    dt: f32,
) {
    if let Some(player_component) = &mut entity.player_component{
        let movement = (player_component.velocity * dt) + platform_movement;

        let player_collider =
            physics_world.collider_set.get(
                player_component.hitbox_collider_handle
            ).unwrap();

        let mut hit_wall = false;

        let ouput = player_component.controller.move_shape(
            dt,
            &physics_world.broad_phase.as_query_pipeline(
                physics_world.narrow_phase.query_dispatcher(),
                &physics_world.rigid_body_set,
                &physics_world.collider_set,
                rapier2d::pipeline::QueryFilter::default()
                    .groups(player_groups())
                    .exclude_collider(player_component.hitbox_collider_handle)),
                player_collider.shape(),
            &player_component.position,
            movement,
            |c| {
                if c.hit.normal1.x.abs() > 0.9 {
                    hit_wall = true;
                }
            }
        );

        player_component.position.translation += ouput.translation;

        {
            let player_collider = physics_world.collider_set.get_mut(player_component.hitbox_collider_handle).unwrap();
            player_collider.set_position(player_component.position);
        }

        {
            let effect_sensor = physics_world.collider_set.get_mut(player_component.effector_sensor_handle).unwrap();
            effect_sensor.set_position(player_component.position);
        }

        player_component.grounded = (ouput.grounded || ouput.is_sliding_down_slope) 
            && player_component.velocity.y > 0.0;

        if !player_component.grounded {
            player_component.standing_on = None;
        }

        if player_component.grounded && player_component.velocity.y >= 0.0 {
            player_component.velocity.y = 0.0;
            player_component.velocity.x *= 0.90;

            let filter = rapier2d::pipeline::QueryFilter::default()
                .groups(player_groups())
                .exclude_collider(player_component.hitbox_collider_handle);
            let queries = physics_world.broad_phase.as_query_pipeline(
                physics_world.narrow_phase.query_dispatcher(),
                &physics_world.rigid_body_set,
                &physics_world.collider_set,
                filter
            );
            let shape =
                physics_world.collider_set[player_component.hitbox_collider_handle].shape();
            player_component.standing_on = queries
                .cast_shape(
                    &player_component.position,
                    Vec2::Y,
                    shape,
                    rapier2d::parry::query::ShapeCastOptions::with_max_time_of_impact(0.1),
                )
                .map(|(handle, _)| handle);
        }

        if movement.y < 0.0 && ouput.translation.y > movement.y + 0.001 {
            player_component.velocity.y = 0.0;
        }

        if hit_wall {
            player_component.velocity.x = 0.0;
        }

    }
}

