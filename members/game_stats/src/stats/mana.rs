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

impl Inteligence {
    pub fn get_mod(&self) -> StatValue {
        (self.0 - PROFILE_STAT_MAX / 2) / 4
    }
    pub fn get_fist(&self) -> WeaponStats {
        WeaponStats {
            weapon_type: WeaponType::Magic,
            dice: DiceSet::from((2, 2 * (3 + self.get_mod()))) + (-2),
            timeout: DiceSet::default() + 1 + (1, 1),
        }
    }
}

#[test]
pub fn test_fist_int() -> Result<(), ()> {
    let fist = Inteligence(10).get_fist();
    let results = roll_tester(fist.dice);
    let min = results.keys().min().unwrap();
    let max = results.keys().max().unwrap();
    (*min..*max + 1).for_each(|x| {
        println!(
            "{x}\t{:?}\t ({}%)",
            results.get(&x).unwrap(),
            results.get(&x).unwrap() / (TEST_TRIES / 100) as isize
        )
    });

    Ok(())
}
