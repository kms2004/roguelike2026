use crate::prelude::*;

pub type EntPKey = usize;

// TODO: Inventories
#[derive(Clone, Debug, Default)]
pub struct EntityPreset {
    pub name: String,
    pub char: char,
    pub colour: ColourDouble,
}

impl Reflection for EntityPreset {
    fn reflect() -> &'static str {
        "EntityPreset"
    }
}

impl IndexElement<EntityPreset> {
    pub fn build(&self, pos: impl Into<Vec2>) -> EntityRef {
        let pos = pos.into();
        Entity::default()
            .pos(pos)
            .char(self.object.char)
            .colour(self.object.colour)
            .name(self.object.name.clone())
            .into_ref()
    }
}
