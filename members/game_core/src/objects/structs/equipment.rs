use crate::prelude::*;

#[derive(Default, Debug, EqGetters)]
pub struct Equipment {
    #[eq_slot]
    head: Option<ItemStack>,
    #[eq_slot]
    torso: Option<ItemStack>,
    #[eq_slot]
    legs: Option<ItemStack>,
    #[eq_slot]
    feet: Option<ItemStack>,
    #[eq_slot]
    hands: Option<ItemStack>,
    #[eq_slot]
    tool: Option<ItemStack>,
}

impl Equipment {
    /// takes one item from given stack and tries to insert it into the equipment
    /// slot is defined by the item's category
    /// returns former item from given slot, if any
    /// lack of items (.amount==0) should be unreachable
    pub fn equip(
        &mut self,
        item_stack: &mut ItemStack,
        data_ref: GameDataRef,
    ) -> Result<Option<ItemStack>, ()> {
        let slot = match item_stack.item(&data_ref).get_category() {
            ItemCategory::Consumable(_) => return Err(()),
            ItemCategory::Equip(equip_target) => match equip_target {
                EquipTarget::Head => &mut self.head,
                EquipTarget::Torso => &mut self.torso,
                EquipTarget::Legs => &mut self.legs,
                EquipTarget::Feet => &mut self.feet,
                EquipTarget::Hands => &mut self.hands,
            },
            ItemCategory::Tool(_) => &mut self.tool,
            ItemCategory::Miscellaneous => return Err(()),
        };
        if item_stack.try_dec(1).is_err() {
            return Err(());
        };
        let old = slot.take();
        *slot = Some(ItemStack::new(item_stack.item_key(), 1));
        Ok(old)
    }
}
