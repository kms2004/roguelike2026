use std::{cell::RefCell, rc::Rc};

use crate::prelude::*;
// pub trait Entity: Visual + MutVisual + Inventory {}

pub type EntityRef = Rc<RefCell<Entity>>;

#[derive(Debug)]
pub struct Entity {
    // desc_ref: Option<DescRef>,
    name: String,
    pos: Vec2,
    char: char,
    colour: ColourDouble,
    inventory: Option<InvRef>,
    equipment: Equipment,
    statistics: GameStats,
}

impl std::default::Default for Entity {
    fn default() -> Self {
        Self {
            // desc_ref: None,
            name: String::new(),
            pos: Vec2(0, 0),
            char: 'I',
            colour: Colour::White.into(),
            inventory: None,
            equipment: Equipment::default(),
            statistics: GameStats::default(),
        }
    }
}

impl Entity {
    pub fn pos(mut self, pos: Vec2) -> Entity {
        self.pos = pos;
        self
    }
    pub fn char(mut self, char: char) -> Entity {
        self.char = char;
        self
    }
    pub fn colour(mut self, colour: ColourDouble) -> Entity {
        self.colour = colour;
        self
    }
    pub fn name(mut self, name: impl ToString) -> Entity {
        self.name = name.to_string();
        self
    }
    pub fn on_interact(
        &mut self,
        entity_ref: &EntityRef,
        _walk_in: bool,
        world_ref: &mut WorldRef,
    ) -> bool {
        let mut interactor = entity_ref.borrow_mut();
        // assume is an enemy
        let data_ref = world_ref.borrow().data.clone();
        interactor.contest(self, &data_ref);
        return false;
    }
    pub fn get_tool_stats(&self, data_ref: &GameDataRef) -> WeaponStats {
        if let Some(tool) = self.equipment.get_tool()
            && let ItemCategory::Tool(stats) = tool.item(data_ref).get_category()
        {
            stats
        } else {
            WeaponStats::calculate_fist(&self.statistics, false)
        }
    }
    /// include stat bonuses here
    pub fn contest(&mut self, other: &mut Entity, data_ref: &GameDataRef) {
        self.statistics.contest(
            &self.get_tool_stats(data_ref),
            (0, 0),
            &mut other.statistics,
        );
    }
}

impl Visual for Entity {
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

impl MutVisual for Entity {
    fn get_pos_mut(&mut self) -> &mut Vec2 {
        &mut self.pos
    }
}

impl Inventory for Entity {
    fn get_inventory(&self) -> Option<InvRef> {
        self.inventory.clone()
    }

    fn init_inventory(&mut self) -> Result<(), InventoryExistsError> {
        match self.inventory {
            Some(_) => Err(InventoryExistsError {}),
            None => {
                self.inventory = Some(InventoryStore::new().into());
                Ok(())
            }
        }
    }
}

impl Visual for EntityRef {
    fn get_pos(&self) -> Vec2 {
        self.borrow().pos
    }

    fn get_char(&self) -> char {
        self.borrow().char
    }

    fn get_colour(&self) -> ColourDouble {
        self.borrow().colour
    }
}

// impl Described for Entity {
//     fn get_desc(&self) -> Option<&str> {
//         if let Some(reference) = &self.desc_ref {
//             Some(reference.desc())
//         } else {
//             None
//         }
//     }
//     fn get_name(&self) -> Option<&str> {
//         if let Some(reference) = &self.desc_ref {
//             Some(reference.name())
//         } else {
//             None
//         }
//     }
// }
