use std::{
    cell::{Ref, RefCell},
    rc::Rc,
};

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
    pub equipment: Equipment,
    statistics: GameStats,
    race: RaceKey,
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
            race: 0,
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
    pub fn get_name(&self) -> &str {
        &self.name
    }
    pub fn race(mut self, race_key: RaceKey) -> Entity {
        self.race = race_key;
        self
    }
    pub fn get_race<'a>(&self, data_ref: Ref<'a, GameData>) -> Option<Race> {
        if let Some(element) = data_ref.races.get(&self.race) {
            Some(element.object.clone())
        } else {
            None
        }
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
        interactor.contest(self, &data_ref, false);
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
    /// sure strike ignores DODGE, all other aspects are unchanged
    /// healing through this contest is not possible due value constraints
    pub fn contest(
        &mut self,
        other: &mut Entity,
        data_ref: &GameDataRef,
        sure_strike: bool,
    ) -> Option<Health> {
        self.statistics.contest(
            &self.get_tool_stats(data_ref),
            (0, 0),
            &mut other.statistics,
            sure_strike,
        )
    }
    /// tries to heal the entity
    /// returns false if no healing was done
    pub fn heal(&mut self, value: Health) -> bool {
        if self.statistics.health == self.statistics.max_health {
            return false;
        } else {
            self.statistics.health =
                (self.statistics.health + value).min(self.statistics.max_health);
            true
        }
    }
    pub fn is_alive(&self) -> bool {
        self.statistics.health > Health(0)
    }
    pub fn get_stats(&self) -> &GameStats {
        &self.statistics
    }
    pub fn update_stats(&mut self, data_ref: &GameDataRef) {
        // overwrite stats with base stats of the race
        let data = data_ref.borrow();
        let race = &data
            .races
            .get(&self.race)
            .expect("Entity had an unexistant race")
            .object;
        self.statistics = race.base_stats.clone();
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

    fn set_inventory(&mut self, inv_ref: InvRef) {
        self.inventory = Some(inv_ref)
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

#[test]
pub fn test_entity_heal() -> Result<(), ()> {
    let mut entity = Entity::default();
    // init statistics with less health than max_health
    entity.statistics.health = Health(15);
    entity.statistics.max_health = Health(20);
    // heal the difference
    entity.heal(Health(5));
    // check if health was brought to the max value
    assert!(entity.statistics.health == entity.statistics.max_health);
    Ok(())
}

#[test]
pub fn test_entity_overheal_guard() -> Result<(), ()> {
    let mut entity = Entity::default();
    // init statistics with less health than max_health
    entity.statistics.health = Health(15);
    entity.statistics.max_health = Health(20);
    // heal the difference and more
    entity.heal(Health(10));
    // check if more health wasn't healed (if lower, test test_entity_heal will fail as well)
    assert!(entity.statistics.health == entity.statistics.max_health);
    Ok(())
}

#[test]
pub fn test_entity_contest_sure_strike() -> Result<(), ()> {
    let mut data_ref = GameData::default().into_ref();
    data_ref
        .borrow_mut()
        .load(
            "
            .race base/human
            name eng Human
            health 15
            str 10
            int 10
            dex 10
            con 10

            .race base/goblin
            name eng Goblin
            health 10
            mana 0
            str 8
            int 5
            dex 8
            con 6
    
            .class base/warrior
            name eng Warrior

            .inventory base/goblin
            + base/wooden_club 1
            
            .inventory base/human
            + base/iron_sword 1

            .item base/iron_sword
            name Iron Sword
            category tool Short Sword
            weapon_type simple
            dice 2+4d4

            .item base/wooden_club
            name Wooden Club
            category tool Nature's Gift
            weapon_type simple
            dice 1+4d2

            .entity base/goblin_scout
            name eng Goblin Scout
            race base/goblin
            inv base/goblin
            char G
            colour brightgreen :default

           .entity base/human_adventurer
            name eng Human Adventurer
            race base/human
            inv base/human
            char H
            colour white :default
        ",
        )
        .expect("Failed data loading, check test data or state of data loading tests");
    _ = data_ref.borrow_mut().consume();
    let goblin_base = data_ref
        .borrow()
        .entities
        .get_by_name("base/goblin_scout")
        .expect("Loaded base/goblin_scout doesn't exist")
        .clone();
    let human_base = data_ref
        .borrow()
        .entities
        .get_by_name("base/human_adventurer")
        .expect("Loaded base/human_adventurerdoesn't exist")
        .clone();
    let goblin = goblin_base.build((0, 0), &data_ref);
    let human = human_base.build((0, 0), &data_ref);
    let results: Vec<Option<Health>> = (0..10)
        .map(|_| {
            goblin
                .borrow_mut()
                .contest(&mut human.borrow_mut(), &data_ref, true)
        })
        .collect();
    println!("{:?}", results);
    Ok(())
}
