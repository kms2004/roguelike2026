use super::{Vec2, Vec2f};

pub enum Vec2Iter {
    Angled(Vec2IterAngled),
    Cardinal(Vec2IterCardinal),
}

impl Vec2Iter {
    pub fn new(p1: Vec2, p2: Vec2) -> Self {
        let normal = (p2 - p1).normal();
        if normal.is_cardinal() {
            Vec2Iter::Cardinal(Vec2IterCardinal {
                p1,
                p2,
                normal,
                step: 1,
                len: (p2 - p1).len(),
            })
        } else {
            Vec2Iter::Angled(Vec2IterAngled {
                p1: Vec2f::from(p1),
                p2: Vec2f::from(p2),
                walker: Vec2f::from(p1) + Vec2f(0.5, 0.5),
                normal: (p2 - p1).normal_euclid(),
                finished: false,
            })
        }
    }
}

pub struct Vec2IterCardinal {
    p1: Vec2,
    p2: Vec2,
    normal: Vec2,
    step: i32,
    len: i32,
}

impl Iterator for Vec2Iter {
    type Item = Vec2;

    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Vec2Iter::Angled(vec2_iter_angled) => vec2_iter_angled.next(),
            Vec2Iter::Cardinal(vec2_iter_cardinal) => vec2_iter_cardinal.next(),
        }
    }
}

impl Iterator for Vec2IterCardinal {
    type Item = Vec2;

    fn next(&mut self) -> Option<Self::Item> {
        if self.step <= self.len {
            let ret = Some(self.p1 + self.normal * self.step);
            self.step += 1;
            ret
        } else {
            None
        }
    }
}
pub struct Vec2IterAngled {
    pub p1: Vec2f,
    pub p2: Vec2f,
    pub walker: Vec2f,
    pub normal: Vec2f,
    pub finished: bool,
}

impl Iterator for Vec2IterAngled {
    type Item = Vec2;

    fn next(&mut self) -> Option<Self::Item> {
        if self.finished {
            return None;
        }
        // sideways option
        let a = if self.normal.0 > 0.0 {
            // right
            Vec2f(
                self.walker.0.floor() + 1.0,
                (self.normal.1 / self.normal.0) * (self.walker.0.floor() + 1.0) + self.p1.1,
            )
            // left
        } else {
            Vec2f(
                self.walker.0.ceil() - 1.0,
                (self.normal.1 / self.normal.0) * (self.walker.0.ceil() - 1.0) + self.p1.1,
            )
        };
        // top/down option
        let b = if self.normal.1 > 0.0 {
            // top
            Vec2f(
                (self.normal.0 / self.normal.1) * (self.walker.1.floor() + 1.0) + self.p1.0,
                self.walker.1.floor() + 1.0,
            )
            // down
        } else {
            Vec2f(
                (self.normal.0 / self.normal.1) * (self.walker.1.ceil() - 1.0) + self.p1.0,
                self.walker.1.ceil() - 1.0,
            )
        };
        if (self.walker - a).len_euclid() < (self.walker - b).len_euclid() {
            self.walker = a;
        } else {
            self.walker = b;
        }
        // println!("walked a{:?} b{:?}", a, b);

        if self.walker == self.p2 {
            self.finished = true;
        }
        Some(Vec2(
            self.walker.0.floor() as i32,
            self.walker.1.floor() as i32,
        ))
    }
}
