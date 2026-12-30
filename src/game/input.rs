use sdl2::EventPump;
use sdl2::event::Event;
use sdl2::keyboard::KeyboardState;
use sdl2::keyboard::Scancode;
use sdl2::keyboard::Keycode;

use crate::entity::Entity;


pub fn player_input(
    keyboard_state: &KeyboardState,
    player: &mut Entity
) {
    let player = player.player_component.as_mut().unwrap();

    player.input.zero();

    if (keyboard_state.is_scancode_pressed(Scancode::W) 
        || keyboard_state.is_scancode_pressed(Scancode::Up)) && player.grounded {
        player.input.jump = true;
    }

    if keyboard_state.is_scancode_pressed(Scancode::A) 
        || keyboard_state.is_scancode_pressed(Scancode::Left)
    {
        player.input.lr += -1.0;
    }

    if keyboard_state.is_scancode_pressed(Scancode::S) 
        || keyboard_state.is_scancode_pressed(Scancode::Down)
    {
        player.input.to_normal = true;
    }

    if keyboard_state.is_scancode_pressed(Scancode::E)
    {
        player.input.to_blackhole = true;
    }
    if keyboard_state.is_scancode_pressed(Scancode::Q)
    {
        player.input.to_whitehole = true;
    }

    if keyboard_state.is_scancode_pressed(Scancode::D)
        || keyboard_state.is_scancode_pressed(Scancode::Right)
    {
        player.input.lr += 1.0;
    }

    if keyboard_state.is_scancode_pressed(Scancode::Space) && player.grounded
    {
        player.input.jump = true;
    }
}

pub fn exiting_and_debug_input(
    event_pump: &mut EventPump,
    debug_mode: &mut bool,
    running: &mut bool
) {

    for event in event_pump.poll_iter() {
        match event {
            Event::KeyDown { scancode: Some(Scancode::F1), .. } => {
                *debug_mode = !*debug_mode;
            }

            Event::Quit { .. } => *running = false,

            Event::KeyDown {
                keycode: Some(Keycode::Escape),
                ..
            } => *running = false,

            _ => {}
        }
    }
}

