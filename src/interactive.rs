use crate::prelude::*;

mod colors;
mod extern_c;
mod game;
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
    player.borrow_mut().inventory_push(&0);
    EnvPreset::rect_room((-2, -2), (10, 5), &mut window.world_ref);
    if let Err(err) = window.world_ref.load_file("./data/base/modules.txt") {
        println!("{:?}", err)
    }
    window
        .add_entity(player)
        .expect("Failed to add player in a predefined manner");
    window.nominate_player(0);
    window.run();
}
