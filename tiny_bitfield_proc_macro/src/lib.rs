use proc_macro2::{TokenStream, TokenTree};

use crate::{
    fields::{BitsType, Fields},
    rename_fields::RenameRetypeGroup,
};

mod fields;
mod rename_fields;

#[proc_macro]
pub fn bitfield_read(ts: proc_macro::TokenStream) -> proc_macro::TokenStream {
    bitfield_read_impl(ts.into()).into()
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
