// Generation of the NAME, FIELD_NAMES, and FIELD_TYPES consts.

use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::{Ident, LitStr};

use crate::parse::{FieldCategory, FieldMeta};
use crate::util::option_inner;

pub(crate) fn gen_struct_typeinfo(
    opt_name: &Ident,
    resolved_name: &Ident,
    fields: &[FieldMeta],
) -> TokenStream {
    let name_str = into_string_literal(opt_name);
    let field_types: Vec<LitStr> = fields.iter().map(|x| into_string_literal(&x.ty)).collect();

    let resolved_field_types = gen_resolved_fields(fields);
    let resolved_name_str = into_string_literal(resolved_name);

    // `FIELD_NAMES` is already added for `opt_name` by `gen_structs`
    quote!{
        impl #opt_name {
            /// This type's name as a string, used for downstream type serialization
            pub const NAME: &str = #name_str;
            /// This type's fields as strings, used for downstream type serialization
            pub const FIELD_TYPES: &[&str; #opt_name::FIELD_NAMES.len()] = &[#(#field_types),*];
        }

        impl #resolved_name {
            /// This type's name as a string, used for downstream type serialization
            pub const NAME: &str = #resolved_name_str;
            /// This type's field-names as strings, used for downstream type serialization
            pub const FIELD_NAMES: &[&str] = #opt_name::FIELD_NAMES;
            /// This type's field-types as strings, used for downstream type serialization
            pub const FIELD_TYPES: &[&str; #resolved_name::FIELD_NAMES.len()] = &[#(#resolved_field_types),*];
        }
    }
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
                    into_string_literal(option_inner(&f.ty))
                }
                FieldCategory::SoftOption => {
                    // Keep as Option<T> -- extract inner and re-wrap
                    let inner = option_inner(&f.ty);
                    into_string_literal(quote! { Option<#inner> })
                }
                FieldCategory::Nested { resolved_ty } => {
                    into_string_literal(resolved_ty)
                }
            }
        })
        .collect()
}

/// Convert a token into a string literal token
#[inline]
fn into_string_literal(field: impl ToTokens) -> LitStr {
    LitStr::new(&field.to_token_stream().to_string(), proc_macro2::Span::call_site())
}
