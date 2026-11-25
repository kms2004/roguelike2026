use crate::prelude::*;

mod colors;
mod game;
mod interrupt;
mod math;
mod objects;
mod player_controls;
mod prelude;
mod ui;
mod world;

fn main() -> Result<(), ()> {
    let mut window = init_game()?;
    if let Some(player) = window.player_controls.get_player_mut() {
        fill_example(&mut window.world_ref, player);
    }
    window.run();
    Ok(())
}
