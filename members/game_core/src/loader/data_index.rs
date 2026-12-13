use std::collections::{HashMap, hash_map::Iter};

use crate::prelude::*;

#[derive(Debug, Clone)]
pub struct IndexElement<V> {
    pub element_id: String,
    pub object: V,
}

#[derive(PartialEq, Clone, Debug)]
pub struct Entry<K: KeyTrait, V: Clone> {
    pub index: K,
    pub object: Option<V>,
}

impl<K: KeyTrait, V: Clone> Entry<K, V> {
    pub fn new(index: usize) -> Self {
        Entry {
            index: index.into(),
            object: None,
        }
    }
    pub fn with_object(mut self, object: V) -> Self {
        self.object = Some(object);
        self
    }
}

impl<V> IndexElement<V> {
    pub fn new(element_id: String, object: V) -> IndexElement<V> {
        IndexElement { element_id, object }
    }
}

use std::fmt::Debug;

#[derive(Debug)]
pub struct DataIndex<K: KeyTrait, V: Clone + Debug> {
    data: HashMap<K, IndexElement<V>>,
    loading: HashMap<String, Entry<K, V>>,
    pub tmp: V,
    counter: usize,
}

pub fn eprint_duplicate_registration(line_nr: usize, name: &str) {
    log_loading(format!(
        "{}",
        format!("{line_nr} duplicate registration attempted for {}", name).colour_fg(Colour::Red)
    ));
}

pub trait KeyTrait: PartialEq + Eq + std::hash::Hash + From<usize> + Into<usize> + Clone {}
impl<T: PartialEq + Eq + std::hash::Hash + From<usize> + Into<usize> + Clone> KeyTrait for T {}
pub trait ValueTrait: Clone + Reflection + Default + Debug {}
impl<T: Clone + Reflection + Default + Debug> ValueTrait for T {}

impl<K: KeyTrait, V: ValueTrait> DataIndex<K, V> {
    pub fn insert(&mut self, key: K, name: String, element: V) -> Option<IndexElement<V>> {
        self.data.insert(key, IndexElement::new(name, element))
    }
    pub fn get(&self, key: &K) -> Option<&IndexElement<V>> {
        self.data.get(key)
    }
    pub fn get_by_name(&self, name: &str) -> Option<&IndexElement<V>> {
        if let Some(element) = self.data.iter().find(|x| x.1.element_id.eq(name)) {
            Some(element.1)
        } else {
            None
        }
    }
    pub fn get_key_by_name(&self, name: &str) -> Option<&K> {
        if let Some(element) = self.data.iter().find(|x| x.1.element_id.eq(name)) {
            Some(element.0)
        } else {
            None
        }
    }
    pub fn len(&self) -> usize {
        self.data.len()
    }
    pub fn get_counter(&self) -> K {
        self.counter.into()
    }
    #[inline(always)]
    /// (id, whether registration occured)
    /// checks both data and loading
    pub fn register_name(&mut self, name: &str) -> (K, bool) {
        if let Some((k, _)) = self
            .data
            .iter()
            .filter(|(_, v)| v.element_id == name)
            .last()
        {
            return (k.clone(), false);
        }
        match self.loading.get(name) {
            Some(v) => (v.index.clone(), false),
            None => {
                let object_id = self.counter;
                self.counter += 1;
                // same issue as in .register
                self.loading.insert(name.to_string(), Entry::new(object_id));
                (object_id.into(), true)
                // }
            }
        }
    }
    #[inline(always)]
    /// registers the inner object with given name
    pub fn register(&mut self, name: &str, line_nr: usize) {
        if self.data.iter().any(|(_, v)| v.element_id == name) {
            eprint_duplicate_registration(line_nr, name);
            return;
        }
        match self.loading.get_mut(name) {
            Some(value) => {
                if value.object.is_some() {
                    eprint_duplicate_registration(line_nr, name);
                } else {
                    value.object = Some(self.tmp.clone());
                }
            }
            None => {
                // be it that entry is removed from the hashmap, indexing will brake
                // removal of entries is not considered to be reasonable during the process
                // additional guardlines can be added here but are not required least loading changes substantially
                self.loading.insert(
                    name.to_string(),
                    Entry::new(self.counter).with_object(self.tmp.clone()),
                );
                self.counter += 1;
            }
        }
        log_loading(
            format!("{line_nr:03}\tloaded {:<CAT_LEN$}\t {}", V::reflect(), name)
                .colour(SUCCESS_COLOUR),
        );
    }
    pub fn validate(&mut self) -> Result<(), LoadingError> {
        let lacking: Vec<String> = self
            .loading
            .iter()
            .filter(|x| x.1.object.is_none())
            .map(|x| x.0.to_owned())
            .collect();
        if lacking.len() == 0 {
            Ok(())
        } else {
            Err(LoadingError::BrokenPromises(lacking))
        }
    }
    pub fn reset_loading(&mut self) {
        self.tmp = V::default();
        self.loading.clear();
    }
    pub fn unify(&mut self) -> Result<(), LoadingError> {
        self.validate()?;
        for (k, v) in &self.loading {
            if let Some(object) = &v.object {
                self.data.insert(
                    v.index.clone(),
                    IndexElement {
                        element_id: k.clone(),
                        object: object.clone(),
                    },
                );
            } else {
                return Err(LoadingError::BrokenPromisesCritical);
            }
        }
        self.loading.clear();
        Ok(())
    }
    pub fn get_iter<'a>(&'a self) -> Iter<'a, K, IndexElement<V>> {
        self.data.iter()
    }
}

impl<K: KeyTrait, V: Clone + Default + Debug> std::default::Default for DataIndex<K, V> {
    fn default() -> Self {
        Self {
            data: HashMap::new(),
            loading: HashMap::new(),
            counter: 0,
            tmp: V::default(),
        }
    }
}
