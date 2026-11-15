#![allow(dead_code)]
#![allow(linker_messages)]

mod colors;
mod extern_c;
mod game;
mod game_dialogue;
mod interrupt;
mod math;
mod objects;
mod player_controls;
mod prelude;
mod ui;
mod world;

use crate::prelude::*;

fn main() {
    let mut window = Window::new();
    let player = player_struct().into_ref();
    let potion = window
        .world
        .new_item(Food::single(StatEffect::Health(5)).into_ref());
    _ = window.add_entity(player);
    _ = window.add_sprite(EnvPreset::Tree.build((1, 1)));
    EnvPreset::rect_room((-2, -2), (10, 5), &mut window.world.environment);
    // window.world.insert_doors((-2, 2));
    _ = window.add_sprite(Floor::new((4, 4)).with_content(&[potion]).into_ref());
    window.nominate_player(0);
    window.run();
}

// 24pkt za kamienie milowe
// M + L + G + X
// Milestones
// Labs 15pkt
// Game 50pkt
// X - dodatkowe
