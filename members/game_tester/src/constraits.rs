use std::{fmt::Arguments, io::Read};

use game_core::prelude::*;

use crate::{argument_parsing::parse_arguments, errors::TesterError, name};

pub struct Constraint {
    entk1: EntPKey,
    entk2: EntPKey,
    value: f64,
    margin: f64,
}

impl Constraint {
    pub fn from_str(text: &str, data_ref: &GameDataRef) -> Result<Constraint, TesterError> {
        let parts: Vec<String> = text.split_whitespace().map(|x| x.to_owned()).collect();
        if parts.len() < 4 {
            return Err(TesterError::ConstraintError(format!(
                "not enough; '{}'",
                text
            )));
        }
        let ent1id = parts.get(0).expect("checked range above");
        let ent2id = parts.get(1).expect("checked range above");
        let value = match parts.get(2).expect("checked range above").parse::<f64>() {
            Ok(v) => v,
            Err(_) => {
                return Err(TesterError::ConstraintError(format!(
                    "value is not a float; '{}'",
                    text
                )));
            }
        };
        let margin = match parts.get(3).expect("checked range above").parse::<f64>() {
            Ok(v) => v,
            Err(_) => {
                return Err(TesterError::ConstraintError(format!(
                    "margin is not a float; '{}'",
                    text
                )));
            }
        };

        Ok(Constraint {
            entk1: match data_ref.borrow().entities.get_key_by_name(ent1id) {
                Some(key) => *key,
                None => {
                    return Err(TesterError::ConstraintError(format!(
                        "ent1 not found '{}'",
                        text
                    )));
                }
            },
            entk2: match data_ref.borrow().entities.get_key_by_name(ent2id) {
                Some(key) => *key,
                None => {
                    return Err(TesterError::ConstraintError(format!(
                        "ent2 not found '{}'",
                        text
                    )));
                }
            },
            value,
            margin,
        })
    }
    pub fn run_and_output(
        value: Result<Constraint, TesterError>,
        sim: &mut SimpleCombatSimulation,
        data_ref: &GameDataRef,
        text: &str,
    ) {
        let constraint = match value {
            Ok(value) => value,
            Err(err) => {
                println!("[???] error {err:?}");
                return;
            }
        };
        match constraint.check_constraint(sim, data_ref) {
            Ok((result, score)) => println!(
                "{}",
                format!(
                    "({}{:.03}){}",
                    if score >= 0.0 { " " } else { "" },
                    score,
                    text
                )
                .colour_fg(if result { Colour::Green } else { Colour::Red })
            ),
            // Ok((result, score)) => match result {
            //     true => println!(
            //         "{}",
            //         format!(
            //             "[{}/{}={:.03}] Success",
            //             name(data_ref, &constraint.entk1),
            //             name(data_ref, &constraint.entk2),
            //             score
            //         )
            //         .colour_fg(Colour::Green)
            //     ),
            //     false => println!(
            //         "{}",
            //         format!(
            //             "[{}/{}={:.03}] Failure",
            //             name(data_ref, &constraint.entk1),
            //             name(data_ref, &constraint.entk2),
            //             score
            //         )
            //         .colour_fg(Colour::Red)
            //     ),
            // },
            Err(err) => println!(
                "{}",
                format!(
                    "[{}/{}] Error {:?}",
                    name(data_ref, &constraint.entk1),
                    name(data_ref, &constraint.entk2),
                    err
                )
                .colour_fg(Colour::Green)
            ),
        }
    }

    pub fn check_constraint(
        &self,
        sim: &mut SimpleCombatSimulation,
        data_ref: &GameDataRef,
    ) -> Result<(bool, f64), TesterError> {
        sim.entity_1 = Some(self.entk1);
        sim.entity_2 = Some(self.entk2);
        let results = sim.begin()?;
        let mut wins = 0;
        let mut loses = 0;
        results.iter().for_each(|x| match x {
            BattleResolution::Won1 => wins += 1,
            BattleResolution::Won2 => loses += 1,
            BattleResolution::Stalemate => (),
            BattleResolution::Overtime => (),
        });
        let score = (wins - loses) as f64 / (wins + loses) as f64;
        Ok((
            (self.value - self.margin) <= score && score <= (self.value + self.margin),
            score,
        ))
    }
}

pub fn check_constraints(
    path: &str,
    sim: &mut SimpleCombatSimulation,
    data_ref: &GameDataRef,
) -> Result<(), TesterError> {
    let mut buf = String::new();
    std::fs::File::open(path)?.read_to_string(&mut buf)?;
    buf.lines().for_each(|x| {
        if x.starts_with("//") {
            println!("{}", x);
        } else {
            Constraint::run_and_output(Constraint::from_str(x, data_ref), sim, data_ref, x)
        }
    });
    Ok(())
}

pub fn run_constraints() -> Result<(), TesterError> {
    let mut args = std::env::args();
    args.next();
    args.next();
    let path = if let Some(path) = args.next() {
        path
    } else {
        return Err(TesterError::NoConstraintsPath);
    };
    let mut arguments = crate::Arguments::default();
    arguments.remainder = args.collect();
    parse_arguments(&mut arguments)?;
    GAME_LOG.set_log_loading(arguments.show_loading);
    let world_ref = World::default().into_ref();
    let data_ref = &world_ref.borrow().data.clone();
    if let Err(err) = data_ref.borrow_mut().load_file("./data/base/modules.txt") {
        if arguments.show_loading {
            if let Some(log) = GAME_LOG.get_all_messages() {
                log.iter().for_each(|x| println!("{}", x));
            }
        }
        return Err(err.into());
    };
    let mut sim = SimpleCombatSimulation::new(None, None, 10, world_ref);
    sim.print_log = arguments.show_summary;
    sim.run_count = arguments.runs_count;
    check_constraints(&path, &mut sim, data_ref)
}
