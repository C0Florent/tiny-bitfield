use proc_macro2::{Ident, TokenStream};
use quote::quote;

use crate::fields::Fields;

impl Fields {
    pub fn newtype_doc_comment(&self) -> TokenStream {
        let bitpat_str = self
            .idents()
            .iter()
            .by_ref()
            .map(|id| id.to_string())
            .collect::<Vec<_>>()
            .join(" ");
        let field_docs = self
            .iter_with_rshift()
            .map(|(f, rshift)| {
                let name = &f.name();
                let ty = f.ty();
                let o_rename = f
                    .rename()
                    .as_ref()
                    .map(|r| format!(": {r}"))
                    .unwrap_or_default();
                let bits = f.width().get();
                let bit_hi = rshift + bits - 1;
                let bit_lo = rshift;
                format!("- `{name}` ({ty}){o_rename}: {bits} bits ({bit_hi}-{bit_lo})\n")
            })
            .collect::<String>();

        let doc = format!(
            "# Bitfield\n Bits: `{bitpat_str}` ({} bits)\n{field_docs}\n",
            self.bits_type().bits()
        );

        quote! {
            #[doc = #doc]
        }
    }

    pub fn newtype_split_fields_impl(&self, struct_name: Ident) -> TokenStream {
        let split_members = self
            .fields()
            .iter()
            .map(|f| {
                let name = f.effective_name();
                let ty = f.ty();
                quote! { pub #name: #ty, }
            })
            .collect::<TokenStream>();

        let split_fields = self
            .iter_with_rshift()
            .map(|(f, rshift)| {
                let name = f.effective_name();
                let value = f.extract_from_expr(quote!(self.0), rshift);

                quote! { #name: #value, }
            })
            .collect::<TokenStream>();

        let fields_or = self
            .iter_with_rshift()
            .map(|(f, rshift)| {
                let mask = f.bitmask();
                let name = f.effective_name();
                quote! { | ((self.#name & #mask) << #rshift) }
            })
            .collect::<TokenStream>();

        quote! {
            const _: () = {
                struct SplitFields {
                    #split_members
                }

                impl ::tiny_bitfield::BitFieldNewtype for #struct_name {
                    type SplitFields = SplitFields;

                    fn split(self) -> Self::SplitFields {
                        SplitFields {
                            #split_fields
                        }
                    }
                }

                impl ::tiny_bitfield::SplitBitField {
                    type From = #struct_name;

                    fn pack(self) -> Self::From {
                        Self::From(0 #fields_or)
                    }
                }
            }
        }
    }
}
