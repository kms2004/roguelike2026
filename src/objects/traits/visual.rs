use crate::{colors::ColourDouble, prelude::*};
pub trait Visual {
    fn get_pos(&self) -> Vec2;
    fn get_char(&self) -> char;
    fn get_colour(&self) -> ColourDouble;
    fn get_index(&self, camera: Vec2) -> Option<i32> {
        let pos = (self.get_pos().0 - camera.0, self.get_pos().1 - camera.1);
        if pos.0 >= 0 && pos.0 < WIDTH && pos.1 >= 0 && pos.1 < HEIGHT {
            Some(pos.0 + pos.1 * WIDTH)
        } else {
            None
        }
    }
}
