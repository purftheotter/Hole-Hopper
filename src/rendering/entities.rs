use sdl2::pixels::Color;
use sdl2::rect::*;

use rapier2d::geometry::TypedShape;

use crate::entity::*;

use crate::render_context::RenderContext;
use crate::rendering::debug::{render_ball, render_convex_polygon, render_triangle};

pub fn render_player(
    entity: &Entity,
    render_context: &mut RenderContext
) -> Result<(), String> {
    let entity_transform = 
        render_context.world_to_screen(entity.position.translation);
    if let Some(player_component) = &entity.player_component {
        
        if let Some(texture) = render_context.assets.get_texture(&player_component.sprite.texture_id) {
            let screen_width =
                render_context.world_to_screen_scale(6.0);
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
                    entity.position.rotation.angle()).to_degrees() as f64,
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
    render_context: &mut RenderContext,
) -> Result<(), String> {
    let pose = &entity.position;
    if let Some(platform_component) = &entity.platform_component {
        match platform_component.shape.as_typed_shape() {
            TypedShape::Triangle(triangle) => {
                render_triangle(render_context, pose, triangle, PLATFORM_COLOR)?
            }
            TypedShape::ConvexPolygon(convex_polygon) => {
                render_convex_polygon(render_context, pose, convex_polygon, PLATFORM_COLOR)?
            }
            TypedShape::Ball(ball) => {
                render_ball(render_context, pose, ball, PLATFORM_COLOR)?
            }
            _ => {return Result::Err("No renderer for platform shape".to_string());}
        }
    }
    Ok(())
}
