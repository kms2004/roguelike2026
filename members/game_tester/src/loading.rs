use crate::errors::TesterError;
use game_core::prelude::*;

pub fn load_elements(pattern: &str, data_ref: &GameDataRef) -> Result<Vec<EntPKey>, TesterError> {
    let mut output = Vec::new();
    if pattern.contains("*") {
        if !pattern.ends_with("*") {
            return Err(TesterError::StarOperatorOnlyAtEnd);
        }
        let pattern = pattern
            .strip_suffix("*")
            .expect("couldn't remove the last character '*'");
        data_ref
            .borrow()
            .entities
            .get_iter()
            .filter(|x| x.1.element_id.starts_with(pattern))
            .map(|x| *x.0)
            .for_each(|x| output.push(x));
        Ok(output)
    } else {
        if let Some(entity_key) = data_ref.borrow().entities.get_key_by_name(pattern) {
            output.push(*entity_key);
            Ok(output)
        } else {
            Err(TesterError::KeyNotFound)
        }
    }
}
