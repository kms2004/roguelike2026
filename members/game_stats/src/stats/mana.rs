/*!
    Mana and Inteligence are related;
    Mana values scale with Inteligence;

*/

use crate::prelude::*;
use macros::*;

#[derive(Debug, Clone, Copy, Default, AddSub, MulDiv, OrdEq, MinMax)]
#[operation_type(StatValue)]
pub struct Mana(pub StatValue);
#[derive(Debug, Clone, Copy, Default, AddSub, MulDiv, OrdEq, MinMax)]
#[operation_type(StatValue)]
pub struct Inteligence(pub StatValue);
