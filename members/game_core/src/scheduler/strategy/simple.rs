use crate::prelude::*;

/// Check the four sides and attack if no target -> target one of them
#[derive(Default)]
pub struct StrategySimple {
    target: Option<EntityRef>,
}

impl StrategyTrait for StrategySimple {
    fn process(
        &mut self,
        entity_ref: &EntityRef,
        world_ref: &WorldRef,
    ) -> Option<(u64, ActionHandler)> {
        // break concentration on target no longer next by
        if let Some(target) = &self.target {
            if (target.get_pos() - entity_ref.get_pos()).len() > 1 {
                self.target = None;
            }
        }
        // find a target
        if self.target.is_none() {
            let candidates = world_ref.entities_around(entity_ref.get_pos(), 1);
            if candidates.len() > 1 {
                // ignore SELF
                self.target = Some(
                    candidates
                        .iter()
                        .find(|x| x.as_ptr() != entity_ref.as_ptr())
                        .expect("No first element in a vec with len>0")
                        .clone(),
                );
            }
        }
        // if found target, or there was a target, schedule an attack
        let data_ref = world_ref.borrow().data.clone();
        if let Some(target) = &self.target {
            Some((target.borrow().get_tool_stats(&data_ref).timeout.roll() as u64,(ActionHandler::SimpleAttack(
                (entity_ref.get_pos() - target.get_pos()).try_into().expect("Target should always be of distance 1 (thus direction should map) for this strategy"),
            ))))
        } else {
            None
        }
    }
}

#[test]
pub fn strategy_simple_test_01() -> Result<(), ()> {
    let mut scheduler = Scheduler::default();

    Ok(())
}
