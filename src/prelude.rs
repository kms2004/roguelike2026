#![allow(unused_imports)]
pub use crate::buffer::Buffer;
pub use crate::colors::{ApplyColour, Colour, ColourDouble};
pub use crate::extern_c::*;
pub use crate::game_dialogue::GameDialogue;
pub use crate::gameplay::*;
pub use crate::objects::*;
pub use crate::window::Window;
pub use crate::world::*;

// width of the viewport
pub(crate) const WIDTH: i32 = 48;
// height of the viewport
pub(crate) const HEIGHT: i32 = 16;
pub(crate) const SLOW: bool = false;
pub(crate) const DEFAULT_BG: Colour = Colour::Black;

pub type Vec2 = (i32, i32);
