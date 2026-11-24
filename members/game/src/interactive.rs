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
    COMMAND_QUEUE.init();
    let mut window = Window::new();
    if let Err(err) = window.world_ref.load_file(DATA_PATH) {
        println!("{:?}", err)
    }
    let mut player = player_struct().into_ref();
    fill_example(&mut window.world_ref, &mut player);
    window
        .add_entity(player)
        .expect("Failed to add player in a predefined manner");
    window.nominate_player(0);
    window.run();
}
