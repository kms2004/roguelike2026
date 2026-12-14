use game_core::prelude::{
    EntPKey, EntityPreset, GAME_LOG, GameData, GameDataRef, IndexElement, IntoRef, LoadingError,
    SimErr, SimpleCombatSimulation, World,
};

#[derive(Debug)]
pub enum TesterError {
    NotEnoughArguments,
    LoadingError(LoadingError),
    SimErr(SimErr),
    KeyNotFound,
    WrongArgument,
    StarOperatorOnlyAtEnd,
}

impl From<LoadingError> for TesterError {
    fn from(value: LoadingError) -> Self {
        TesterError::LoadingError(value)
    }
}

impl From<SimErr> for TesterError {
    fn from(value: SimErr) -> Self {
        TesterError::SimErr(value)
    }
}

fn main() -> Result<(), TesterError> {
    // argument parsing
    let mut args = std::env::args();
    if args.len() < 3 {
        return Err(TesterError::NotEnoughArguments);
    }
    // entity patterns
    args.next();
    let entity_1_pattern = args.next().expect("Not enough arguments");
    let entity_2_pattern = args.next().expect("Not enough arguments");
    let remainder = args.collect::<Vec<String>>();
    // auxillary arguments
    let mut runs_count = 100;
    let mut show_summary = false;
    let mut show_loading = false;
    let mut show_oneline = false;
    parse_arguments(
        &remainder,
        &mut runs_count,
        &mut show_summary,
        &mut show_loading,
        &mut show_oneline,
    )?;
    // world object setup
    let world_ref = World::default().into_ref();
    let data_ref = world_ref.borrow().data.clone();
    // load game data
    GAME_LOG.set_log_loading(show_loading);
    if let Err(err) = data_ref.borrow_mut().load_file("./data/base/modules.txt") {
        if show_loading {
            if let Some(log) = GAME_LOG.get_all_messages() {
                log.iter().for_each(|x| println!("{}", x));
            }
        }
        return Err(err.into());
    };
    let mut entities1 = Vec::new();
    let mut entities2 = Vec::new();
    load_elements(&mut entities1, &entity_1_pattern, &data_ref)?;
    load_elements(&mut entities2, &entity_2_pattern, &data_ref)?;

    let mut sim = SimpleCombatSimulation::new(None, None, 10, world_ref);
    sim.print_log = show_summary;
    sim.run_count = runs_count;
    for ent1 in &entities1 {
        if show_oneline {
            print!(
                "{} ",
                data_ref
                    .borrow()
                    .entities
                    .get(ent1)
                    .expect("...")
                    .object
                    .name
            );
            if entities2.len() > 1 {
                println!("");
            }
        }
        for ent2 in &entities2 {
            if !show_oneline {
                print!(
                    ">>{} vs {}<<",
                    data_ref
                        .borrow()
                        .entities
                        .get(ent1)
                        .expect("...")
                        .object
                        .name,
                    data_ref
                        .borrow()
                        .entities
                        .get(ent2)
                        .expect("...")
                        .object
                        .name
                );
            } else {
                print!(
                    ">> {} ",
                    data_ref
                        .borrow()
                        .entities
                        .get(ent2)
                        .expect("...")
                        .object
                        .name
                );
            }
            sim.entity_1 = Some(*ent1);
            sim.entity_2 = Some(*ent2);
            if show_oneline {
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

pub fn load_elements(
    output: &mut Vec<EntPKey>,
    pattern: &str,
    data_ref: &GameDataRef,
) -> Result<(), TesterError> {
    if pattern.contains("*") {
        if !pattern.ends_with("*") {
            return Err(TesterError::StarOperatorOnlyAtEnd);
        }
        let pattern = pattern
            .strip_suffix("*")
            .expect("couldn't remove the last character '*'");
        *output = data_ref
            .borrow()
            .entities
            .get_iter()
            .filter(|x| x.1.element_id.starts_with(pattern))
            .map(|x| *x.0)
            .collect();
        Ok(())
    } else {
        if let Some(entity_key) = data_ref.borrow().entities.get_key_by_name(pattern) {
            output.push(*entity_key);
            Ok(())
        } else {
            Err(TesterError::KeyNotFound)
        }
    }
}

pub fn parse_arguments(
    remainder: &Vec<String>,
    runs_count: &mut usize,
    show_summary: &mut bool,
    show_loading: &mut bool,
    show_oneline: &mut bool,
) -> Result<(), TesterError> {
    for i in 0..remainder.len() {
        let flag = remainder.get(i).expect("indexing within limits");
        if flag.eq("--summary") {
            *show_summary = true;
        }
        if flag.contains("-r=") {
            if let Ok(value) = flag
                .strip_prefix("-r=")
                .expect("consistency")
                .parse::<usize>()
            {
                *runs_count = value;
            } else {
                eprintln!("given number of runs isn't a value, breaking");
                return Err(TesterError::WrongArgument);
            }
        }
        if flag.eq("--loading") {
            *show_loading = true;
        }
        if flag.eq("--oneline") {
            *show_oneline = true;
        }
    }
    Ok(())
}

#[test]
pub fn test_effective_dice() -> Result<(), TesterError> {
    let world_ref = World::default().into_ref();
    let data_ref = world_ref.borrow().data.clone();
    data_ref
        .borrow_mut()
        .load_file("../../data/base/modules.txt")?;
    let keys: Vec<IndexElement<EntityPreset>> = data_ref
        .borrow()
        .entities
        .get_iter()
        .map(|x| x.1.clone())
        .collect();
    let mut entity_ref;
    for ent1 in keys {
        entity_ref = ent1.build((0, 0), &data_ref);
        println!(
            "{} with {}",
            entity_ref.borrow().get_name(),
            entity_ref.borrow().get_tool_stats(&data_ref)
        )
    }
    Ok(())
}
