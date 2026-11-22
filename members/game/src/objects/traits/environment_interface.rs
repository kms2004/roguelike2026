use crate::prelude::*;

pub trait EnvironmentInterface {
    fn env_push(&mut self, env_ref: EnvRef) -> Result<(), PlaceingError>;
    fn env_len(&self) -> usize;
    fn env_insert(
        &mut self,
        preset_index: EnvKey,
        pos: impl Into<Vec2>,
        force: bool,
    ) -> Result<(), PlaceingError>;
    fn env_remat(&mut self, pos: impl Into<Vec2>) -> Result<(), NotFound>;
}

impl EnvironmentInterface for WorldRef {
    fn env_len(&self) -> usize {
        self.borrow().environment.len()
    }
    fn env_push(&mut self, env_ref: EnvRef) -> Result<(), PlaceingError> {
        // cannot insert with entity or environment object already there
        if self.position_free(env_ref.get_pos()).is_err() {
            return Err(PlaceingError::PositionTaken);
        }
        self.borrow_mut().environment.push(env_ref);
        Ok(())
    }

    fn env_insert(
        &mut self,
        preset_index: EnvKey,
        pos: impl Into<Vec2>,
        force: bool,
    ) -> Result<(), PlaceingError> {
        let pos = pos.into();
        let data_ref = self.borrow_mut().data.clone();
        let data = data_ref.borrow();
        if let Some(preset) = data.environment.get(&preset_index) {
            let object = preset.build(pos, self)?;
            if force {
                _ = self.free_space(pos);
            }
            self.borrow_mut().environment.push(object);
            Ok(())
        } else {
            Err(PlaceingError::PresetNotFound)
        }
    }

    fn env_remat(&mut self, pos: impl Into<Vec2>) -> Result<(), NotFound> {
        self.borrow_mut().env_remat(pos.into())
    }
}
