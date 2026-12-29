use proc_macro2::TokenStream;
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
            self.bits_type().bits()
        );

        quote! {
            #[doc = #doc]
        }
    }
}
