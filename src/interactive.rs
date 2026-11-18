use crate::prelude::*;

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

fn main() {
    let mut window = Window::new();
    let player = player_struct().into_ref();
    if let Err(err) = window
        .world
        .data
        .borrow_mut()
        .load_file("./data/base/modules.txt")
    {
        println!("{:?}", err)
    }
    window
        .add_entity(player)
        .expect("Failed to add player in a predefined manner");
    window.nominate_player(0);
    EnvPreset::rect_room((-2, -2), (10, 5), &mut window.world.environment);
    window.world.env_insert(1, (-2, 2), true).expect("...");
    window.run();
}
