use proc_macro::{Group, Ident, Literal, Punct, Span, TokenStream};

extern crate proc_macro;

/*
    Using struct name and first argument derive an add fo

    impl std::ops::Add for T {
        type Output = T;

        fn add(self,rhs: Self) -> Self::Output {
            T(self.0+rhs.0)
        }

    }

*/
#[proc_macro_derive(AutoOps_Ord)]
pub fn auto_ops_ord(input: TokenStream) -> TokenStream {
    let mut name = input.to_string();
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
    name = name.split_at(rem_from).0.to_owned();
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
}"
    .replace("<Type>", &name)
    .parse()
    .unwrap()
}
