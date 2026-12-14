use crate::prelude::*;

pub struct SimpleCombatSimulation {
    pub entity_1: Option<EntPKey>,
    pub entity_2: Option<EntPKey>,
    scheduler: Scheduler,
    pub run_count: usize,
    overtime: usize,
    world_ref: WorldRef,
    pub print_log: bool,
}

#[derive(Debug, PartialEq)]
pub enum BattleResolution {
    /// second entity died first
    Won1,
    /// first entity died first
    Won2,
    /// both died in same turn
    Stalemate,
    /// overtime was reached
    Overtime,
}

impl SimpleCombatSimulation {
    pub fn new(
        entity_1: Option<EntPKey>,
        entity_2: Option<EntPKey>,
        run_count: usize,
        world_ref: WorldRef,
    ) -> Self {
        SimpleCombatSimulation {
            entity_1,
            entity_2,
            scheduler: Scheduler::default(),
            run_count,
            overtime: 1_000,
            world_ref,
            print_log: false,
        }
    }
    pub fn begin(&mut self) -> Result<Vec<BattleResolution>, SimErr> {
        let entity1 = if let Some(ent1) = self.entity_1 {
            ent1
        } else {
            return Err(SimErr::NoEntity1);
        };
        let entity2 = if let Some(ent2) = self.entity_2 {
            ent2
        } else {
            return Err(SimErr::NoEntity2);
        };
        let mut results = Vec::new();
        let data_ref = self.world_ref.borrow().data.clone();
        let data = data_ref.borrow();
        let entity1_preset = data
            .entities
            .get(&entity1)
            .expect("SimpleCombatSimulation: Failed to get entity1 by key")
            .clone();
        let entity2_preset = data
            .entities
            .get(&entity2)
            .expect("SimpleCombatSimulation: Failed to get entity2 by key")
            .clone();
        let mut resolved_round;
        drop(data);
        for _round in 0..self.run_count {
            resolved_round = false;
            let entity1_ref = entity1_preset.build((0, 0), &data_ref);
            let entity2_ref = entity2_preset.build((1, 0), &data_ref);
            self.world_ref
                .entity_push(entity1_ref.clone())
                .expect("Cannot add entity1");
            self.world_ref
                .entity_push(entity2_ref.clone())
                .expect("Cannot add entity2");
            self.scheduler.clear();
            self.scheduler.current_time;
            self.scheduler
                .push_time_share(EntityTimeShare {
                    entity_ref: entity1_ref.clone(),
                    finish_time: self.scheduler.current_time,
                    action: None,
                    strategy: Box::new(StrategySimple::default()),
                })
                .expect("Failed to insert entity1's ref into the scheduler");
            self.scheduler
                .push_time_share(EntityTimeShare {
                    entity_ref: entity2_ref.clone(),
                    finish_time: self.scheduler.current_time,
                    action: None,
                    strategy: Box::new(StrategySimple::default()),
                })
                .expect("Failed to insert entity2's ref into the scheduler");
            'TURN: for _turn in 0..self.overtime {
                self.scheduler.proceed(&mut self.world_ref);
                let entity1 = entity1_ref.borrow();
                let entity2 = entity2_ref.borrow();
                GAME_LOG.push_message(format!(
                    "{}: {}/{} vs {}: {}/{}",
                    entity1.get_name(),
                    entity1.get_stats().health.0,
                    entity1.get_stats().max_health.0,
                    entity2.get_name(),
                    entity2.get_stats().health.0,
                    entity2.get_stats().max_health.0
                ));
                if !entity1_ref.borrow().is_alive() {
                    if entity2_ref.borrow().is_alive() {
                        resolved_round = true;
                        results.push(BattleResolution::Won2);
                        break 'TURN;
                    } else {
                        resolved_round = true;
                        results.push(BattleResolution::Stalemate);
                        break 'TURN;
                    };
                } else {
                    if !entity2_ref.borrow().is_alive() {
                        resolved_round = true;
                        results.push(BattleResolution::Won1);
                        break 'TURN;
                    }
                }
            }
            if !resolved_round {
                results.push(BattleResolution::Overtime);
            }
            self.world_ref
                .entity_remat((1, 0))
                .expect("Failed to remove entity at the end of a test");
            self.world_ref
                .entity_remat((0, 0))
                .expect("Failed to remove entity at the end of a test");
        }
        if self.print_log {
            for message in GAME_LOG.get_all_messages().expect("FAILED TO GET MESSAGES") {
                println!("{}", message);
            }
        }
        Ok(results)
    }
    pub fn print_results(
        results: Vec<BattleResolution>,
        entity_1: EntPKey,
        entity_2: EntPKey,
        runs: usize,
        data_ref: &GameDataRef,
    ) {
        let win1_count = results
            .iter()
            .filter(|x| **x == BattleResolution::Won1)
            .count();
        let win2_count = results
            .iter()
            .filter(|x| **x == BattleResolution::Won2)
            .count();
        let stalemate_count = results
            .iter()
            .filter(|x| **x == BattleResolution::Stalemate)
            .count();
        let overtime_count = results
            .iter()
            .filter(|x| **x == BattleResolution::Overtime)
            .count();
        println!(
            "{}: {} ({:.02}%)",
            data_ref
                .borrow()
                .entities
                .get(&entity_1)
                .expect("...")
                .object
                .name,
            win1_count,
            100.0 * (win1_count as f64) / (runs as f64)
        );
        println!(
            "{}: {} ({:.02}%)",
            data_ref
                .borrow()
                .entities
                .get(&entity_2)
                .expect("...")
                .object
                .name,
            win2_count,
            100.0 * (win2_count as f64) / (runs as f64)
        );
        println!(
            "Stalemate: {} ({:.02}%)",
            stalemate_count,
            100.0 * (stalemate_count as f64) / (runs as f64)
        );
        println!(
            "Overtime: {} ({:.02}%)",
            overtime_count,
            100.0 * (overtime_count as f64) / (runs as f64)
        );
    }
    pub fn print_results_oneline(
        results: Vec<BattleResolution>,
        entity_1: EntPKey,
        entity_2: EntPKey,
        runs: usize,
        data_ref: &GameDataRef,
    ) {
        let win1_count = results
            .iter()
            .filter(|x| **x == BattleResolution::Won1)
            .count();
        let win2_count = results
            .iter()
            .filter(|x| **x == BattleResolution::Won2)
            .count();
        let stalemate_count = results
            .iter()
            .filter(|x| **x == BattleResolution::Stalemate)
            .count();
        let overtime_count = results
            .iter()
            .filter(|x| **x == BattleResolution::Overtime)
            .count();
        print!(
            "{:.02}",
            // data_ref
            //     .borrow()
            //     .entities
            //     .get(&entity_1)
            //     .expect("...")
            //     .object
            //     .name,
            // win1_count,
            100.0 * (win1_count as f64) / (runs as f64)
        );
        print!(
            ":{:.02} ",
            // data_ref
            //     .borrow()
            //     .entities
            //     .get(&entity_2)
            //     .expect("...")
            //     .object
            //     .name,
            // win2_count,
            100.0 * (win2_count as f64) / (runs as f64)
        );
        print!(
            "({:.02}%/",
            // stalemate_count,
            100.0 * (stalemate_count as f64) / (runs as f64)
        );
        print!(
            "{:.02})",
            // overtime_count,
            100.0 * (overtime_count as f64) / (runs as f64)
        );
    }
}

#[derive(Debug)]
pub enum SimErr {
    NoEntity1,
    NoEntity2,
}

#[test]
pub fn test_scs_01() -> Result<(), SimErr> {
    let world_ref = World::default().into_ref();
    let data_ref = world_ref.borrow().data.clone();
    data_ref
        .borrow_mut()
        .load(
            "
            .race base/human
            name Human
            health 50
            str 10
            int 10
            dex 10
            con 10

            .race base/goblin
            name Goblin
            health 40
            str 11
            int 5
            dex 11
            con 6
    
            .class base/warrior
            name Warrior

            .inventory base/goblin
            + base/wooden_club 1
            
            .inventory base/human
            + base/iron_sword 1

            .item base/iron_sword
            name Iron Sword
            category tool Short Sword
            weapon_type simple
            dice 2+4d4

            .item base/wooden_club
            name Wooden Club
            category tool Nature's Gift
            weapon_type simple
            dice 2+3d4

            .entity base/goblin_scout
            name Goblin Scout
            race base/goblin
            inv base/goblin
            char G
            colour brightgreen :default

           .entity base/human_adventurer
            name Human Adventurer
            race base/human
            inv base/human
            char H
            colour white :default
        ",
        )
        .expect("Failed data loading, check test data or state of data loading tests");
    _ = data_ref.borrow_mut().consume();
    let mut simulation = SimpleCombatSimulation::new(Some(0), Some(1), 100, world_ref);

    SimpleCombatSimulation::print_results(
        simulation.begin()?,
        0,
        1,
        simulation.run_count,
        &data_ref,
    );
    Ok(())
}
