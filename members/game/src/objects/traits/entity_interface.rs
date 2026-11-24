pub use crate::prelude::*;

pub trait EntityInterface {
    fn entity_insert(
        &mut self,
        preset_index: EntPKey,
        pos: impl Into<Vec2>,
        force: bool,
    ) -> Result<(), PlacingError>;
}

impl EntityInterface for WorldRef {
    fn entity_insert(
        &mut self,
        preset_index: EntPKey,
        pos: impl Into<Vec2>,
        force: bool,
    ) -> Result<(), PlacingError> {
        let pos = pos.into();
        if let Some(preset) = self.entity_preset_get(&preset_index) {
            let object = preset.build(pos);
            if force {
                _ = self.free_space(pos);
            }
            self.entity_push(object);
            Ok(())
        } else {
            Err(PlacingError::PresetNotFound)
        }
    }
}
