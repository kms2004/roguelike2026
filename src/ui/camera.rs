use crate::prelude::*;

pub struct Camera {
    pos: Vec2,
    view_distance: usize,
    view_angle: f32,
    view_direction: Direction,
}

impl Camera {
    pub fn new() -> Camera {
        Camera {
            pos: Vec2(0, 0),
            view_distance: 12,
            view_angle: 0.3,
            view_direction: Direction::North,
        }
    }
    pub fn translate(&mut self, v: impl Into<Vec2>) {
        let v = v.into();
        self.pos.0 += v.0;
        self.pos.1 += v.1;
    }
    pub fn center(&mut self, center: Vec2) {
        self.pos = center - HALF_CENTER;
    }
    pub fn pos(&self) -> Vec2 {
        self.pos
    }
}

const HALF_CENTER: Vec2 = Vec2(WIDTH.strict_div(2), HEIGHT.strict_div(2));

#[test]
pub fn test_camera_create_mask_1() -> Result<(), ()> {
    let mut camera = Camera::new();
    Ok(())
}
