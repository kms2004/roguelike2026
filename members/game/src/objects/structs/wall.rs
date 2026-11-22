use crate::prelude::*;

#[derive(Debug)]
pub struct Wall {
    pos: Vec2,
    char: char,
    colour: ColourDouble,
}

impl Wall {
    pub fn new(pos: impl Into<Vec2>, char: char, colour: ColourDouble) -> Wall {
        Wall {
            pos: pos.into(),
            char,
            colour,
        }
    }
    pub fn is_solid(&self) -> bool {
        true
    }

    pub fn at(mut self, v: Vec2) -> Self {
        self.pos = v;
        self
    }
}
impl Environment for Wall {
    fn on_interact(&mut self, _entity: &EntityRef, _walk_in: bool, _log: &mut Log) -> bool {
        false
    }
}

impl Visual for Wall {
    fn get_pos(&self) -> Vec2 {
        self.pos
    }
    fn get_char(&self) -> char {
        self.char
    }
    fn get_colour(&self) -> ColourDouble {
        self.colour
    }
}

impl From<char> for Wall {
    fn from(value: char) -> Self {
        Wall {
            pos: Vec2(0, 0),
            char: value,
            colour: Colour::White.into(),
        }
    }
}

#[derive(Debug)]
pub struct SpriteCharacterError;

impl TryFrom<&u8> for Wall {
    type Error = SpriteCharacterError;

    fn try_from(value: &u8) -> Result<Self, Self::Error> {
        match char::from_u32(*value as u32) {
            Some(character) => Ok(character.into()),
            None => Err(SpriteCharacterError),
        }
    }
}
