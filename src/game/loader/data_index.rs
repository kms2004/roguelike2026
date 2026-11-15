use std::collections::HashMap;

use crate::{
    game::loader::entries::{LoaderRegister, RegisterElement},
    prelude::*,
};

pub struct DataIndex<K: KeyTrait, V> {
    data: HashMap<K, V>,
}

pub trait KeyTrait: PartialEq + Eq + std::hash::Hash + From<usize> {}
impl<T: PartialEq + Eq + std::hash::Hash + From<usize>> KeyTrait for T {}

impl<K: KeyTrait, V> DataIndex<K, V> {
    pub fn insert(&mut self, key: K, element: V) -> Option<V> {
        self.data.insert(key, element)
    }
    pub fn get(&self, key: &K) -> Option<&V> {
        self.data.get(key)
    }
    pub fn len(&self) -> usize {
        self.data.len()
    }
}

impl<K: KeyTrait, V> std::default::Default for DataIndex<K, V> {
    fn default() -> Self {
        Self {
            data: HashMap::new(),
        }
    }
}

impl<K: KeyTrait, V: RegisterElement> TryFrom<LoaderRegister<V>> for DataIndex<K, V> {
    fn try_from(value: LoaderRegister<V>) -> Result<Self, ()> {
        let mut index: DataIndex<K, V> = DataIndex::default();
        for (_, entry) in value.get_map().iter() {
            index.insert(K::from(entry.index), entry.object.clone().unwrap());
        }
        Ok(index)
    }

    type Error = ();
}

impl<K: KeyTrait, V: RegisterElement + Into<EnvRef>> TryFrom<LoaderRegister<V>>
    for DataIndex<K, EnvRef>
{
    fn try_from(value: LoaderRegister<V>) -> Result<Self, ()> {
        let mut index: DataIndex<K, EnvRef> = DataIndex::default();
        for (_, entry) in value.get_map().iter() {
            index.insert(K::from(entry.index), entry.object.clone().unwrap().into());
        }
        Ok(index)
    }

    type Error = ();
}
