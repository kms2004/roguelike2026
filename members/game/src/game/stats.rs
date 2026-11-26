/*
    Operations on game stats might become confusing with i8 everywhere
    Since Rust type aliasing is... well aliasing - I will use structs.
    I would love to hear of a way to make a strict type alias that only fits other values of the same alias
    I might also fit some methods onto these structs
*/

use macros::*;

#[derive(Debug, Clone, Copy, Default, AddSub, MulDivi8, OrdEq, MinMaxi8)]
pub struct Health(pub i8);
#[derive(Debug, Clone, Copy, Default, AddSub, MulDivi8, OrdEq, MinMaxi8)]
pub struct Mana(pub i8);
#[derive(Debug, Clone, Copy, Default, AddSub, MulDivi8, OrdEq, MinMaxi8)]
pub struct Strength(pub i8);
#[derive(Debug, Clone, Copy, Default, AddSub, MulDivi8, OrdEq, MinMaxi8)]
pub struct Inteligence(pub i8);
#[derive(Debug, Clone, Copy, Default, AddSub, MulDivi8, OrdEq, MinMaxi8)]
pub struct Dexterity(pub i8);
#[derive(Debug, Clone, Copy, Default, AddSub, MulDivi8, OrdEq, MinMaxi8)]
pub struct Constitution(pub i8);

#[derive(Clone, Debug, Default)]
pub struct GameStats {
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
