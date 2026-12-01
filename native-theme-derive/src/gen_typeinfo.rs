// Generation of the NAME, FIELD_NAMES, and FIELD_TYPES consts.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Ident, LitStr, Result, Token};
use syn::punctuated::Punctuated;

use crate::parse::{FieldCategory, FieldMeta};
use crate::util::{option_inner, token_to_string_literal, doc_attr_to_string_literal};

pub(crate) fn gen_struct_typeinfo(
    opt_name: &Ident,
    fields: &[FieldMeta],
    doc_attrs: &[syn::Attribute],
) -> Result<TokenStream> {
    let fields: Vec<&FieldMeta> = fields.iter().filter(|f| f.public).collect();
    let type_docs: Punctuated<LitStr, Token![,]> = doc_attrs.iter()
        .map(doc_attr_to_string_literal)
        .collect::<Result<_>>()?;
    let field_type: Vec<LitStr> = fields.iter()
        .map(|f| token_to_string_literal(&f.ty))
        .collect();
    let field_docs: Vec<Punctuated<LitStr, Token![,]>> = fields.iter()
        .map(|f| f.doc_attrs.iter().map(doc_attr_to_string_literal).collect())
        .collect::<Result<_>>()?;

    let name_str: LitStr = token_to_string_literal(opt_name);
    let field_name: Vec<LitStr> = fields.iter()
        .map(|f| &f.ident)
        .map(token_to_string_literal)
        .collect();

    Ok(quote!{
        inventory::submit!(crate::typeinfo::TypeInfo {
            name: #name_str,
            docs: &[#type_docs],
            items: &[#(
                crate::typeinfo::TypeInfoItem::StructField {
                    field_name: #field_name,
                    field_type: #field_type,
                    field_docs: &[#field_docs],
                    // not yet implemented
                    field_attributes: &[],
                }
            ),*],
            // not yet implemented
            attributes: &[],
        });
    })
}

pub(crate) fn gen_struct_typeinfo_resolved(
    opt_name: &Ident,
    resolved_name: &Ident,
    fields: &[FieldMeta],
    doc_attrs: &[syn::Attribute],
) -> Result<TokenStream> {
    let ref_typeinfo = gen_struct_typeinfo(opt_name, fields, doc_attrs)?;

    let fields: Vec<&FieldMeta> = fields.iter().filter(|f| f.public).collect();
    let type_docs: Punctuated<LitStr, Token![,]> = doc_attrs.iter()
        .map(doc_attr_to_string_literal)
        .collect::<Result<_>>()?;
    let field_docs: Vec<Punctuated<LitStr, Token![,]>> = fields.iter()
        .map(|f| f.doc_attrs.iter().map(doc_attr_to_string_literal).collect())
        .collect::<Result<_>>()?;

    let resolved_field_type: Vec<LitStr> = gen_resolved_fields(&fields);
    let resolved_name_str: LitStr = token_to_string_literal(resolved_name);
    let field_name: Vec<LitStr> = fields.iter()
        .map(|f| &f.ident)
        .map(token_to_string_literal)
        .collect();

    Ok(quote!{
        #ref_typeinfo
        inventory::submit!(crate::typeinfo::TypeInfo {
            name: #resolved_name_str,
            docs: &[#type_docs],
            items: &[#(
                crate::typeinfo::TypeInfoItem::StructField {
                    field_name: #field_name,
                    field_type: #resolved_field_type,
                    field_docs: &[#field_docs],
                    // not yet implemented
                    field_attributes: &[],
                }
            ),*],
            // not yet implemented
            attributes: &[],
        });
    })
}

/// Generate resolved struct fields as strings: option -> `"T"`, soft_option -> `"Option<T>"`,
/// nested/border -> "<resolved type>".
fn gen_resolved_fields(fields: &[&FieldMeta]) -> Vec<LitStr> {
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
