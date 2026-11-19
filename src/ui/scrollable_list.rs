use std::{collections::HashMap, fmt::Display};

use crate::prelude::*;

/// THIS TRAIT IS SUPPOSED TO BE NOT PUB
/// FOR SOME HELL OF A REASON IT OVERWRITES [T]'s get
/// AND I CAN'T WRAP MY HEAD AROUND CALLING THAT IMPLEMENTATION EXPLICITLY
trait OrderedNameCollection {
    fn get(&mut self, key: &usize) -> Option<&impl Display>;
    fn len(&self) -> usize;
    fn get_safe(&mut self, key: &usize) -> String {
        match self.get(key) {
            Some(v) => v.to_string(),
            None => return "none".to_string(),
        }
    }
}

impl<T: Display> OrderedNameCollection for &HashMap<usize, T> {
    fn get(&mut self, key: &usize) -> Option<&impl Display> {
        HashMap::get(self, key)
    }
    fn len(&self) -> usize {
        HashMap::len(self)
    }
}

impl<T: Display> OrderedNameCollection for &Vec<T> {
    fn get(&mut self, key: &usize) -> Option<&impl Display> {
        self.as_slice().get(*key)
    }

    fn len(&self) -> usize {
        Vec::len(self)
    }
}

pub struct ItemCollection {
    data_ref: GameDataRef,
    inventory: InvRef,
    latest: String,
}

impl ItemCollection {
    pub fn new(data_ref: GameDataRef, inventory: InvRef) -> Self {
        Self {
            data_ref,
            inventory,
            latest: "".to_string(),
        }
    }
}

impl OrderedNameCollection for ItemCollection {
    fn get(&mut self, key: &usize) -> Option<&impl Display> {
        if let Some(item_stack) = self.inventory.borrow().get_ord(key) {
            self.latest = format!(
                "{}x{}",
                item_stack.amount(),
                item_stack.item(&self.data_ref).get_name()
            );
            Some(&self.latest)
        } else {
            None
        }
    }

    fn len(&self) -> usize {
        self.inventory.borrow().len()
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
        tmp = match elements.get(&(selection + i)) {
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
