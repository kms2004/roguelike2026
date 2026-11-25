#![allow(dead_code)]
#![allow(linker_messages)]

mod colors;
mod game;
mod interrupt;
mod math;
mod objects;
mod player_controls;
mod prelude;
mod ui;
mod world;

use crate::prelude::*;

fn main() -> Result<(), ()> {
    let mut window = init_game()?;
    if let Some(player) = window.player_controls.get_player_mut() {
        fill_example(&mut window.world_ref, player);
    }
    window.run();
    Ok(())
}

// 24pkt za kamienie milowe
// M + L + G + X
// Milestones
// Labs 15pkt
// Game 50pkt
// X - dodatkowe
