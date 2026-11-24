use crate::prelude::*;

#[derive(Debug)]
pub struct Door {
    // desc: Option<DescRef>,
    pos: Vec2,
    is_opened: bool,
    /// first is opened, second is closed
    chars: [char; 2],
    colour: ColourDouble,
    /// doors may require a key
    /// currently not implemented
    key: Option<u8>,
}

impl std::default::Default for Door {
    fn default() -> Self {
        Self {
            pos: Vec2(0, 0),
            is_opened: false,
            chars: ['_', 'D'],
            colour: Colour::White.into(),
            key: None,
            // desc: None,
        }
    }
}

impl Door {
    pub fn new(pos: impl Into<Vec2>) -> Door {
        Door {
            pos: pos.into(),
            ..Default::default()
        }
    }
    pub fn set_chars(mut self, chars: [char; 2]) -> Self {
        self.chars = chars;
        self
    }
}

impl Visual for Door {
    fn get_pos(&self) -> Vec2 {
        self.pos
    }

    fn get_char(&self) -> char {
        if self.is_opened {
            self.chars[0]
        } else {
            self.chars[1]
        }
    }

    fn get_colour(&self) -> ColourDouble {
        self.colour
    }
}

impl Environment for Door {
    fn on_interact(
        &mut self,
        _entity: &EntityRef,
        walk_in: bool,
        _log: &mut Log,
        _world_ref: &mut WorldRef,
    ) -> bool {
        let old_state = self.is_opened;
        if walk_in {
            if !self.is_opened {
                self.is_opened = true;
            }
        } else {
            self.is_opened = !self.is_opened;
        }
        old_state
    }
}
