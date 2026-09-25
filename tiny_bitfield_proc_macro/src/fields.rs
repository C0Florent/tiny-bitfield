use std::{fmt::Display, num::NonZeroU32};

use proc_macro2::{Ident, Literal, Span, TokenStream, TokenTree};
use quote::{ToTokens, quote};

use crate::RenameRetypeGroup;

#[derive(PartialEq, Eq, Debug)]
pub struct Field {
    pub name: char,
    pub width: NonZeroU32,
    pub rename: Option<Ident>,
    pub retype: Option<BitsType>,
}

impl Field {
    pub fn effective_name(&self) -> impl ToTokens {
        match &self.rename {
            Some(r) => r.clone(),
            None => Ident::new(&self.name.to_string(), Span::call_site()),
        }
    }
}

#[derive(PartialEq, Eq, Debug, Clone, Copy)]
pub enum BitsType {
    Bool,
    U8,
    U16,
    U32,
    U64,
    U128,
}

impl Display for BitsType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            Self::Bool => write!(f, "bool"),
            Self::U8 => write!(f, "u8"),
            Self::U16 => write!(f, "u16"),
            Self::U32 => write!(f, "u32"),
            Self::U64 => write!(f, "u64"),
            Self::U128 => write!(f, "u128"),
        }
    }
}

impl ToTokens for BitsType {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        match *self {
            Self::Bool => tokens.extend(quote!(bool)),
            Self::U8 => tokens.extend(quote!(u8)),
            Self::U16 => tokens.extend(quote!(u16)),
            Self::U32 => tokens.extend(quote!(u32)),
            Self::U64 => tokens.extend(quote!(u64)),
            Self::U128 => tokens.extend(quote!(u128)),
        }
    }
}

impl TryFrom<u32> for BitsType {
    type Error = ();

    fn try_from(bit_length: u32) -> Result<Self, Self::Error> {
        match bit_length {
            1 => Ok(Self::Bool),
            8 => Ok(Self::U8),
            16 => Ok(Self::U16),
            32 => Ok(Self::U32),
            64 => Ok(Self::U64),
            128 => Ok(Self::U128),
            _ => Err(()),
        }
    }
}

impl TryFrom<Ident> for BitsType {
    type Error = ();

    fn try_from(id: Ident) -> Result<Self, Self::Error> {
        match id.to_string().as_ref() {
            "u8" => Ok(Self::U8),
            "u16" => Ok(Self::U16),
            "u32" => Ok(Self::U32),
            "u64" => Ok(Self::U64),
            "u128" => Ok(Self::U128),
            "bool" => Ok(Self::Bool),
            _ => Err(()),
        }
    }
}

impl BitsType {
    pub fn bits(self) -> u32 {
        match self {
            Self::Bool => 1,
            Self::U8 => 8,
            Self::U16 => 16,
            Self::U32 => 32,
            Self::U64 => 64,
            Self::U128 => 128,
        }
    }

    pub fn cast(self) -> TokenStream {
        match self {
            Self::Bool => quote!(!= 0),
            Self::U8 => quote!(as u8),
            Self::U16 => quote!(as u16),
            Self::U32 => quote!(as u32),
            Self::U64 => quote!(as u64),
            Self::U128 => quote!(as u128),
        }
    }
}

#[derive(Default, Eq, PartialEq)]
pub struct Fields {
    /// The identifiers that were used in the bit pattern
    pub idents: Vec<Ident>,
    pub fields: Vec<Field>,
}

impl Fields {
    pub fn parse_pattern_with_renames(
        mut tokens: std::iter::Peekable<impl Iterator<Item = TokenTree>>,
    ) -> Self {
        let mut fields = Self::default();
        while let Some(TokenTree::Ident(id)) = tokens.next_if(|t| matches!(t, TokenTree::Ident(_)))
        {
            for c in id.to_string().chars() {
                fields
                    .extend_one_char(c)
                    .expect("invalid character in bit pattern: {c:?}");
            }
            fields.idents.push(id);
        }

        if let Some(rename_block) = tokens.next() {
            let TokenTree::Group(rename_block) = rename_block else {
                panic!("expected rename block or end of stream");
            };
            let rename_tokens = rename_block.stream().into_iter();
            let renames = RenameRetypeGroup::from_tokens(rename_tokens, &fields);

            renames.apply_to(&mut fields);

            assert!(
                tokens.next().is_none(),
                "unexpected tokens after rename block"
            );
        }

        fields
    }

    pub fn bit_length(&self) -> u32 {
        self.fields.iter().fold(0, |acc, f| acc + f.width.get())
    }

    pub fn has_field(&self, id: char) -> bool {
        self.fields.iter().any(|f| f.name == id)
    }

    pub fn has_char(&self, c: char) -> bool {
        self.fields.iter().any(|f| f.name == c)
    }

    pub fn generate_bindings(&self, expr: &TokenStream, ty: BitsType) -> TokenStream {
        let mut decls = quote!();
        let mut assigns = quote!();

        for (f @ Field { width, retype, .. }, rshift) in self.iter_with_rshift() {
            let name = f.effective_name();
            let width = width.get();
            let mask = Literal::u32_unsuffixed(1_u32.strict_shl(width).strict_sub(1));
            let ty = retype.unwrap_or(ty);
            let as_clause = retype.map(BitsType::cast).unwrap_or_default();

            decls.extend(quote!(let #name: #ty;));
            assigns.extend(quote!(
                #name = (((expr) >> #rshift) & #mask) #as_clause;
            ));
        }
        quote! {
            #decls
            {
                let expr: #ty = #expr;
                #assigns
            }
        }
    }

    pub fn extend_one_char(&mut self, c: char) -> Result<(), ()> {
        if let Some(last) = self.fields.last_mut()
            && last.name == c
        {
            last.width = last.width.saturating_add(1);
        } else {
            if c != '_' && self.has_char(c) {
                return Err(());
            }
            self.fields.push(Field {
                name: c,
                width: NonZeroU32::new(1).unwrap(),
                retype: None,
                rename: None,
            });
        }

        Ok(())
    }

    pub fn newtype_doc_comment(&self) -> TokenStream {
        let bitpat_str = self
            .idents
            .iter()
            .by_ref()
            .map(|id| id.to_string())
            .collect::<Vec<_>>()
            .join(" ");
        let field_docs = self
            .iter_with_rshift()
            .map(|(f, rshift)| {
                let name = &f.name;
                let o_retype = f
                    .retype
                    .as_ref()
                    .map(|r| format!(" ({r})"))
                    .unwrap_or_default();
                let o_rename = f
                    .rename
                    .as_ref()
                    .map(|r| format!(": {r}"))
                    .unwrap_or_default();
                let bits = f.width.get();
                let bit_hi = rshift + bits - 1;
                let bit_lo = rshift;
                format!("- `{name}`{o_retype}{o_rename}: {bits} bits ({bit_hi}-{bit_lo})\n")
            })
            .collect::<String>();

        let doc = format!(
            "# Bitfield\n Bits: `{bitpat_str}` ({} bits)\n{field_docs}\n",
            self.bit_length()
        );

        quote! {
            #[doc = #doc]
        }
    }

    pub fn iter_with_rshift(&self) -> IterWithShift<'_> {
        IterWithShift {
            fields_iter: self.fields.iter(),
            rshift: self.bit_length(),
        }
    }
}

pub struct IterWithShift<'a> {
    fields_iter: std::slice::Iter<'a, Field>,
    rshift: u32,
}
impl<'a> std::iter::Iterator for IterWithShift<'a> {
    type Item = (&'a Field, u32);
    fn next(&mut self) -> Option<Self::Item> {
        let field = self.fields_iter.next();

        match field {
            Some(f) => {
                self.rshift -= f.width.get();
                Some((f, self.rshift))
            }
            None => None,
        }
    }
}
