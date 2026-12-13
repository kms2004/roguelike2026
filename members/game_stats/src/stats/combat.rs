use crate::prelude::*;
use macros::*;

#[deny(clippy::pedantic)]
#[derive(Debug, Clone, Copy, Default, MulDiv, AddSub, OrdEq, MinMax)]
#[operation_type(StatValue)]
pub struct Strength(pub StatValue);

#[derive(Debug, Clone, Copy, Default, AddSub, MulDiv, OrdEq, MinMax)]
#[operation_type(StatValue)]
pub struct Dexterity(pub StatValue);

impl Dexterity {
    pub fn contest(&self, attacker_mod: i16, other: &Dexterity, defender_mod: i16) -> bool {
        let of_dice = DiceSet::default() + (1, 20) + self.0 + attacker_mod;
        let df_dice = DiceSet::default() + (1, 20) + other.0 + defender_mod;
        of_dice.roll() >= df_dice.roll()
    }

    pub fn get_mod(&self) -> StatValue {
        (self.0 - PROFILE_STAT_MAX / 2) / 4
    }
    pub fn get_fist(&self) -> WeaponStats {
        WeaponStats {
            weapon_type: WeaponType::Light,
            dice: DiceSet::default() + (1, 3 * (3 + self.get_mod())) + (-2),
            timeout: DiceSet::default() + 1 + (1, 1),
        }
    }
}

impl Strength {
    pub fn get_mod(&self) -> StatValue {
        (self.0 - PROFILE_STAT_MAX / 2) / 4
    }
    pub fn get_fist(&self) -> WeaponStats {
        WeaponStats {
            weapon_type: WeaponType::Simple,
            dice: DiceSet::from((3, (3 + self.get_mod()))) + (-2),
            timeout: DiceSet::default() + 1 + (1, 1),
        }
    }
}
#[test]
pub fn test_fist_dex() -> Result<(), ()> {
    let fist = Dexterity(10).get_fist();
    println!("{}..{}", fist.dice.min(), fist.dice.max());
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

#[test]
pub fn test_fist_str() -> Result<(), ()> {
    let fist = Strength(10).get_fist();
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
