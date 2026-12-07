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
        let of_dice = DiceSet::default() + (20, 1) + self.0 + attacker_mod;
        let df_dice = DiceSet::default() + (20, 1) + other.0 + defender_mod;
        of_dice.roll() >= df_dice.roll()
    }

    pub fn get_mod(&self) -> StatValue {
        (self.0 - PROFILE_STAT_MAX / 2) / 4
    }
    pub fn get_fist(&self) -> WeaponStats {
        WeaponStats {
            weapon_type: WeaponType::Light,
            dice: DiceSet::from((1, 3 * (3 + self.get_mod()))) + (-2),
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
