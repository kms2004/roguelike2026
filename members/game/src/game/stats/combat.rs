use crate::prelude::*;
use chelper::random;
use macros::*;

#[derive(Debug, Clone, Copy, Default, AddSub, MulDivi16, OrdEq, MinMaxi16)]
pub struct Strength(pub i16);
#[derive(Debug, Clone, Copy, Default, AddSub, MulDivi16, OrdEq, MinMaxi16)]
pub struct Dexterity(pub i16);

impl Dexterity {
    pub fn contest(&self, attacker_mod: i16, other: &Dexterity, target_mod: i16) -> i16 {
        let m = (self.0 + attacker_mod) - (other.0 + target_mod);
        todo!()
    }
}
