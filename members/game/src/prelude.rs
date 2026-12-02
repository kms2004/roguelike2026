#![allow(unused_imports)]
use std::cell::UnsafeCell;
use std::io::Write;
use std::rc::Rc;

pub use game_core::prelude::*;
pub use game_stats::prelude::*;
pub use macros::*;

pub use crate::game::*;
pub use crate::ui::*;
pub use chelper::*;

// width of the viewport
pub(crate) const WIDTH: i32 = 48;
// height of the viewport
pub(crate) const HEIGHT: i32 = 16;

// loading
pub(crate) const DATA_PATH: &str = "./data/base/modules.txt";
pub(crate) const SLOW: bool = false;

// pub(crate) const ARROW_UP: u8 = 65;
// pub(crate) const ARROW_DOWN: u8 = 66;
// pub(crate) const ARROW_LEFT: u8 = 68;
// pub(crate) const ARROW_RIGHT: u8 = 67;
pub(crate) const PAGE_UP: u8 = 53;
pub(crate) const PAGE_DOWN: u8 = 54;

pub fn read_line() -> String {
    unsafe {
        enable_canonical_mode();
    };
    let mut buf = String::new();
    match std::io::stdin().read_line(&mut buf) {
        Ok(_) => (),
        Err(err) => buf = format!("error:{:?}", err),
    }
    unsafe {
        disable_canonical_mode();
    }
    buf.strip_suffix("\n")
        .expect("newline without \n...")
        .to_owned()
}

pub fn init_game() -> Result<Window, ()> {
    // #[cfg(any(target_os = "linux", target_os = "android"))]
    unsafe {
        handle_sigint();
    }
    #[cfg(feature = "alternative_screen")]
    print!("\x1B[?1049h");
    _ = std::io::stdout().lock().flush();
    // using own randomness
    DiceSet::random_init();
    COMMAND_QUEUE.init();
    let mut window = Window::new();
    if let Err(err) = window.world_ref.load_file(DATA_PATH) {
        println!("{:?}", err);
        return Err(());
    }
    let player = player_struct().into_ref();
    window
        .add_entity(player)
        .expect("Failed to add player in a predefined manner");
    window.nominate_player(0);
    Ok(window)
}
