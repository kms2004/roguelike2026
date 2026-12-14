#[cfg(test)]
use crate::errors::TesterError;
#[cfg(test)]
use game_core::prelude::*;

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
