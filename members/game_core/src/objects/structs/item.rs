use crate::prelude::*;

#[derive(Debug, Clone, Default)]
/// trait is utilised so each category can have seperate variables
pub struct Item {
    pub name: String,
    pub category: ItemCategory,
    pub category_name: Option<String>,
    pub tag: String,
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
    pub fn get_category_name(&self) -> String {
        match &self.category_name {
            Some(string) => string.to_owned(),
            None => self.category.to_string(),
        }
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
    Tool(WeaponStats),
    Miscellaneous,
}

impl std::fmt::Display for ItemCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(core::format_args!(
            "{}",
            match &self {
                ItemCategory::Consumable(_) => "consumable".to_string(),
                ItemCategory::Equip(equip_target) => match equip_target {
                    EquipTarget::Head => "helmet",
                    EquipTarget::Torso => "chestplate",
                    EquipTarget::Legs => "leggings",
                    EquipTarget::Feet => "boots",
                    EquipTarget::Hands => "gloves",
                }
                .to_string(),
                ItemCategory::Tool(weapon_stats) => format!("tool({})", weapon_stats),
                ItemCategory::Miscellaneous => "miscellaneous".to_string(),
            }
        ))
    }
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
            ItemCategory::Tool(weapon_stats) => todo!(),
            ItemCategory::Miscellaneous => (),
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
            "tool" => ItemCategory::Tool(WeaponStats::default()),
            "miscellaneous" | "misc" => ItemCategory::Miscellaneous,
            _ => return Err(()),
        })
    }
}
