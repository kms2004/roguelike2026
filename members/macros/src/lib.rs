/*!
    Since macros need to be in the root, I moved the templates to modules
*/

use proc_macro::TokenStream;

mod extractors;
mod templates;

extern crate proc_macro;
use crate::extractors::*;
use crate::templates::*;

#[proc_macro_attribute]
pub fn operation_type(_attr: TokenStream, item: TokenStream) -> TokenStream {
    item
}

#[proc_macro_derive(AddSub)]
pub fn auto_add_sub(stream: TokenStream) -> TokenStream {
    let text = preprocessing(stream);
    let name = extract_name(text);
    ADD_SUB
        .replace("<Type>", &name)
        .parse()
        .expect("failed to parse ADD_SUB output")
}

#[proc_macro_derive(OrdEq)]
pub fn auto_ord_eq(stream: TokenStream) -> TokenStream {
    let text = preprocessing(stream);
    let name = extract_name(text);
    ORD_EQ
        .replace("<Type>", &name)
        .parse()
        .expect("failed to parse ORD_EQ output")
}

#[proc_macro_derive(MulDiv, attributes(operation_type))]
pub fn auto_mul_div(stream: TokenStream) -> TokenStream {
    let text = preprocessing(stream);
    let optype = extract_op(text.clone());
    let name = extract_name(text);
    MUL_DIV
        .replace("<Type>", &name)
        .replace("<OpType>", &optype)
        .parse()
        .expect("failed to parse MUL_DIV output")
}

#[proc_macro_derive(MinMax, attributes(operation_type))]
pub fn auto_min_max(stream: TokenStream) -> TokenStream {
    let text = preprocessing(stream);
    let optype = extract_op(text.clone());
    let name = extract_name(text);
    MIN_MAX
        .replace("<Type>", &name)
        .replace("<OpType>", &optype)
        .parse()
        .expect("failed to parse MIN_MAX output")
}

#[proc_macro_attribute]
pub fn eq_slot(_attr: TokenStream, item: TokenStream) -> TokenStream {
    item
}

#[proc_macro_derive(EqGetters, attributes(eq_slot))]
pub fn auto_eq_getters(stream: TokenStream) -> TokenStream {
    let text = preprocessing(stream);
    let name = extract_name(text.clone());
    let mut output = EQ_GETTERS.replace("<Type>", &name);
    let attrs = extract_attributes::<10>(text, "#[eq_slot]");
    let mut iter = attrs.iter();
    while let Some(attr) = iter.next() {
        output = output.replace("<GETTER>", &EQ_GETTERS_INNER.replace("<ATTR>", attr));
    }
    output
        .replace("<GETTER>", "")
        .parse()
        .expect("failed to parse EQ_GETTERS output")
}
