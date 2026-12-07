use crate::prelude::*;

#[derive(Default, Debug, Clone, PartialEq, Eq)]
pub enum WeaponType {
    #[default]
    Simple,
    Light,
    Ranged,
    Magic,
}

#[derive(Debug, Clone)]
pub struct WeaponStats {
    pub weapon_type: WeaponType,
    pub dice: DiceSet,
    pub timeout: DiceSet,
}

impl std::default::Default for WeaponStats {
    fn default() -> Self {
        Self {
            weapon_type: WeaponType::Simple,
            dice: Default::default(),
            timeout: DiceSet::default() + 1,
        }
    }
}

impl std::fmt::Display for WeaponStats {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "type:{},dice:{}", self.weapon_type, self.dice)
    }
}

impl WeaponStats {
    pub fn calculate_fist(base_stats: &GameStats, magic: bool) -> WeaponStats {
        let mut acc = Vec::new();
        acc.push((base_stats.strength.0, base_stats.strength.get_fist()));
        acc.push((base_stats.dexterity.0, base_stats.dexterity.get_fist()));
        if magic {
            acc.push((base_stats.inteligence.0, base_stats.inteligence.get_fist()));
        };
        acc.iter().max_by(|a, b| a.0.cmp(&b.0)).unwrap().1.clone()
    }
    pub fn get_stat_bonus(&self, stats: &GameStats) -> StatValue {
        match &self.weapon_type {
            WeaponType::Simple => stats.strength.get_mod(),
            WeaponType::Light | WeaponType::Ranged => stats.dexterity.get_mod(),
            WeaponType::Magic => stats.inteligence.get_mod(),
        }
    }
}

impl std::fmt::Display for WeaponType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                WeaponType::Simple => "simple",
                WeaponType::Light => "light",
                WeaponType::Ranged => "ranged",
                WeaponType::Magic => "magic",
            }
        )
    }
}
