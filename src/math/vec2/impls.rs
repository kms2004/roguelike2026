use super::{Vec2, Vec2f};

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

impl std::ops::Mul<Vec2> for Vec2 {
    type Output = Vec2;

    fn mul(self, rhs: Vec2) -> Self::Output {
        Vec2(self.0 * rhs.0, self.1 * rhs.1)
    }
}

impl From<Vec2> for Vec2f {
    fn from(value: Vec2) -> Self {
        Vec2f(value.0 as f32, value.1 as f32)
    }
}

impl std::ops::Div<f32> for Vec2f {
    type Output = Vec2f;

    fn div(self, rhs: f32) -> Self::Output {
        Vec2f(self.0 / rhs, self.1 / rhs)
    }
}
impl std::ops::Div<f32> for Vec2 {
    type Output = Vec2f;

    fn div(self, rhs: f32) -> Self::Output {
        Vec2f(self.0 as f32 / rhs, self.1 as f32 / rhs)
    }
}

impl std::cmp::PartialOrd for Vec2f {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.len_euclid().partial_cmp(&other.len_euclid())
    }
}

impl std::cmp::Eq for Vec2f {}

impl std::cmp::Ord for Vec2f {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.len_euclid().total_cmp(&other.len_euclid())
    }
}

impl From<Vec2f> for Vec2 {
    fn from(value: Vec2f) -> Self {
        Vec2(value.0.round() as i32, value.1.round() as i32)
    }
}

impl std::ops::Add for Vec2f {
    type Output = Vec2f;

    fn add(self, rhs: Self) -> Self::Output {
        Vec2f(self.0 + rhs.0, self.1 + rhs.1)
    }
}

impl std::ops::Sub<Vec2f> for Vec2f {
    type Output = Vec2f;

    fn sub(self, rhs: Vec2f) -> Self::Output {
        Vec2f(self.0 - rhs.0, self.1 - rhs.1)
    }
}
