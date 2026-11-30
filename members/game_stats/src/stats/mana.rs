/*!
    Mana and Inteligence are related;
    Mana values scale with Inteligence;

*/

use super::*;

#[derive(Debug, Clone, Copy, Default, AddSub, MulDivi16, OrdEq, MinMaxi16)]
pub struct Mana(pub i16);
#[derive(Debug, Clone, Copy, Default, AddSub, MulDivi16, OrdEq, MinMaxi16)]
pub struct Inteligence(pub i16);
