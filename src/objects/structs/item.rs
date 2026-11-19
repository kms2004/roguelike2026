use std::{
    cell::{Ref, RefCell},
    rc::Rc,
};

use crate::prelude::*;

#[derive(Debug, Clone)]
/// trait is utilised so each category can have seperate variables
pub struct Item {
    pub name: String,
    pub category: ItemCategory,
}

impl std::default::Default for Item {
    fn default() -> Self {
        Self {
            name: Default::default(),
            category: Default::default(),
        }
    }
}
impl Item {
    // // in-world interaction (walking into)
    // fn on_interact(&mut self, entity_ref: &EntityRef) -> ItemInteraction {
    //     self.category.on_interact(entity_ref)
    // }
    // on use in inventory
    pub fn on_use(&mut self, user_ref: &EntityRef, target_ref: Option<&EntityRef>) {
        self.category.on_use(user_ref, target_ref);
    }
    pub fn get_name(&self) -> String {
        self.name.clone()
    }
    pub fn get_category(&self) -> ItemCategory {
        self.category.clone()
    }
    pub fn set_category(&mut self, category: ItemCategory) {
        self.category = category;
    }
}

#[derive(Debug, Clone)]
/// category of item, defines behaviour and what can be done with an item;
/// Eatable decrements amount on use and affects stats;
/// All Equip share equipment specification and variables;
/// Specific "sub-category" defines slot it can be worn in;
/// Tools are equipable in tool ("hand"?) slot;
pub enum ItemCategory {
    Consumable(Vec<StatEffect>),
    Equip(EquipTarget),
    Tool,
}

#[derive(Debug, Clone)]
pub enum EquipTarget {
    Head,
    Torso,
    Legs,
    Feet,
    Hands,
}

impl ItemCategory {
    pub fn on_use(&mut self, user_ref: &EntityRef, target_ref: Option<&EntityRef>) {
        match self {
            ItemCategory::Consumable(stat_effects) => todo!(),
            ItemCategory::Equip(equip_target) => todo!(),
            ItemCategory::Tool => todo!(),
        }
    }
}

impl std::default::Default for ItemCategory {
    fn default() -> Self {
        ItemCategory::Consumable(vec![])
    }
}

impl Reflection for Item {
    fn reflect() -> &'static str {
        "Item"
    }
}

impl TryFrom<String> for ItemCategory {
    type Error = ();

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Ok(match value.as_str() {
            "consumable" => ItemCategory::Consumable(vec![]),
            "equip/head" => ItemCategory::Equip(EquipTarget::Head),
            "equip/torso" => ItemCategory::Equip(EquipTarget::Torso),
            "equip/legs" => ItemCategory::Equip(EquipTarget::Legs),
            "equip/boots" => ItemCategory::Equip(EquipTarget::Feet),
            "equip/hands" => ItemCategory::Equip(EquipTarget::Hands),
            "tool" => ItemCategory::Tool,
            _ => return Err(()),
        })
    }
}
