use crate::{colors::ApplyColour, prelude::*};

pub struct GameMsg {
    content: String,
    colour: ColourDouble,
}

impl std::fmt::Display for GameMsg {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.content.colour(self.colour))
    }
}
