use crate::{colors::Colour::Green, prelude::*};

pub fn player_struct() -> Entity {
    Entity::default().char('@').colour(Green.into())
}
