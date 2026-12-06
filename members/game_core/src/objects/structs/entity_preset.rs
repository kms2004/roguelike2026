use crate::prelude::*;

pub type EntPKey = usize;

// TODO: Inventories
#[derive(Clone, Debug, Default)]
pub struct EntityPreset {
    pub name: String,
    pub char: char,
    pub colour: ColourDouble,
    pub inv: Option<InvPKey>,
}

impl Reflection for EntityPreset {
    fn reflect() -> &'static str {
        "EntityPreset"
    }
}

impl IndexElement<EntityPreset> {
    pub fn build(&self, pos: impl Into<Vec2>, world_ref: &WorldRef) -> EntityRef {
        let pos = pos.into();
        let mut ent = Entity::default()
            .pos(pos)
            .char(self.object.char)
            .colour(self.object.colour)
            .name(self.object.name.clone())
            .into_ref();
        if let Some(invp_key) = self.object.inv
            && let Some(inv_ref) = world_ref.generate_inventory(invp_key)
        {
            ent.set_inventory(inv_ref);
        };
        ent
    }
}
