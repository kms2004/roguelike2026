pub const ADD_SUB: &'static str = "
impl std::ops::Add for <Type> {
    type Output = <Type>;
    fn add(self, rhs: Self) -> Self::Output {
        <Type>(self.0+rhs.0)
    }
}
impl std::ops::Sub for <Type> {
    type Output = <Type>;
    fn sub(self, rhs: Self) -> Self::Output {
        <Type>(self.0-rhs.0)
    }
}
impl std::ops::AddAssign for <Type> {
    fn add_assign(&mut self, rhs: Self) {
        self.0 += rhs.0;
    }
}
impl std::ops::SubAssign for <Type> {
    fn sub_assign(&mut self, rhs: Self) {
        self.0 -= rhs.0;
    }
}
";

pub const ORD_EQ: &'static str = "
impl std::cmp::PartialEq for <Type> {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}
impl std::cmp::PartialOrd for <Type> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.0.partial_cmp(&other.0)
    }
}
impl std::cmp::Eq for <Type> {}
impl std::cmp::Ord for <Type> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.cmp(&other.0)
    }
}
";
pub static MUL_DIV: &str = "
impl std::ops::Mul<<OpType>> for <Type> {
    type Output = <Type>;

    fn mul(self, rhs: <OpType>) -> Self::Output {
        <Type>(self.0 * rhs)
    }
}

impl std::ops::MulAssign<<OpType>> for <Type> {
    fn mul_assign(&mut self, rhs: <OpType>) {
        self.0 *= rhs;
    }
}

impl std::ops::Div<<OpType>> for <Type> {
    type Output = <Type>;

    fn div(self, rhs: <OpType>) -> Self::Output {
        <Type>(self.0 / rhs)
    }
}

impl std::ops::DivAssign<<OpType>> for <Type> {
    fn div_assign(&mut self, rhs: <OpType>) {
        self.0 /= rhs;
    }
}";
pub static MIN_MAX: &str = "
impl <Type> {
    pub const MAX: <Type> = <Type>(<OpType>::MAX);
    pub const MIN: <Type> = <Type>(<OpType>::MIN);
}
";
pub static EQ_GETTERS: &str = "
impl <Type> {<GETTER>
}
";
pub static EQ_GETTERS_INNER: &str = "
    \n/// autogen
    pub fn get_<ATTR><'a>(&'a self) -> Option<&'a ItemStack> {
        self.<ATTR>.as_ref()
    }<GETTER>
";
