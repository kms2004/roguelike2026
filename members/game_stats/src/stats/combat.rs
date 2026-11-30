use crate::prelude::*;
use macros::*;

#[derive(Debug, Clone, Copy, Default, MulDiv, AddSub, OrdEq, MinMax)]
#[operation_type(StatValue)]
pub struct Strength(pub StatValue);

#[derive(Debug, Clone, Copy, Default, AddSub, MulDiv, OrdEq, MinMax)]
#[operation_type(StatValue)]
pub struct Dexterity(pub StatValue);

impl Dexterity {
    pub fn contest(&self, attacker_mod: i16, other: &Dexterity, target_mod: i16) -> i16 {
        let m = (self.0 + attacker_mod) - (other.0 + target_mod);
        todo!()
    }
}
