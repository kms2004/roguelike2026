use crate::prelude::*;

pub struct Camera {
    pos: Vec2,
}

impl Camera {
    pub fn new() -> Camera {
        Camera { pos: Vec2(0, 0) }
    }
    pub fn translate(&mut self, v: Vec2) {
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
