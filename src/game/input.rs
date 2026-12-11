use sdl2::EventPump;
use sdl2::event::Event;
use sdl2::keyboard::KeyboardState;
use sdl2::keyboard::Scancode;
use sdl2::keyboard::Keycode;

use crate::entity::Entity;


pub fn player_input(
    _keyboard_state: &KeyboardState,
    _player: &mut Entity
) {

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

