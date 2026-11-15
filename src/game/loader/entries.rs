use std::collections::HashMap;

use crate::{
    colors::ApplyColour,
    game::{Reflection, SUCCESS_COLOUR},
};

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
    DuplicateRegistration(String),
}

#[derive(Debug)]
pub struct LoaderRegister<V: RegisterElement> {
    map: HashMap<String, Entry<V>>,
    pub tmp: V,
}

pub trait RegisterElement: Clone + Default + std::fmt::Display + Reflection {}

impl<T: Clone + Default + std::fmt::Display + Reflection> RegisterElement for T {}

impl<V: RegisterElement> LoaderRegister<V> {
    pub fn get_map(&self) -> &HashMap<String, Entry<V>> {
        &self.map
    }
    pub fn len(&self) -> usize {
        self.map.len()
    }
    /// first value is amount of properly registered entries
    /// second value are those only registered by name
    pub fn len_kinds(&self) -> (usize, usize) {
        let mut registered = 0;
        let mut named = 0;
        self.map.iter().for_each(|x| {
            if x.1.object.is_some() {
                registered += 1
            } else {
                named += 1
            }
        });
        (registered, named)
    }
    pub fn new() -> Self {
        LoaderRegister {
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
                        ObjectRegisterError::DuplicateRegistration(name.to_string())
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
        println!(
            "{}",
            format!("{line_nr:03}\tloaded {}\t {}", V::reflect(), name).colour(SUCCESS_COLOUR)
        );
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
    pub fn get_by_index(&self, index: usize) -> Option<&V> {
        self.map
            .iter()
            .filter(|x| x.1.index == index)
            .last()?
            .1
            .object
            .as_ref()
    }
}
