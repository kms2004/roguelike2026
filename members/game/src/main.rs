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

fn main() {
    random_init();
    let mut window = Window::new();
    if let Err(err) = window.world_ref.load_file(DATA_PATH) {
        println!("{:?}", err)
    }

    let mut player = player_struct().into_ref();
    fill_example(&mut window.world_ref, &mut player);
    _ = window.add_entity(player);
    // window.world.insert_doors((-2, 2));
    window.nominate_player(0);
    window.run();
}

// 24pkt za kamienie milowe
// M + L + G + X
// Milestones
// Labs 15pkt
// Game 50pkt
// X - dodatkowe
