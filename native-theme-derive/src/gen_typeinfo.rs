// Generation of the NAME, FIELD_NAMES, and FIELD_TYPES consts.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Ident, LitStr, Result, Token};
use syn::punctuated::Punctuated;

use crate::parse::{FieldCategory, FieldMeta};
use crate::util::{option_inner, token_to_string_literal, doc_attr_to_string_literal};

pub(crate) fn gen_struct_typeinfo(
    opt_name: &Ident,
    resolved_name: Option<&Ident>,
    fields: &[FieldMeta],
    doc_attrs: &[syn::Attribute],
) -> Result<TokenStream> {
    let fields: Vec<&FieldMeta> = fields.iter().filter(|f| f.public).collect();
    let type_docs: Punctuated<LitStr, Token![,]> = doc_attrs.iter()
        .map(doc_attr_to_string_literal)
        .collect::<Result<_>>()?;
    let field_types: Punctuated<LitStr, Token![,]> = fields.iter()
        .map(|f| token_to_string_literal(&f.ty))
        .collect();
    let field_docs: Vec<Punctuated<LitStr, Token![,]>> = fields.iter()
        .map(|f| f.doc_attrs.iter().map(doc_attr_to_string_literal).collect())
        .collect::<Result<_>>()?;

    match resolved_name {
        Some(resolved_name) => {
            Ok(gen_resolved_type_info(opt_name, resolved_name, type_docs, &fields, field_types, field_docs))
        },
        None => {
            Ok(gen_generic_type_info(opt_name, type_docs, &fields, field_types, field_docs))
        }
    }
}

fn gen_resolved_type_info(
    opt_name: &Ident,
    resolved_name: &Ident,
    type_docs: Punctuated<LitStr, Token![,]>,
    fields: &[&FieldMeta],
    field_types: Punctuated<LitStr, Token![,]>,
    field_docs: Vec<Punctuated<LitStr, Token![,]>>,
) -> TokenStream {
    let name_str: LitStr = token_to_string_literal(opt_name);
    let resolved_field_types = gen_resolved_fields(fields);
    let resolved_name_str = token_to_string_literal(resolved_name);

    quote!{
        impl #opt_name {
            /// This type's name as a string, used for downstream type serialization
            pub const NAME: &str = #name_str;
            /// This type's doc attributes as a slice of strings, used for downstream type serialization
            pub const DOCS: &[&str] = &[#type_docs];
            /// This type's field-types as strings, used for downstream type serialization
            pub const FIELD_TYPES: &[&str; #opt_name::FIELD_NAMES.len()] = &[#field_types];
            /// This type's fields' docs as slices of strings, used for downstream type serialization
            pub const FIELD_DOCS: &[&[&str]; #resolved_name::FIELD_NAMES.len()] = &[#(&[#field_docs]),*];
        }

        impl #resolved_name {
            /// This type's name as a string, used for downstream type serialization
            pub const NAME: &str = #resolved_name_str;
            /// This type's doc attributes as a slice of strings, used for downstream type serialization
            pub const DOCS: &[&str] = &[#type_docs];
            /// This type's field-names as strings, used for downstream type serialization
            pub const FIELD_NAMES: &[&str] = #opt_name::FIELD_NAMES;
            /// This type's field-types as strings, used for downstream type serialization
            pub const FIELD_TYPES: &[&str; #resolved_name::FIELD_NAMES.len()] = &[#resolved_field_types];
            /// This type's fields' docs as slices of strings, used for downstream type serialization
            pub const FIELD_DOCS: &[&[&str]; #resolved_name::FIELD_NAMES.len()] = #opt_name::FIELD_DOCS;
        }
    }
}

fn gen_generic_type_info(
    opt_name: &Ident,
    type_docs: Punctuated<LitStr, Token![,]>,
    fields: &[&FieldMeta],
    field_types: Punctuated<LitStr, Token![,]>,
    field_docs: Vec<Punctuated<LitStr, Token![,]>>,
) -> TokenStream {
    let name_str: LitStr = token_to_string_literal(opt_name);
    let field_names: Punctuated<LitStr, Token![,]> = fields.iter()
        .map(|f| &f.ident)
        .map(token_to_string_literal)
        .collect();
    quote!{
        impl #opt_name {
            /// This type's name as a string, used for downstream type serialization
            pub const NAME: &str = #name_str;
            /// This type's doc attributes as a slice of strings, used for downstream type serialization
            pub const DOCS: &[&str] = &[#type_docs];
            /// This type's field-names as strings, used for downstream type serialization
            pub const FIELD_NAMES: &[&str] = &[#field_names];
            /// This type's field-types as strings, used for downstream type serialization
            pub const FIELD_TYPES: &[&str; #opt_name::FIELD_NAMES.len()] = &[#field_types];
            /// This type's fields' docs as slices of strings, used for downstream type serialization
            pub const FIELD_DOCS: &[&[&str]; #opt_name::FIELD_NAMES.len()] = &[#(&[#field_docs]),*];
        }
    }
}

/// Generate resolved struct fields as strings: option -> `"T"`, soft_option -> `"Option<T>"`,
/// nested/border -> "<resolved type>".
fn gen_resolved_fields(fields: &[&FieldMeta]) -> Punctuated<LitStr, Token![,]> {
    fields.iter()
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
