use std::collections::HashMap;

use crate::game::Reflection;

#[derive(PartialEq, Clone, Debug)]
pub struct Entry<T: Clone> {
    pub index: usize,
    pub object: Option<T>,
}

impl<T: Clone> Entry<T> {
    pub fn new(index: usize) -> Self {
        Entry {
            index,
            object: None,
        }
    }
    pub fn with_object(mut self, object: T) -> Self {
        self.object = Some(object);
        self
    }
}

#[derive(Debug)]
pub enum ObjectRegisterError {
    DuplicateRegistration,
}

#[derive(Debug)]
pub struct ObjectRegister<V: Clone + Default> {
    map: HashMap<String, Entry<V>>,
    pub tmp: V,
}

impl<V: Clone + Default> ObjectRegister<V>
where
    // K: Hash + Eq + From<usize>,
    V: PartialEq + Reflection,
{
    pub fn new() -> Self {
        ObjectRegister {
            map: HashMap::new(),
            tmp: V::default(),
        }
    }
    pub fn release_tmp(&mut self) -> V {
        let a = self.tmp.clone();
        self.tmp = V::default();
        a
    }
    #[inline(always)]
    /// registers the inner object with given name
    pub fn register(&mut self, name: &str, line_nr: usize) {
        match self.map.get_mut(name) {
            Some(value) => {
                if value.object.is_some() {
                    self.tmp = V::default();
                    eprintln!(
                        "{line_nr}. {:?}",
                        ObjectRegisterError::DuplicateRegistration
                    )
                } else {
                    value.object = Some(self.tmp.clone());
                }
            }
            None => {
                // be it that entry is removed from the hashmap, indexing will brake
                // removal of entries is not considered to be reasonable during the process
                // additional guardlines can be added here but are not required least loading changes substantially
                self.map.insert(
                    name.to_string(),
                    Entry::new(self.map.len()).with_object(self.tmp.clone()),
                );
            }
        }
        println!("{line_nr} registered {} {}", V::reflect(), name);
        self.tmp = V::default();
    }
    #[inline(always)]
    /// (id, whether registration occured)
    pub fn register_name(&mut self, name: &str) -> (usize, bool) {
        match self.map.get(name) {
            // doesn't matter if name is already registered
            Some(v) => (v.index, false),
            None => {
                let object_id = self.map.len();
                // same issue as in .register
                self.map.insert(name.to_string(), Entry::new(object_id));
                (object_id, true)
                // }
            }
        }
    }
}
