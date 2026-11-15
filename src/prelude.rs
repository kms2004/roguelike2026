#![allow(unused_imports)]
use std::rc::Rc;

pub use crate::colors::{ApplyColour, Colour, ColourDouble, MONO_TEXT};
pub use crate::extern_c::*;
pub use crate::game::*;
pub use crate::game_dialogue::GameDialogue;
pub use crate::interrupt::InterruptCommand;
pub use crate::math::*;
pub use crate::objects::*;
pub use crate::player_controls::*;
pub use crate::ui::*;
pub use crate::world::*;

// width of the viewport
pub(crate) const WIDTH: i32 = 48;
// height of the viewport
pub(crate) const HEIGHT: i32 = 16;
// height of the log section (below viewport)
pub(crate) const LOG_HEIGHT: i32 = 5;

pub(crate) const HALF_CENTER: Vec2 = Vec2(WIDTH.strict_div(2), HEIGHT.strict_div(2));

pub(crate) const SLOW: bool = false;
pub(crate) const DEFAULT_FG: Colour = Colour::White;
pub(crate) const DEFAULT_BG: Colour = Colour::Black;

pub(crate) const ARROW_UP: u8 = 65;
pub(crate) const ARROW_DOWN: u8 = 66;
pub(crate) const ARROW_LEFT: u8 = 68;
pub(crate) const ARROW_RIGHT: u8 = 67;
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
