use crate::prelude::*;

pub trait EnvironmentInterface {
    fn env_push(&mut self, env_ref: EnvRef) -> Result<(), PlacingError>;
    fn env_len(&self) -> usize;
    fn env_insert(
        &mut self,
        preset_index: EnvKey,
        pos: impl Into<Vec2>,
        force: bool,
    ) -> Result<(), PlacingError>;
}

impl EnvironmentInterface for WorldRef {
    fn env_len(&self) -> usize {
        self.borrow().map.borrow().environment.len()
    }
    fn env_push(&mut self, env_ref: EnvRef) -> Result<(), PlacingError> {
        // cannot insert with entity or environment object already there
        if self.position_free(env_ref.get_pos()).is_err() {
            return Err(PlacingError::PositionTaken);
        }
        self.borrow_mut().map.borrow_mut().environment.push(env_ref);
        Ok(())
    }

    fn env_insert(
        &mut self,
        preset_index: EnvKey,
        pos: impl Into<Vec2>,
        force: bool,
    ) -> Result<(), PlacingError> {
        let pos = pos.into();
        let data_ref = self.borrow_mut().data.clone();
        let data = data_ref.borrow();
        if let Some(preset) = data.environment.get(&preset_index) {
            let object = preset.build(pos, self)?;
            if force {
                _ = self.free_space(pos);
            }
            self.borrow_mut().map.borrow_mut().environment.push(object);
            Ok(())
        } else {
            Err(PlacingError::PresetNotFound)
        }
    }
}
