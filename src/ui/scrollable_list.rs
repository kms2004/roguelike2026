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
    highlight_option(buffer, corner, elements.get(&selection).unwrap());
}
