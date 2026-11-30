use proc_macro::TokenStream;

extern crate proc_macro;

fn extract_name(text: String) -> String {
    // panic!("{}", text);
    let mut op_at = text.find("struct").expect("no struct");
    let op = text.split_at(op_at).1.strip_prefix("struct").unwrap();
    op_at = op.find("(").expect("definition doesn't have ( after name");
    let op = op.split_at(op_at).0;
    op.to_string()
}

fn extract_op(text: String) -> String {
    // panic!("{}", name);
    let mut op_at = text.find("#[operation_type(").expect("no operation_type");
    let op = text
        .split_at(op_at)
        .1
        .strip_prefix("#[operation_type(")
        .unwrap();
    op_at = op.find(")]").expect("operation type doesn't end correctly");
    let op = op.split_at(op_at).0;
    op.to_string()
}

#[proc_macro_attribute]
pub fn operation_type(_attr: TokenStream, item: TokenStream) -> TokenStream {
    item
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

#[proc_macro_derive(MulDiv, attributes(operation_type))]
pub fn auto_mul_div(input: TokenStream) -> TokenStream {
    let optype = extract_op(input.to_string());
    let name = extract_name(input.to_string());
    "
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
}"
    .replace("<Type>", &name)
    .replace("<OpType>", &optype)
    .parse()
    .unwrap()
}

#[proc_macro_derive(MinMax, attributes(operation_type))]
pub fn auto_min_max(stream: TokenStream) -> TokenStream {
    let optype = extract_op(stream.to_string());
    let name = extract_name(stream.to_string());

    "
    impl <Type> {
        pub const MAX: <Type> = <Type>(<OpType>::MAX);
        pub const MIN: <Type> = <Type>(<OpType>::MIN);
    }
    "
    .replace("<Type>", &name)
    .replace("<OpType>", &optype)
    .parse()
    .unwrap()
}
