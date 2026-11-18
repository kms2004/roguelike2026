use crate::prelude::*;

pub enum EnvPreset {
    SimpleWall,
    Tree,
    Door,
    Floor,
}

impl EnvPreset {
    pub fn build(self, pos: impl Into<Vec2>) -> EnvRef {
        match self {
            EnvPreset::SimpleWall => Wall::new(pos, '#', Colour::BrightWhite.into()).into_ref(),
            EnvPreset::Tree => Wall::new(pos, '𖠰', Colour::Green.into()).into_ref(),
            EnvPreset::Door => Door::new(pos).into_ref(),
            EnvPreset::Floor => Floor::new(pos).into_ref(),
        }
    }
    /// starts with top-left corner
    /// size is the amount of chars that make given side - thus corners count each to two sides
    pub fn rect_room(
        corner: impl Into<Vec2>,
        size: impl Into<Vec2>,
        world: &mut impl WorldInterface,
    ) {
        let size = size.into();
        let corner = corner.into();
        // vec.reserve((size.sum() * 2 - 4) as usize);
        for y in 0..size.1 + 1 {
            world.env_push(EnvPreset::SimpleWall.build((corner.0, corner.1 + y)));
            world.env_push(EnvPreset::SimpleWall.build((corner.0 + size.0, corner.1 + y)));
        }
        for x in 1..size.0 {
            world.env_push(EnvPreset::SimpleWall.build((corner.0 + x, corner.1)));
            world.env_push(EnvPreset::SimpleWall.build((corner.0 + x, corner.1 + size.1)));
        }
    }
}
