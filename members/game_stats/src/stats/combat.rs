use crate::prelude::*;
use macros::*;

#[derive(Debug, Clone, Copy, Default, MulDiv, AddSub, OrdEq, MinMax)]
#[operation_type(StatValue)]
pub struct Strength(pub StatValue);

#[derive(Debug, Clone, Copy, Default, AddSub, MulDiv, OrdEq, MinMax)]
#[operation_type(StatValue)]
pub struct Dexterity(pub StatValue);

impl Dexterity {
    pub fn contest(&self, attacker_mod: i16, other: &Dexterity, defender_mod: i16) -> bool {
        let of_dice = DiceSet::default() + (20, 1) + self.0 + attacker_mod;
        let df_dice = DiceSet::default() + (20, 1) + other.0 + defender_mod;
        of_dice.roll() >= df_dice.roll()
    }
}
