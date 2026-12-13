#[cfg(test)]
mod test;

use std::{cell::Cell, collections::HashMap, num::ParseIntError, sync::RwLock};

use crate::prelude::*;
use chelper::prelude::*;

#[cfg(test)]
pub(crate) use test::{TEST_TRIES, roll_tester};

#[derive(Debug, Default, Clone, PartialEq)]
pub struct DiceSet {
    base: StatValue,
    dice: HashMap<usize, StatValue>,
}

impl std::cmp::Eq for DiceSet {}

pub static RANDOM_STATE: RwLock<usize> = RwLock::new(1);
pub const RAND_A: usize = 653276;
pub const RAND_M: usize = 8388593;
impl DiceSet {
    /*
    MLCG implementation
    values for a and m from [https://www.ams.org/journals/mcom/1999-68-225/S0025-5718-99-00996-5/S0025-5718-99-00996-5.pdf]
    */
    pub fn random_init() {
        if let Ok(mut state) = RANDOM_STATE.write() {
            *state = std::time::SystemTime::elapsed(&std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs() as usize
                % RAND_M;
        }
    }
    pub fn random() -> usize {
        let mut state = if let Ok(state) = RANDOM_STATE.read() {
            state.to_owned()
        } else {
            panic!("RANDOM_STATE became locked");
        };
        state = (RAND_A * state) % RAND_M;
        if let Ok(mut state_mut) = RANDOM_STATE.write() {
            *state_mut = state;
        }
        state
    }
    pub fn roll(&self) -> StatValue {
        (self.base
            + self
                .dice
                .iter()
                .map(|(dice_count, dice_kind)| {
                    *dice_count as StatValue
                        + (0..*dice_count)
                            .map(|_| (Self::random() % *dice_kind as usize) as StatValue)
                            .sum::<StatValue>()
                })
                .sum::<StatValue>())
        .max(1)
    }
    pub fn min(&self) -> StatValue {
        (self.base
            + self
                .dice
                .iter()
                .map(|(k, _)| *k as StatValue)
                .sum::<StatValue>())
        .max(1)
    }
    pub fn max(&self) -> StatValue {
        self.base
            + self
                .dice
                .iter()
                .map(|(k, v)| v * (*k as StatValue))
                .sum::<StatValue>()
    }
}

impl std::ops::AddAssign for DiceSet {
    fn add_assign(&mut self, rhs: Self) {
        self.base += rhs.base;
        self.dice.extend(rhs.dice);
    }
}

impl std::ops::Add<StatValue> for DiceSet {
    type Output = DiceSet;

    fn add(mut self, rhs: StatValue) -> Self::Output {
        self.base += rhs;
        self
    }
}

pub type DicePair = (usize, StatValue);

impl std::ops::Add<DicePair> for DiceSet {
    type Output = DiceSet;

    fn add(mut self, rhs: DicePair) -> Self::Output {
        match self.dice.get_mut(&rhs.0) {
            Some(v) => *v += rhs.1,
            None => _ = self.dice.insert(rhs.0, rhs.1),
        };
        self
    }
}

impl std::ops::AddAssign<DicePair> for DiceSet {
    fn add_assign(&mut self, rhs: DicePair) {
        match self.dice.get_mut(&rhs.0) {
            Some(v) => *v += rhs.1,
            None => _ = self.dice.insert(rhs.0, rhs.1),
        };
    }
}

impl From<DicePair> for DiceSet {
    fn from(value: DicePair) -> Self {
        DiceSet::default() + value
    }
}

#[derive(Debug)]
pub enum DiceSetParseError {
    BaseInWrongPos,
    ParseIntError(ParseIntError),
    NonNumberAtPos(usize),
}

impl From<ParseIntError> for DiceSetParseError {
    fn from(value: ParseIntError) -> Self {
        DiceSetParseError::ParseIntError(value)
    }
}

impl TryFrom<&str> for DiceSet {
    type Error = DiceSetParseError;

    /// (A| ) (+ BdC)*
    /// where (A| ) is either some number A or nothing
    /// (+ BdC)* is some amount of
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        // trim white spaces
        let trimmed = value.replace(" ", "");
        let mut diceset = DiceSet::default();
        trimmed.split("+").enumerate().try_for_each(|(i, x)| {
            if x.contains("d") {
                // parse a dice
                let mut a = x.split("d");
                if let Some(amount_str) = a.next()
                    && let Some(value_str) = a.next()
                    && let Ok(amount) = amount_str.parse::<usize>()
                    && let Ok(value) = value_str.parse::<StatValue>()
                {
                    diceset += (amount, value);
                }
                Ok(())
            } else if i == 0 {
                // parse a constant
                diceset.base = x.parse::<StatValue>()?;
                Ok(())
            } else {
                Err(DiceSetParseError::BaseInWrongPos)
            }
        })?;
        Ok(diceset)
    }
}

impl std::fmt::Display for DiceSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}{}{}",
            if self.base != 0 {
                self.base.to_string()
            } else {
                String::new()
            },
            if self.base != 0 && self.dice.len() > 0 {
                "+"
            } else {
                ""
            },
            self.dice
                .iter()
                .enumerate()
                .map(|(i, (d, a))| format!(
                    "{}d{}{}",
                    d,
                    a,
                    if i < self.dice.len() - 1 { "+" } else { "" }
                ))
                .fold(String::new(), |mut x, n| {
                    x.push_str(&n);
                    x
                })
        )
    }
}
