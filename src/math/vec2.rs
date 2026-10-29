#[derive(PartialEq, Eq, Clone, Copy)]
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
}

impl std::ops::Add<Vec2> for Vec2 {
    type Output = Vec2;

    fn add(self, rhs: Vec2) -> Self::Output {
        Vec2(self.0 + rhs.0, self.1 + rhs.1)
    }
}

impl std::ops::Add<(i32, i32)> for Vec2 {
    type Output = Vec2;

    fn add(self, rhs: (i32, i32)) -> Self::Output {
        Vec2(self.0 + rhs.0, self.1 + rhs.1)
    }
}

impl From<Vec2> for (i32, i32) {
    fn from(val: Vec2) -> Self {
        val.value()
    }
}

impl From<(i32, i32)> for Vec2 {
    fn from(value: (i32, i32)) -> Self {
        Vec2(value.0, value.1)
    }
}

impl std::ops::Mul<i32> for Vec2 {
    type Output = Vec2;

    fn mul(self, rhs: i32) -> Self::Output {
        Vec2(rhs * self.0, rhs * self.1)
    }
}

impl std::ops::Div<i32> for Vec2 {
    type Output = Vec2;

    fn div(self, rhs: i32) -> Self::Output {
        Vec2(self.0 / rhs, self.1 / rhs)
    }
}

impl std::ops::Sub<(i32, i32)> for Vec2 {
    type Output = Vec2;

    fn sub(self, rhs: (i32, i32)) -> Self::Output {
        Vec2(self.0 - rhs.0, self.1 - rhs.1)
    }
}

impl std::ops::Sub<Vec2> for Vec2 {
    type Output = Vec2;

    fn sub(self, rhs: Vec2) -> Self::Output {
        Vec2(self.0 - rhs.0, self.1 - rhs.1)
    }
}

impl std::fmt::Display for Vec2 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({},{})", self.0, self.1)
    }
}

impl std::fmt::Debug for Vec2 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Vec2({},{})", self.0, self.1)
    }
}
