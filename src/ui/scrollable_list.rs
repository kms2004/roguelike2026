use std::{collections::HashMap, fmt::Display, slice::SliceIndex};

use crate::{
    math::Vec2,
    ui::{Buffer, interface::highlight_option},
};

/// THIS TRAIT IS SUPPOSED TO BE NOT PUB
/// FOR SOME HELL OF A REASON IT OVERWRITES [T]'s get
/// AND I CAN'T WRAP MY HEAD AROUND CALLING THAT IMPLEMENTATION EXPLICITLY
trait OrderedNameCollection {
    fn get(&self, key: &usize) -> Option<&impl Display>;
    fn len(&self) -> usize;
}

impl<T: Display> OrderedNameCollection for &HashMap<usize, T> {
    fn get(&self, key: &usize) -> Option<&impl Display> {
        HashMap::get(self, key)
    }

    fn len(&self) -> usize {
        HashMap::len(self)
    }
}

impl<T: Display> OrderedNameCollection for &Vec<T> {
    fn get(&self, key: &usize) -> Option<&impl Display> {
        self.as_slice().get(*key)
    }

    fn len(&self) -> usize {
        Vec::len(self)
    }
}

pub fn draw_scrollable_list(
    buffer: &mut Buffer,
    elements: impl OrderedNameCollection,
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
                    elements.get(&(i)).unwrap().to_string(),
                );
            } else {
                buffer.push_text(
                    corner.into() + (0, i as i32),
                    &elements.get(&(i)).unwrap().to_string(),
                )
            }
        }
        return;
    }
    let center = corner.into() + (0, 3);
    for i in 0..3 {
        if selection > i {
            buffer.push_text(
                center - (0, i as i32 + 1),
                &elements.get(&(selection - i - 1)).unwrap().to_string(),
            );
        }
    }
    highlight_option(buffer, center, elements.get(&selection).unwrap());
    let mut tmp;
    for i in 1..(rows / 2) {
        tmp = match elements.get(&(selection + i)) {
            Some(v) => v.to_string(),
            None => break,
        };
        buffer.push_text(center + (0, i as i32), &tmp);
    }
}
