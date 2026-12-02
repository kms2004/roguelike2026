use crate::prelude::*;

mod game;
mod prelude;
mod ui;

fn main() -> Result<(), ()> {
    let mut window = init_game()?;
    if let Some(player) = window.player_controls.get_player_mut() {
        fill_example(&mut window.world_ref, player);
    }
    window.run();
    Ok(())
}
