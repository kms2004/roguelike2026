use std::collections::HashMap;

use chelper::random_init;

use crate::{DiceSet, DiceSetParseError};

#[test]
fn test_dice_add() {
    let dice = DiceSet::default() + (20, 1) + (4, 5);
    println!("{:?}", dice);
}

const TEST_TRIES: usize = 1_000_000;
/// error margin should be divided by the amount of values
const ERROR_MARGIN: isize = 100;

fn roll_tester(dice: DiceSet) -> HashMap<usize, isize> {
    let mut results: HashMap<usize, isize> = HashMap::new();
    (0..TEST_TRIES).for_each(|_| {
        let roll = dice.roll();
        match results.get_mut(&(roll as usize)) {
            Some(v) => *v += 1,
            None => {
                results.insert(roll as usize, 1);
            }
        };
    });
    results
}

#[test]
fn test_dice_roll() {
    let dice: DiceSet = (20, 1).into();
    let results = roll_tester(dice);
    let mut failure = false;
    for x in 1..21 {
        for y in 1..21 {
            if x == y {
                continue;
            }
            if (results.get(&x).unwrap() - results.get(&y).unwrap()).abs() / 20 > ERROR_MARGIN {
                failure = true;
            }
        }
    }
    (1..21).for_each(|x| println!("{x}:{:?}", results.get(&x).unwrap()));
    if failure {
        panic!("not a linear distribution")
    }
}

#[test]
fn test_dice_roll_3() {
    let dice: DiceSet = (100, 1).into();
    let results = roll_tester(dice);
    let mut failure = false;
    for x in 1..101 {
        for y in 1..101 {
            if x == y {
                continue;
            }
            if (results.get(&x).unwrap() - results.get(&y).unwrap()).abs() / 100 > ERROR_MARGIN {
                failure = true;
            }
        }
    }
    (1..101).for_each(|x| println!("{x}:{:?}", results.get(&x).unwrap()));
    if failure {
        panic!("not a linear distribution")
    }
}

#[test]
fn test_dice_roll_sample() {
    let dice: DiceSet = (20, 1).into();
    (0..100).for_each(|x| println!("{x}:{}", dice.roll()));
}

#[test]
fn test_dice_roll_2() {
    let dice: DiceSet = (20, 5).into();
    let results = roll_tester(dice);
    // let mut failure = false;
    (5..101).for_each(|x| println!("{x}:{:?}", results.get(&x).unwrap_or(&0)));
    // if failure {
    //     panic!("not a linear distribution")
    // }
}

#[test]
fn test_dice_from_str() -> Result<(), DiceSetParseError> {
    let dice: DiceSet = "1".try_into()?;
    println!("{:?}", dice);
    let dice: DiceSet = "1d20".try_into()?;
    println!("{:?}", dice);
    let dice: DiceSet = "1+1d20".try_into()?;
    println!("{:?}", dice);
    let dice: DiceSet = "1+1d20+1d20".try_into()?;
    println!("{:?}", dice);
    let dice: DiceSet = "8+1d20+1d20+1d8+5d12+1d100".try_into()?;
    println!("{:?}", dice);
    Ok(())
}
