use crate::prelude::*;

pub trait DataInterface {
    fn load_file(&mut self, file: &str) -> Result<(), LoadingError>;
    fn entity_preset_get(&self, key: &EntPKey) -> Option<IndexElement<EntityPreset>>;
}

impl DataInterface for WorldRef {
    fn load_file(&mut self, file: &str) -> Result<(), LoadingError> {
        self.borrow_mut().data.borrow_mut().load_file(file)
    }

    fn entity_preset_get(&self, key: &EntPKey) -> Option<IndexElement<EntityPreset>> {
        self.borrow().data.borrow().entities.get(key).cloned()
    }
}
