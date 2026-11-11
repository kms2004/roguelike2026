use crate::math::vec2::line_iter::Vec2Iter;

mod impls;
mod line_iter;
#[cfg(test)]
mod tests;

#[derive(PartialEq, Eq, Clone, Copy, Default)]
pub struct Vec2(pub i32, pub i32);

impl Vec2 {
    pub fn value(&self) -> (i32, i32) {
        (self.0, self.1)
    }
    pub fn value_mut(&mut self) -> (&mut i32, &mut i32) {
        (&mut self.0, &mut self.1)
    }
    pub fn sum(&self) -> i32 {
        self.0 + self.1
    }
    pub fn len(&self) -> i32 {
        self.0.abs() + self.1.abs()
    }
    pub fn len_euclid(&self) -> f32 {
        ((self.0 as f32).powf(2.0) + (self.1 as f32).powf(2.0)).sqrt()
    }
    pub fn is_cardinal(&self) -> bool {
        let normal = self.normal_euclid();
        (normal.0.abs() == 1.0 && normal.1.abs() == 0.0)
            || (normal.0.abs() == 0.0 && normal.1.abs() == 1.0)
    }
    pub fn line<'a>(p1: impl Into<Vec2>, p2: impl Into<Vec2>) -> Vec2Iter {
        Vec2Iter::new(p1.into(), p2.into())
    }
    pub fn normal_sign(&self) -> i32 {
        let normal = self.normal();
        if normal.0 != 0 {
            normal.0.signum()
        } else {
            normal.1.signum()
        }
    }
    pub fn normal(&self) -> Vec2 {
        *self / self.len()
    }
    pub fn normal_euclid(&self) -> Vec2f {
        *self / self.len_euclid()
    }
}

#[derive(PartialEq, Clone, Copy, Debug)]
pub struct Vec2f(pub f32, pub f32);

impl Vec2f {
    pub fn normal_euclid(&self) -> Vec2f {
        *self / self.len_euclid()
    }
    pub fn len_euclid(&self) -> f32 {
        ((self.0).powf(2.0) + (self.1).powf(2.0)).sqrt()
    }
}
