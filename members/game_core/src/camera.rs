use crate::prelude::*;

pub struct Camera {
    pos: Vec2,
    view_distance: usize,
    view_angle: f32,
    view_direction: Direction,
    viewport: Vec2,
}

impl Camera {
    pub fn new(viewport: Vec2) -> Camera {
        Camera {
            pos: Vec2(0, 0),
            view_distance: 12,
            view_angle: 0.3,
            view_direction: Direction::North,
            viewport,
        }
    }
    pub fn translate(&mut self, v: impl Into<Vec2>) {
        let v = v.into();
        self.pos.0 += v.0;
        self.pos.1 += v.1;
    }
    pub fn center(&mut self, center: Vec2) {
        self.pos = center - Vec2(self.viewport.0.strict_div(2), self.viewport.1.strict_div(2));
    }
    pub fn pos(&self) -> Vec2 {
        self.pos
    }
    pub fn viewport(&self) -> Vec2 {
        self.viewport
    }
    pub fn get_center(&self, center: Vec2) -> Vec2 {
        center + Vec2(self.viewport.0.strict_div(2), self.viewport.1.strict_div(2))
    }
}

#[test]
pub fn test_camera_create_mask_1() -> Result<(), ()> {
    let mut camera = Camera::new(Vec2(10, 10));
    Ok(())
}
