use std::cell::Ref;

use crate::prelude::*;

pub mod impls;
pub mod item_collection;

// pub use impls::*;
// pub use item_collection::*;

trait OrderedNameCollection {
    fn get_ordered(&mut self, key: &usize) -> Option<String>;
    fn len(&self) -> usize;
    fn get_safe(&mut self, key: &usize) -> String {
        match self.get_ordered(key) {
            Some(v) => v.to_string(),
            None => "none".to_string(),
        }
    }
}

// pub trait DataFn {}

pub struct DataCollection<F, K, V>
where
    for<'a> F: Fn(&'a Ref<'_, GameData>) -> &'a DataIndex<K, V>,
    K: KeyTrait,
    V: Clone + std::fmt::Debug,
{
    data: GameDataRef,
    func: F,
}

impl<F, K, V> DataCollection<F, K, V>
where
    for<'a> F: Fn(&'a Ref<'_, GameData>) -> &'a DataIndex<K, V>,
    K: KeyTrait,
    V: Clone + std::fmt::Debug,
{
    pub fn new(data: GameDataRef, func: F) -> Self {
        DataCollection { data, func }
    }
}

impl<F, K, V> OrderedNameCollection for DataCollection<F, K, V>
where
    for<'a> F: Fn(&'a Ref<'_, GameData>) -> &'a DataIndex<K, V>,
    K: KeyTrait,
    V: ValueTrait,
{
    fn get_ordered(&mut self, key: &usize) -> Option<String> {
        #[allow(clippy::manual_map)]
        if let Some(value) = (self.func)(&self.data.borrow()).get(&K::from(*key)) {
            Some(value.element_id.clone())
        } else {
            None
        }
    }

    fn len(&self) -> usize {
        (self.func)(&self.data.borrow()).len()
    }
}

#[allow(private_bounds)]
pub fn draw_scrollable_list(
    buffer: &mut Buffer,
    mut elements: impl OrderedNameCollection,
    selection: usize,
    rows: usize,
    corner: impl Into<Vec2> + Copy,
) {
    if rows <= 3 {
        panic!("Row cannot be less than 3");
    }
    if selection < 4 {
        for i in 0..rows.min(elements.len()) {
            if selection == i {
                highlight_option(
                    buffer,
                    corner.into() + (0, i as i32),
                    elements.get_safe(&(i)),
                );
            } else {
                buffer.push_text(corner.into() + (0, i as i32), &elements.get_safe(&(i)))
            }
        }
        return;
    }
    let center = corner.into() + (0, 3);
    for i in 0..3 {
        if selection > i {
            buffer.push_text(
                center - (0, i as i32 + 1),
                &elements.get_safe(&(selection - i - 1)),
            );
        }
    }
    highlight_option(buffer, center, elements.get_safe(&selection));
    let mut tmp;
    for i in 1..(rows / 2) {
        tmp = match elements.get_ordered(&(selection + i)) {
            Some(v) => v.to_string(),
            None => break,
        };
        buffer.push_text(center + (0, i as i32), &tmp);
    }
}

// pub fn draw_scrollable_list_mut(
//     buffer: &mut Buffer,
//     elements: impl OrderedNameCollectionMut,
//     selection: usize,
//     rows: usize,
//     corner: impl Into<Vec2> + Copy,
// ) {
//     draw_scrollable_list(buffer, elements, selection, rows, corner);
// }
