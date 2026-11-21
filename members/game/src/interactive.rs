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

fn main() {
    random_init();
    let mut window = Window::new();
    if let Err(err) = window.world_ref.load_file(DATA_PATH) {
        println!("{:?}", err)
    }
    rect_room((-2, -2), (10, 5), 0, &mut window.world_ref);
    let player = player_struct().into_ref();
    player.borrow_mut().inventory_push(&0);
    window
        .add_entity(player)
        .expect("Failed to add player in a predefined manner");
    window.nominate_player(0);
    window.run();
}
