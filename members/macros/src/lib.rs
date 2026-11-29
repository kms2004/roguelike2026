use proc_macro::TokenStream;

extern crate proc_macro;

fn extract_name(mut name: String) -> String {
    if name.starts_with("pub") {
        name = name.strip_prefix("pub").unwrap().trim().to_string();
    }
    if name.starts_with("(crate)") {
        name = name.strip_prefix("(crate)").unwrap().trim().to_string();
    }
    name = name
        .strip_prefix("struct")
        .unwrap()
        .to_owned()
        .trim()
        .to_string();
    let rem_from = name.find("(").unwrap();
    name.split_at(rem_from).0.to_owned()
}

#[proc_macro_derive(AddSub)]
pub fn auto_add_sub(input: TokenStream) -> TokenStream {
    let name = extract_name(input.to_string());
    "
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
"
    .replace("<Type>", &name)
    .parse()
    .unwrap()
}

#[proc_macro_derive(OrdEq)]
pub fn auto_ord_eq(input: TokenStream) -> TokenStream {
    let name = extract_name(input.to_string());
    "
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
"
    .replace("<Type>", &name)
    .parse()
    .unwrap()
}

#[proc_macro_derive(MulDivi16)]
pub fn auto_mul_div_i16(input: TokenStream) -> TokenStream {
    let name = extract_name(input.to_string());
    "
impl std::ops::Mul<i16> for <Type> {
    type Output = <Type>;

    fn mul(self, rhs: i16) -> Self::Output {
        <Type>(self.0 * rhs)
    }
}

impl std::ops::MulAssign<i16> for <Type> {
    fn mul_assign(&mut self, rhs: i16) {
        self.0 *= rhs;
    }
}

impl std::ops::Div<i16> for <Type> {
    type Output = <Type>;

    fn div(self, rhs: i16) -> Self::Output {
        <Type>(self.0 / rhs)
    }
}

impl std::ops::DivAssign<i16> for <Type> {
    fn div_assign(&mut self, rhs: i16) {
        self.0 /= rhs;
    }
}"
    .replace("<Type>", &name)
    .parse()
    .unwrap()
}

#[proc_macro_derive(MinMaxi16)]
pub fn auto_min_max(stream: TokenStream) -> TokenStream {
    let name = extract_name(stream.to_string());
    "
    impl <Type> {
        pub const MAX: <Type> = <Type>(i16::MAX);
        pub const MIN: <Type> = <Type>(i16::MIN);
    }
    "
    .replace("<Type>", &name)
    .parse()
    .unwrap()
}
