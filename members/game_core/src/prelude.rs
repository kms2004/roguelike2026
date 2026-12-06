pub use crate::camera::*;
pub use crate::classes::*;
pub use crate::colors::*;
pub use crate::focus_target::*;
pub use crate::interface_trait::*;
pub use crate::interrupt::*;
pub use crate::loader::*;
pub use crate::log::*;
pub use crate::math::*;
pub use crate::objects::*;
pub use crate::player_controls::*;
pub use crate::races::*;
pub use crate::scheduler::*;
pub use crate::skills::*;
pub use crate::window_trait::*;
pub use crate::world::*;

pub(crate) use chelper::*;
pub(crate) use game_stats::prelude::*;
pub(crate) use macros::*;

// length reserved for categories in some outputs
pub const CAT_LEN: usize = 18;

// CommandQueue
pub static COMMAND_QUEUE: CommandQueue = CommandQueue::empty();
pub static GAME_LOG: Log = Log::empty();

// height of the log section (below viewport) log due way it's limited in
pub(crate) const LOG_HEIGHT: usize = 8;

pub const DEFAULT_FG: Colour = Colour::White;
pub const DEFAULT_BG: Colour = Colour::Black;

pub const HIGHLIGHT: Colour = Colour::Green;
pub const HIGHLIGHT_FG: ColourDouble = ColourDouble::new(HIGHLIGHT, DEFAULT_BG);
pub const HIGHLIGHT_BG: ColourDouble = ColourDouble::from_bg(HIGHLIGHT);

pub const HIGHLIGHT_ERR: Colour = Colour::Red;
pub const HIGHLIGHT_ERR_FG: ColourDouble = ColourDouble::new(HIGHLIGHT_ERR, DEFAULT_BG);
pub const HIGHLIGHT_ERR_BG: ColourDouble = ColourDouble::from_bg(HIGHLIGHT_ERR);
