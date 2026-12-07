use std::thread::scope;

use crate::prelude::*;

pub struct SimpleCombatSimulation {
    entity_1: EntPKey,
    entity_2: EntPKey,
    scheduler: Scheduler,
    run_count: usize,
    overtime: usize,
    world_ref: WorldRef,
}

#[derive(Debug)]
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
        entity_1: EntPKey,
        entity_2: EntPKey,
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
        }
    }
    pub fn begin(&mut self) -> Vec<BattleResolution> {
        let mut results = Vec::new();
        let data_ref = self.world_ref.borrow().data.clone();
        let data = data_ref.borrow();
        let entity1_preset = data
            .entities
            .get(&self.entity_1)
            .expect("SimpleCombatSimulation: Failed to get entity1 by key")
            .clone();
        let entity2_preset = data
            .entities
            .get(&self.entity_2)
            .expect("SimpleCombatSimulation: Failed to get entity2 by key")
            .clone();
        drop(data);
        for _round in 0..self.run_count {
            let entity1_ref = entity1_preset.build((0, 0), &data_ref);
            let entity2_ref = entity2_preset.build((1, 0), &data_ref);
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
                let entity2 = entity1_ref.borrow();
                println!(
                    "ENTITY1: {}/{}\nENTITY2: {}/{}",
                    entity1.get_stats().health.0,
                    entity1.get_stats().max_health.0,
                    entity2.get_stats().health.0,
                    entity2.get_stats().max_health.0
                );
                if !entity1_ref.borrow().is_alive() {
                    if entity2_ref.borrow().is_alive() {
                        results.push(BattleResolution::Won2);
                        break 'TURN;
                    } else {
                        results.push(BattleResolution::Stalemate);
                        break 'TURN;
                    };
                } else {
                    if !entity2_ref.borrow().is_alive() {
                        results.push(BattleResolution::Won1);
                        break 'TURN;
                    }
                }
            }
            results.push(BattleResolution::Overtime);
        }
        results
    }
}

#[test]
pub fn test_scs_01() -> Result<(), ()> {
    let mut world_ref = World::default().into_ref();
    let mut data_ref = world_ref.borrow().data.clone();
    data_ref
        .borrow_mut()
        .load(
            "
            .race base/human
            name eng Human
            health 15
            str 10
            int 10
            dex 10
            con 10

            .race base/goblin
            name eng Goblin
            health 10
            mana 0
            str 8
            int 5
            dex 8
            con 6
    
            .class base/warrior
            name eng Warrior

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
            dice 1+4d2

            .entity base/goblin_scout
            name eng Goblin Scout
            race base/goblin
            inv base/goblin
            char G
            colour brightgreen :default

           .entity base/human_adventurer
            name eng Human Adventurer
            race base/human
            inv base/human
            char H
            colour white :default
        ",
        )
        .expect("Failed data loading, check test data or state of data loading tests");
    _ = data_ref.borrow_mut().consume();
    let mut simulation = SimpleCombatSimulation::new(0, 1, 10, world_ref);
    let results = simulation.begin();
    println!("{:?}", results);
    Ok(())
}
