// Generation of the NAME, FIELD_NAMES, and FIELD_TYPES consts.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Ident, LitStr, Result};

use crate::parse::{FieldCategory, FieldMeta};
use crate::util::{option_inner, token_to_string_literal, doc_attr_to_string_literal};

pub(crate) fn gen_struct_typeinfo(
    opt_name: &Ident,
    resolved_name: &Ident,
    fields: &[FieldMeta],
    doc_attrs: &[syn::Attribute],
) -> Result<TokenStream> {
    let type_docs: Vec<LitStr> = doc_attrs.iter()
        .map(doc_attr_to_string_literal)
        .collect::<Result<_>>()?;
    let name_str = token_to_string_literal(opt_name);
    let field_types: Vec<LitStr> = fields.iter()
        .map(|f| token_to_string_literal(&f.ty))
        .collect();
    let field_docs: Vec<Vec<LitStr>> = fields.iter()
        .map(|f| f.doc_attrs.iter().map(doc_attr_to_string_literal).collect())
        .collect::<Result<_>>()?;

    let resolved_field_types = gen_resolved_fields(fields);
    let resolved_name_str = token_to_string_literal(resolved_name);

    // `FIELD_NAMES` is already added for `opt_name` by `gen_structs`
    Ok(quote!{
        impl #opt_name {
            /// This type's name as a string, used for downstream type serialization
            pub const NAME: &str = #name_str;
            /// This type's doc attributes as a slice of strings, used for downstream type serialization
            pub const DOCS: &[&str] = &[#(#type_docs),*];
            /// This type's fields as strings, used for downstream type serialization
            pub const FIELD_TYPES: &[&str; #opt_name::FIELD_NAMES.len()] = &[#(#field_types),*];
            /// This type's fields' docs, used for downstream type serialization
            pub const FIELD_DOCS: &[&[&str]; #resolved_name::FIELD_NAMES.len()] = &[#(&[#(#field_docs),*]),*];
        }

        impl #resolved_name {
            /// This type's name as a string, used for downstream type serialization
            pub const NAME: &str = #resolved_name_str;
            /// This type's field-names as strings, used for downstream type serialization
            pub const FIELD_NAMES: &[&str] = #opt_name::FIELD_NAMES;
            /// This type's field-types as strings, used for downstream type serialization
            pub const FIELD_TYPES: &[&str; #resolved_name::FIELD_NAMES.len()] = &[#(#resolved_field_types),*];
            /// This type's fields' docs, used for downstream type serialization
            pub const FIELD_DOCS: &[&[&str]; #resolved_name::FIELD_NAMES.len()] = #opt_name::FIELD_DOCS;
        }
    })
}

/// Generate resolved struct fields as strings: option -> `"T"`, soft_option -> `"Option<T>"`,
/// nested/border -> "<resolved type>".
fn gen_resolved_fields(fields: &[FieldMeta]) -> Vec<LitStr> {
    fields
        .iter()
        .map(|f| {
            match &f.category {
                FieldCategory::Option => {
                    // Extract inner type from Option<T>
                    token_to_string_literal(&option_inner(&f.ty))
                }
                FieldCategory::SoftOption => {
                    // Keep as Option<T> -- extract inner and re-wrap
                    let inner = option_inner(&f.ty);
                    token_to_string_literal(&quote! { Option<#inner> })
                }
                FieldCategory::Nested { resolved_ty } => {
                    token_to_string_literal(resolved_ty)
                }
            }
        })
        .collect()
}
