use crate::{colors::ColourDouble, prelude::*};
pub trait Visual {
    fn get_pos(&self) -> Vec2;
    fn get_char(&self) -> char;
    fn get_colour(&self) -> ColourDouble;
    fn get_index(&self, camera: Vec2, viewport: Vec2) -> Option<i32> {
        self.get_pos().get_index(camera, viewport)
    }
}
