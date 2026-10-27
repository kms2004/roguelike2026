use crate::prelude::*;

pub trait MutVisual {
    // assumes that position can be changed
    fn get_pos_mut(&mut self) -> &mut Vec2;
    // doesn't assume that char can be changed
    fn get_char_mut(&mut self) -> Result<&mut char, ()> {
        Err(())
    }
    // doesn't assume that colour cna be changed
    fn get_colour_mut(&mut self) -> Result<&mut ColourDouble, ()> {
        Err(())
    }
}
