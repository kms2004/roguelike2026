#![allow(unused_imports)]
use std::cell::UnsafeCell;
use std::io::Write;
use std::rc::Rc;

pub use crate::colors::*;
pub use crate::game::*;
use crate::interrupt::CommandQueue;
pub use crate::interrupt::*;
pub use crate::interrupt::*;
pub use crate::math::*;
pub use crate::objects::*;
pub use crate::player_controls::*;
pub use crate::ui::*;
pub use crate::world::*;

pub use chelper::*;

// width of the viewport
pub(crate) const WIDTH: i32 = 48;
// height of the viewport
pub(crate) const HEIGHT: i32 = 16;
// height of the log section (below viewport) log due way it's limited in
pub(crate) const LOG_HEIGHT: usize = 8;

// loading
pub(crate) const DATA_PATH: &str = "./data/base/modules.txt";
// length reserved for categories in some outputs
pub const CAT_LEN: usize = 18;

pub(crate) const HALF_CENTER: Vec2 = Vec2(WIDTH.strict_div(2), HEIGHT.strict_div(2));

pub(crate) const SLOW: bool = false;
pub(crate) const DEFAULT_FG: Colour = Colour::White;
pub(crate) const DEFAULT_BG: Colour = Colour::Black;

pub(crate) const HIGHLIGHT: Colour = Colour::Green;
pub(crate) const HIGHLIGHT_FG: ColourDouble = ColourDouble::new(HIGHLIGHT, DEFAULT_BG);
pub(crate) const HIGHLIGHT_BG: ColourDouble = ColourDouble::from_bg(HIGHLIGHT);

pub(crate) const HIGHLIGHT_ERR: Colour = Colour::Red;
pub(crate) const HIGHLIGHT_ERR_FG: ColourDouble = ColourDouble::new(HIGHLIGHT_ERR, DEFAULT_BG);
pub(crate) const HIGHLIGHT_ERR_BG: ColourDouble = ColourDouble::from_bg(HIGHLIGHT_ERR);

/// value assumed to be usually the maximum reached
/// currently inspired directly by DnD's one
pub(crate) const PROFILE_STAT_MAX: i16 = 20;

// pub(crate) const ARROW_UP: u8 = 65;
// pub(crate) const ARROW_DOWN: u8 = 66;
// pub(crate) const ARROW_LEFT: u8 = 68;
// pub(crate) const ARROW_RIGHT: u8 = 67;
pub(crate) const PAGE_UP: u8 = 53;
pub(crate) const PAGE_DOWN: u8 = 54;

// CommandQueue
pub static COMMAND_QUEUE: CommandQueue = CommandQueue::empty();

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
    print!("\x1B[?1049h");
    _ = std::io::stdout().lock().flush();

    random_init();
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
