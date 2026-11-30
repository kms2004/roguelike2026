#[cfg(test)]
mod test;

use std::collections::HashMap;

use chelper::prelude::*;

#[derive(Debug, Default, PartialEq)]
pub struct DiceSet {
    dice: HashMap<usize, usize>,
}

impl std::cmp::Eq for DiceSet {}

impl DiceSet {
    pub fn roll(&self) -> usize {
        self.dice
            .iter()
            .map(|(dice_kind, dice_count)| {
                dice_count
                    + (0..*dice_count)
                        .map(|_| random_usize() % dice_kind)
                        .sum::<usize>()
            })
            .sum::<usize>()
    }
}

impl std::ops::AddAssign for DiceSet {
    fn add_assign(&mut self, rhs: Self) {
        self.dice.extend(rhs.dice);
    }
}

impl std::ops::Add<(usize, usize)> for DiceSet {
    type Output = DiceSet;

    fn add(mut self, rhs: (usize, usize)) -> Self::Output {
        match self.dice.get_mut(&rhs.0) {
            Some(v) => *v += rhs.1,
            None => _ = self.dice.insert(rhs.0, rhs.1),
        };
        self
    }
}

impl From<(usize, usize)> for DiceSet {
    fn from(value: (usize, usize)) -> Self {
        DiceSet::default() + value
    }
}
