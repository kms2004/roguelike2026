use crate::{colors::Colour::Green, prelude::*};

pub fn player_struct() -> Entity {
    Entity::default().char('@').colour(Green.into())
}

pub fn player_process(player: &EntityRef, world: &mut World, input: u8) {
    world.move_by(
        player,
        match input {
            b'w' => Direction::North,
            b's' => Direction::South,
            b'd' => Direction::East,
            b'a' => Direction::West,
            _ => {
                // print!("{}", input);
                return;
            }
        }
        .into(),
    )
}
