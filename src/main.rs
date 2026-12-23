mod components;
mod entity;
mod game;
mod render_context;
mod physics_world;
mod rendering;
mod system_utils;
mod core;
mod systems;
mod assets;
use game::game::Game;
fn main() -> Result<(), String> {
    let mut game = Game::new()?;

    game.run()?;

    Ok(())
}
