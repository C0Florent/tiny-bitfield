use proc_macro2::{TokenStream, TokenTree};
use quote::quote;

use crate::{
    fields::{BitsType, Fields},
    rename_fields::RenameRetypeGroup,
};

mod fields;
mod rename_fields;
mod newtype;

#[proc_macro]
pub fn bitfield_read(ts: proc_macro::TokenStream) -> proc_macro::TokenStream {
    bitfield_read_impl(ts.into()).into()
}

#[proc_macro_attribute]
pub fn bitfield_newtype(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    bitfield_newtype_impl(attr.into(), item.into()).into()
}

fn bitfield_read_impl(ts: TokenStream) -> TokenStream {
    let mut tokens = ts.into_iter().peekable();
    let expr = tokens
        .by_ref()
        .take_while(|t| !matches!(t, TokenTree::Punct(p) if p.as_char() == ':'))
        .collect::<TokenStream>();

    let fields = Fields::parse_pattern_with_renames(tokens);

    let ty = BitsType::try_from(fields.bit_length()).expect("invalid bit pattern length");
    fields.generate_bindings(&expr, ty)
}

fn bitfield_newtype_impl(attr: TokenStream, item: TokenStream) -> TokenStream {
    let fields = Fields::parse_pattern_with_renames(attr.into_iter().peekable());
    println!(
        "==== {} =====",
        fields
            .idents
            .iter()
            .by_ref()
            .map(|id| id.to_string())
            .collect::<Vec<_>>()
            .join(" ")
    );
    println!("item: «\n{item}\n»");

    let doc = fields.newtype_doc_comment();
    let ret = quote! {
        #doc
        #item
    };

    println!("Returning «\n{ret}\n»");
    println!("============");
    ret
}
