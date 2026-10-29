#![allow(unused_imports)]
pub use crate::colors::{ApplyColour, Colour, ColourDouble};
pub use crate::extern_c::*;
pub use crate::game_dialogue::GameDialogue;
pub use crate::gameplay::*;
pub use crate::math::*;
pub use crate::objects::*;
pub use crate::ui::{Buffer, Camera, Log, Window};
pub use crate::world::*;

// width of the viewport
pub(crate) const WIDTH: i32 = 48;
// height of the viewport
pub(crate) const HEIGHT: i32 = 16;
// height of the log section (below viewport)
pub(crate) const LOG_HEIGHT: i32 = 5;
pub(crate) const SLOW: bool = false;
pub(crate) const DEFAULT_BG: Colour = Colour::Black;

pub(crate) const ARROW_UP: u8 = 65;
pub(crate) const ARROW_DOWN: u8 = 66;
pub(crate) const ARROW_LEFT: u8 = 68;
pub(crate) const ARROW_RIGHT: u8 = 67;
pub(crate) const PAGE_UP: u8 = 53;
pub(crate) const PAGE_DOWN: u8 = 54;
