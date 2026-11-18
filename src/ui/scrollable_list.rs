use std::{collections::HashMap, fmt::Display};

use crate::{
    math::Vec2,
    ui::{Buffer, interface::highlight_option},
};

/// For a list of N elements within L lines of text (1 element per line);
/// Current line L, middle M = floor(L/2)-1
/// First line is 0, last line is N-1;
/// When L<=M - move highlighted element between (0,M];
/// When L within (M,N-M-1) - move list instead (skip L-M elements);.
/// When L>=N-M-1 - move highlighted element between [N-M-1,N-1);

pub fn draw_scrollable_list(
    buffer: &mut Buffer,
    elements: HashMap<usize, impl Display>,
    selection: usize,
    rows: usize,
    corner: impl Into<Vec2> + Copy,
) {
    // TODO: FIX THIS UP
    // if selection > 1 {
    //     buffer.push_text(corner, &elements.get(&(selection - 2)).unwrap().to_string());
    // }
    // if selection > 0 {
    //     buffer.push_text(
    //         corner.into() + (0, 1),
    //         &elements.get(&(selection - 1)).unwrap().to_string(),
    //     );
    // }
    let center = corner.into() + (0, (rows / 2) as i32);
    for i in 0..1 + rows / 2 {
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

    // if elements.len() - 1 > selection {
    //     buffer.push_text(
    //         corner.into() + (0, 3),
    //         &elements.get(&(selection + 1)).unwrap().to_string(),
    //     );
    // }
    // if elements.len() - 2 > selection {
    //     buffer.push_text(
    //         corner.into() + (0, 4),
    //         &elements.get(&(selection + 2)).unwrap().to_string(),
    //     );
    // }
}
