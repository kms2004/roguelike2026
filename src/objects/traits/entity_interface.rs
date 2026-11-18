pub use crate::prelude::*;

pub trait EntityInterface {
    fn entity_push(&mut self, ent_ref: EntityRef) -> Result<(), InsertionError>;
    fn move_by(&mut self, entity_ref: &EntityRef, v: Vec2, _log: &mut Log);
    fn interact(&mut self, entity_ref: &EntityRef, dir: Vec2, log: &mut Log);
    fn entity_len(&self) -> usize;
    fn entity_insert(
        &mut self,
        preset_index: EntPKey,
        pos: impl Into<Vec2>,
        force: bool,
    ) -> Result<(), PlaceingError>;
}

impl EntityInterface for WorldRef {
    fn entity_push(&mut self, entity: EntityRef) -> Result<(), InsertionError> {
        self.borrow_mut().entity_push(entity)
    }

    fn interact(&mut self, entity_ref: &EntityRef, dir: Vec2, log: &mut Log) {
        self.borrow_mut().interact(entity_ref, dir, log);
    }

    fn entity_len(&self) -> usize {
        self.borrow().entities.len()
    }
    fn move_by(&mut self, entity_ref: &EntityRef, v: Vec2, log: &mut Log) {
        self.borrow_mut().move_by(entity_ref, v, log);
    }

    fn entity_insert(
        &mut self,
        preset_index: EntPKey,
        pos: impl Into<Vec2>,
        force: bool,
    ) -> Result<(), PlaceingError> {
        let pos = pos.into();
        if let Some(preset) = self.entity_preset_get(&preset_index) {
            let object = preset.build(pos);
            if force {
                _ = self.free_space(pos);
            }
            // TODO: INSERT
            self.borrow_mut().entities.push(object);
            Ok(())
        } else {
            Err(PlaceingError::PresetNotFound)
        }
    }
}
