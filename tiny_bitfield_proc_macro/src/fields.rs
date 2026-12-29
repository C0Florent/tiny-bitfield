use std::{fmt::Display, num::NonZeroU32};

use proc_macro2::{Ident, Literal, Span, TokenStream, TokenTree};
use quote::{ToTokens, format_ident, quote};

use crate::RenameRetypeGroup;

#[derive(PartialEq, Eq, Debug)]
pub struct FieldBuilder {
    pub name: char,
    pub width: NonZeroU32,
    pub rename: Option<Ident>,
    pub retype: Option<BitsType>,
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

/// A [`Fields`] that may still be mid-parsing: struct
/// members are publicly mutable, and the [`BitsType`] isn't
/// known yet
#[derive(Default, Eq, PartialEq)]
pub struct FieldsBuilder {
    /// The identifiers that were used in the bit pattern
    pub idents: Vec<Ident>,
    pub fields: Vec<FieldBuilder>,
}

impl FieldsBuilder {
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

    pub fn extend_one_char(&mut self, c: char) -> Result<(), ()> {
        if let Some(last) = self.fields.last_mut()
            && last.name == c
        {
            last.width = last.width.saturating_add(1);
        } else {
            if c != '_' && self.has_char(c) {
                return Err(());
            }
            self.fields.push(FieldBuilder {
                name: c,
                width: NonZeroU32::new(1).unwrap(),
                retype: None,
                rename: None,
            });
        }

        Ok(())
    }
}

#[derive(PartialEq, Eq, Debug)]
pub struct Field {
    name: char,
    width: NonZeroU32,
    rename: Option<Ident>,
    ty: BitsType,
    /// Whether this type was explicitly set with a retype or if it's
    /// just inherited from the parent type
    explicit_type: bool,
}

impl Field {
    pub fn name(&self) -> char {
        self.name
    }
    pub fn width(&self) -> NonZeroU32 {
        self.width
    }
    pub fn rename(&self) -> Option<&Ident> {
        self.rename.as_ref()
    }
    pub fn ty(&self) -> BitsType {
        self.ty
    }
    pub fn is_explicit(&self) -> bool {
        self.explicit_type
    }

    pub fn from_builder(builder: FieldBuilder, default_type: BitsType) -> Self {
        let FieldBuilder {
            name,
            width,
            rename,
            retype,
        } = builder;

        let explicit_type = retype.is_some();
        let ty = retype.unwrap_or(default_type);

        Self {
            name,
            width,
            rename,
            ty,
            explicit_type,
        }
    }

    pub fn bitmask(&self) -> impl ToTokens {
        Literal::u32_unsuffixed(1_u32.strict_shl(self.width.get()).strict_sub(1))
    }

    pub fn extract_from_expr(&self, expr: impl ToTokens, rshift: u32) -> impl ToTokens {
        let mask = self.bitmask();
        let as_clause = self.ty.cast();

        quote!(
            ((((#expr) >> #rshift) & #mask) #as_clause);
        )
    }

    pub fn effective_name(&self) -> impl ToTokens {
        match &self.rename {
            Some(r) => r.clone(),
            None => Ident::new(&self.name.to_string(), Span::call_site()),
        }
    }
}

#[derive(Eq, PartialEq)]
pub struct Fields {
    idents: Vec<Ident>,
    fields: Vec<Field>,
    ty: BitsType,
}

/// A finalised [`FieldsBuilder`], checked for correctness and no longer mutable
impl Fields {
    pub fn idents(&self) -> &[Ident] {
        &self.idents
    }
    pub fn fields(&self) -> &[Field] {
        &self.fields
    }
    pub fn bits_type(&self) -> BitsType {
        self.ty
    }

    pub fn from_builder(builder: FieldsBuilder) -> Self {
        let ty = BitsType::try_from(builder.bit_length()).expect("invalid bit pattern length");
        let FieldsBuilder { idents, fields } = builder;

        let fields = fields
            .into_iter()
            .map(|b| Field::from_builder(b, ty))
            .collect::<Vec<_>>();

        Self { idents, fields, ty }
    }

    pub fn parse_pattern_with_renames(
        tokens: std::iter::Peekable<impl Iterator<Item = TokenTree>>,
    ) -> Self {
        Self::from_builder(FieldsBuilder::parse_pattern_with_renames(tokens))
    }

    pub fn generate_bindings(&self, expr: &TokenStream) -> TokenStream {
        let mut decls = quote!();
        let mut assigns = quote!();
        let ty = self.ty;

        for (f @ Field { ty, .. }, rshift) in self.iter_with_rshift() {
            let name = f.effective_name();
            let value = f.extract_from_expr(format_ident!("expr"), rshift);

            decls.extend(quote!(let #name: #ty;));
            assigns.extend(quote!(
                #name = #value;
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

    pub fn iter_with_rshift(&self) -> IterWithShift<'_> {
        IterWithShift {
            fields_iter: self.fields.iter(),
            rshift: self.ty.bits(),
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
        let f = self.fields_iter.next()?;

        self.rshift -= f.width.get();
        Some((f, self.rshift))
    }
}
