use crate::prelude::*;

pub type EntPKey = usize;

// TODO: Inventories
#[derive(Clone, Debug, Default)]
pub struct EntityPreset {
    pub name: String,
    pub char: char,
    pub colour: ColourDouble,
    pub inv: Option<InvPKey>,
    pub race: RaceKey,
}

impl Reflection for EntityPreset {
    fn reflect() -> &'static str {
        "EntityPreset"
    }
}

impl IndexElement<EntityPreset> {
    pub fn build(&self, pos: impl Into<Vec2>, data_ref: &GameDataRef) -> EntityRef {
        let pos = pos.into();
        let mut ent = Entity::default()
            .pos(pos)
            .char(self.object.char)
            .colour(self.object.colour)
            .name(self.object.name.clone())
            .race(self.object.race)
            .into_ref();
        ent.borrow_mut().update_stats(data_ref);
        if let Some(invp_key) = self.object.inv
            && let Some(inv_ref) = data_ref.generate_inventory(invp_key)
        {
            if let Some(weapon) =
                inv_ref.borrow_mut().get_stacks_mut().iter_mut().find(|i| {
                    match i.item(&data_ref).category {
                        ItemCategory::Tool(_) => true,
                        _ => false,
                    }
                })
            {
                ent.borrow_mut()
                    .equipment
                    .equip(weapon, data_ref.clone())
                    .expect("Failed to equip first tool");
            }
            ent.set_inventory(inv_ref);
            // equip first weapon
            // TODO: EQUIP **BEST** WEAPON
        };

        ent
    }
}
