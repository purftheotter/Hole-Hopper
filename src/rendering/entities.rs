use rapier2d::math::Pose;
use sdl2::pixels::Color;
use sdl2::rect::*;

use rapier2d::geometry::{ColliderSet, TypedShape};

use crate::components::player::*;
use crate::entity::*;

use crate::render_context::RenderContext;
use crate::rendering::debug::*;

pub fn render_player(
    entity: &Entity,
    render_context: &mut RenderContext
) -> Result<(), String> {
    if let Some(player_component) = &entity.player_component {
            let entity_transform = 
        render_context.world_to_screen(player_component.position.translation);

        if let Some(texture) = render_context.assets.get_texture(&
            match player_component.form {
                PlayerForm::Normal => {"player_normal"}
                PlayerForm::BlackHole => {"player_blackhole"}
                PlayerForm::WhiteHole => {"player_whitehole"}
            }) {
            let screen_width =
                render_context.world_to_screen_scale(5.0);
            let screen_height =
                render_context.world_to_screen_scale(6.0);

            render_context.canvas.copy_ex_f(
                texture,
                Rect::new(0, 0, texture.query().width, texture.query().height),
                FRect::from_center(
                    FPoint::new(
                        entity_transform.x,
                        entity_transform.y
                    ),
                screen_width,
                screen_height),
                render_context.world_to_screen_rot(
                    player_component.position.rotation.angle()).to_degrees() as f64,
                FPoint::new(
                    screen_width / 2.0,
                    screen_height /2.0
                    ),
                false,
                false
            )?;
        }
    }

    Ok(())
}

const PLATFORM_COLOR:Color = Color::RGB(0, 255, 0);

pub fn render_platform(
    entity: &Entity,
    collider_set: &ColliderSet,
    render_context: &mut RenderContext,
) -> Result<(), String> {
    if let Some(platform_component) = &entity.platform_component {
        let pose = &Pose::new(&platform_component.position.translation + &platform_component.offset, 0.0);
        let platform_collider = 
            collider_set.get(platform_component.collider_handle).unwrap();
        match platform_collider.shape().as_typed_shape() {
            TypedShape::Triangle(triangle) => {
                render_triangle(render_context, pose, triangle, PLATFORM_COLOR)?
            }
            TypedShape::ConvexPolygon(convex_polygon) => {
                render_convex_polygon(render_context, pose, convex_polygon, PLATFORM_COLOR)?
            }
            TypedShape::Ball(ball) => {
                render_ball(render_context, pose, ball, PLATFORM_COLOR)?
            }
            TypedShape::Cuboid(cuboid) => {
                render_cuboid(render_context, pose, cuboid, PLATFORM_COLOR)?
            }
            _ => {return Result::Err("No renderer for platform shape".to_string());}
        }
    }
    Ok(())
}
