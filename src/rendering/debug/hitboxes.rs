use rapier2d::geometry::TypedShape;
use sdl2::pixels::Color;

use crate::render_context::RenderContext;
use crate::rendering::debug::*;

use crate::physics_world::PhysicsWorld;

const HITBOX_COLOR:Color = Color::RGB(0, 255, 0);

pub fn render_hitbox(
    physics_world:&PhysicsWorld,
    render_context: &mut RenderContext,
) ->Result<(), String> {

    for (_handle, collider) in physics_world.collider_set.iter() {
        if collider.is_sensor() {continue;}
        let shape = collider.shape();
        
        match shape.as_typed_shape() {
            TypedShape::Ball(ball) => {
                render_ball(
                    render_context,
                    collider.position(),
                    ball,
                    HITBOX_COLOR,
                )?
            }

            TypedShape::Triangle(tri) => {
                render_triangle(
                    render_context,
                    collider.position(),
                    tri,
                    HITBOX_COLOR,
                    )?
            }

            TypedShape::ConvexPolygon(polygon) => {
                render_convex_polygon(
                    render_context,
                    collider.position(),
                    polygon,
                    HITBOX_COLOR,
                )?
            }

            TypedShape::Cuboid(cuboid) => {
                render_cuboid(
                    render_context,
                    collider.position(),
                    cuboid,
                    HITBOX_COLOR
                )?
            }

            TypedShape::Compound(compound) =>{
                render_compound(
                    render_context,
                    collider.position(),
                    compound,
                    HITBOX_COLOR,
                )?
            }

            _ => { println!("No render functoin for shape")}
            
        }
    }

    Ok(())
}


