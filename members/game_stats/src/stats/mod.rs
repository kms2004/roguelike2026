/*
    Operations on game stats might become confusing with i8 everywhere
    Since Rust type aliasing is... well aliasing - I will use structs.
    I would love to hear of a way to make a strict type alias that only fits other values of the same alias
    I might also fit some methods onto these structs
*/

use macros::*;

mod combat;
mod health;
mod mana;

use crate::prelude::*;
use combat::*;
use health::*;
use mana::*;

#[derive(Debug, Clone, Copy, Default)]
pub struct Level(pub i16);

#[derive(Clone, Debug, Default)]
pub struct GameStats {
    pub level: Level,
    pub health: Health,
    pub max_health: Health,
    pub mana: Mana,
    pub max_mana: Mana,
    pub strength: Strength,
    pub inteligence: Inteligence,
    pub dexterity: Dexterity,
    pub constitution: Constitution,
}

impl GameStats {
    /// inventory_bonuses = (attacker,defender)
    /// weapon requires it's dice and type to process dmg properly
    /// inventory_bonuses refer to special bonuses from worn items, not base weapon effectiveness
    /// weapon special effects should be counted into inventory_bonuses
    pub fn contest(
        &mut self,
        weapon: &WeaponStats,
        inventory_bonuses: (StatValue, StatValue),
        other: &mut GameStats,
    ) -> Option<Health> {
        if !self
            .dexterity
            .contest(inventory_bonuses.0, &other.dexterity, inventory_bonuses.1)
        {
            // attacker failed the dexterity check
            return None;
        }
        // roll dmg
        let dmg = Health(
            weapon.dice.roll() + weapon.get_stat_bonus(self) + inventory_bonuses.0
                - inventory_bonuses.1,
        );
        other.health -= dmg;
        Some(dmg)
    }
}

#[derive(Debug, Clone)]
pub enum StatEffect {
    /// representation of current physical state
    Health(Health),
    /// pool of energy for arcane actions
    Mana(Mana),
    /// physical damage modifier + armour weight limitations
    Strength(Strength),
    /// magical damage modifier + arcane tools limitations
    Inteligence(Inteligence),
    /// precise/range weapons damage + dodge chance and speed
    Dexterity(Dexterity),
    /// health scaling + effects resistance
    Constitution(Constitution),
}

#[test]
pub fn test_macros() {
    let a = Health(11);
    let b = Health(2);
    println!("{:?}+{:?}={:?}", a, b, a + b);
    println!("{:?}/{:?}={:?}", a, 4, a / 4);
}
