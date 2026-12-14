use game_core::prelude::*;

mod argument_parsing;
mod constraits;
mod errors;
mod loading;
#[cfg(test)]
mod tests;

use argument_parsing::*;
use errors::*;
use loading::*;

use crate::constraits::run_constraints;

fn main() -> Result<(), TesterError> {
    let mut args = std::env::args();
    args.next();
    if let Some(arg) = args.next() {
        if arg.eq("constraint") {
            run_constraints()?;
            return Ok(());
        }
    }
    run_tester()
}

fn run_tester() -> Result<(), TesterError> {
    let (entity_1_pattern, entity_2_pattern, arguments) = initial_parse()?;
    // world object setup
    let world_ref = World::default().into_ref();
    let data_ref = world_ref.borrow().data.clone();
    // load game data
    GAME_LOG.set_log_loading(arguments.show_loading);
    if let Err(err) = data_ref.borrow_mut().load_file("./data/base/modules.txt") {
        if arguments.show_loading {
            if let Some(log) = GAME_LOG.get_all_messages() {
                log.iter().for_each(|x| println!("{}", x));
            }
        }
        return Err(err.into());
    };
    let entities1 = load_elements(&entity_1_pattern, &data_ref)?;
    let entities2 = load_elements(&entity_2_pattern, &data_ref)?;

    let mut sim = SimpleCombatSimulation::new(None, None, 10, world_ref);
    sim.print_log = arguments.show_summary;
    sim.run_count = arguments.runs_count;

    for ent1 in &entities1 {
        if arguments.show_oneline {
            print!("{} ", name(&data_ref, ent1));
            if entities2.len() > 1 {
                println!("");
            }
        }
        for ent2 in &entities2 {
            if !arguments.show_oneline {
                print!(">>{} vs {}<<", name(&data_ref, ent1), name(&data_ref, ent2));
            } else {
                print!(">> {} ", name(&data_ref, ent2));
            }
            sim.entity_1 = Some(*ent1);
            sim.entity_2 = Some(*ent2);
            if arguments.show_oneline {
                SimpleCombatSimulation::print_results_oneline(
                    sim.begin()?,
                    *ent1,
                    *ent2,
                    sim.run_count,
                    &data_ref,
                );
                println!("");
            } else {
                println!("");
                SimpleCombatSimulation::print_results(
                    sim.begin()?,
                    *ent1,
                    *ent2,
                    sim.run_count,
                    &data_ref,
                );
                println!("");
            }
        }
    }
    Ok(())
}

fn name(x: &GameDataRef, key: &EntPKey) -> String {
    x.borrow()
        .entities
        .get(key)
        .expect("...")
        .object
        .name
        .clone()
}
