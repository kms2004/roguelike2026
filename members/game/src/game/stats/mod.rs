/*
    Operations on game stats might become confusing with i8 everywhere
    Since Rust type aliasing is... well aliasing - I will use structs.
    I would love to hear of a way to make a strict type alias that only fits other values of the same alias
    I might also fit some methods onto these structs
*/

use macros::*;

mod health;
mod mana;

use health::*;
use mana::*;

/// value assumed to be usually the maximum reached
/// currently inspired directly by DnD's one
const PROFILE_STAT_MAX: i16 = 20;

#[derive(Debug, Clone, Copy, Default)]
pub struct Level(pub i16);

#[derive(Debug, Clone, Copy, Default, AddSub, MulDivi16, OrdEq, MinMaxi16)]
pub struct Strength(pub i16);
#[derive(Debug, Clone, Copy, Default, AddSub, MulDivi16, OrdEq, MinMaxi16)]
pub struct Dexterity(pub i16);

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
