/*!
   Health and Constitution are related;
   Health values scale with Constitution;
*/

use crate::prelude::*;

use super::*;

pub const HEALTH_BASE: Health = Health(5);

#[derive(Debug, Clone, Copy, Default, AddSub, MulDiv, OrdEq, MinMax)]
#[operation_type(StatValue)]
pub struct Health(pub StatValue);

#[derive(Debug, Clone, Copy, Default, AddSub, MulDiv, OrdEq, MinMax)]
#[operation_type(StatValue)]
pub struct Constitution(pub StatValue);

impl From<(Level, Constitution)> for Health {
    fn from(value: (Level, Constitution)) -> Self {
        (HEALTH_BASE * (5 + value.1.health_mod())).level_scale(&value.0)
    }
}

impl Constitution {
    pub fn health_mod(&self) -> i16 {
        (self.0 - (PROFILE_STAT_MAX / 2)) / 2
    }
}

impl Health {
    pub fn level_scale(mut self, level: &Level) -> Health {
        self.0 *= level.0;
        self
    }
}

#[test]
fn test_health_scaling() {
    print!("|Const\t|Mod\t");
    (1..21).for_each(|x| print!("|L{:02}\t", x));
    println!("|");
    for value in (1..21).rev() {
        print!("|{:02}\t|{}\t", value, Constitution(value).health_mod());
        (1..21).for_each(|x| print!("|{:03}\t", Health::from((Level(x), Constitution(value))).0));
        println!("|");
    }
}
