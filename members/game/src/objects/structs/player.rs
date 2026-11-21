use crate::{colors::Colour::Green, prelude::*};

pub fn player_struct() -> Entity {
    Entity::default()
        .name("Player")
        .char('@')
        .colour(Green.into())
        .with_inventory()
}
