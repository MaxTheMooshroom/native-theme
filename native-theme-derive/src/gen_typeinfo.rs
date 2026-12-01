// Generation of the NAME, FIELD_NAMES, and FIELD_TYPES consts.

use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::{
    Attribute, Data, DataEnum, DataStruct, DeriveInput, Error, Field, Fields, FieldsNamed, Ident, LitStr, Result, Token, Type, Variant, Visibility,
};
use syn::punctuated::Punctuated;

use crate::parse::FieldMeta;
use crate::util::{token_to_string_literal, doc_attr_to_string_literal};

#[derive(Clone)]
enum GenItemInfo {
    EnumVariant {
        name: LitStr,
        docs: Punctuated<LitStr, Token![,]>,
        attrs: Punctuated<LitStr, Token![,]>,
    },
    StructField {
        public: bool,
        name: LitStr,
        ty: Type,
        docs: Punctuated<LitStr, Token![,]>,
        attrs: Punctuated<LitStr, Token![,]>,
    },
}

#[derive(Clone)]
pub(crate) struct GenTypeInfo {
    name: Ident,
    docs: Punctuated<LitStr, Token![,]>,
    items: Punctuated<GenItemInfo, Token![,]>,
    attrs: Punctuated<LitStr, Token![,]>,
}

impl GenItemInfo {
    fn is_public(&self) -> bool {
        matches!(self, GenItemInfo::StructField { public, .. } if *public)
    }
}

impl ToTokens for GenItemInfo {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        match self {
            GenItemInfo::StructField { public: _, name, ty, docs, attrs } => {
                let ty = token_to_string_literal(ty);
                tokens.extend(quote!{
                    crate::typeinfo::TypeInfoItem::StructField {
                        field_name: #name,
                        field_type: #ty,
                        field_docs: &[#docs],
                        field_attributes: &[#attrs],
                    }
                })
            },
            GenItemInfo::EnumVariant { name, docs, attrs } => tokens.extend(quote!{
                crate::typeinfo::TypeInfoItem::EnumVariant {
                    variant_name: #name,
                    variant_docs: &[#docs],
                    variant_attributes: &[#attrs],
                }
            }),
        }
    }
}

impl GenTypeInfo {
    pub(crate) fn from_resolved(resolved_name: &Ident, docs: &[Attribute], attrs: &[Attribute], fields: &[FieldMeta]) -> Result<Self> {
        let name = resolved_name.clone();
        
        let docs: Punctuated<LitStr, Token![,]> = docs.iter()
            .map(doc_attr_to_string_literal)
            .collect::<Result<_>>()?;

        let items: Punctuated<GenItemInfo, Token![,]> = fields.iter()
            .map(<GenItemInfo as TryFrom<&FieldMeta>>::try_from)
            .collect::<Result<_>>()?;

        let attrs: Punctuated<LitStr, Token![,]> = attrs.iter()
            .filter(|a| !a.meta.path().is_ident("doc"))
            .map(token_to_string_literal)
            .collect();

        Ok(Self { name, docs, items, attrs })
    }
}

impl ToTokens for GenTypeInfo {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let Self { name, docs, items, attrs, } = self;
        let name_str = token_to_string_literal(name);
        tokens.extend(quote!{
            inventory::submit!(crate::typeinfo::TypeInfo {
                name: #name_str,
                docs: &[#docs],
                items: &[#items],
                attributes: &[#attrs],
            });

            impl #name {
                #[doc(hidden)]
                const _TYPE_INFO_MARKER: () = ();
            }
        });
    }
}

impl TryFrom<&Variant> for GenItemInfo {
    type Error = Error;

    fn try_from(Variant{ attrs, ident, fields, discriminant }: &Variant) -> Result<Self> {
        let Fields::Unit = fields else {
            return Err(Error::new_spanned(&ident, "TypeInfo can only be derived on enums that only have unit variants"));
        };

        let None = discriminant else {
            return Err(Error::new_spanned(&ident, "TypeInfo cannot be derived on enums that have explicit discriminants"));
        };
        
        let docs: Punctuated<LitStr, Token![,]> = attrs.iter()
            .filter(|a| a.meta.path().is_ident("doc"))
            .map(doc_attr_to_string_literal)
            .collect::<Result<_>>()?;

        let attrs = attrs.iter()
            .filter(|a| !a.meta.path().is_ident("doc"))
            .map(token_to_string_literal)
            .collect();

        let name = token_to_string_literal(&ident);

        Ok(Self::EnumVariant { name, docs, attrs })
    }
}

impl TryFrom<&Field> for GenItemInfo {
    type Error = Error;

    fn try_from(Field{ attrs, vis, ident, ty, .. }: &Field) -> Result<Self> {
        let docs: Punctuated<LitStr, Token![,]> = attrs.iter()
            .filter(|a| a.meta.path().is_ident("doc"))
            .map(doc_attr_to_string_literal)
            .collect::<Result<_>>()?;

        let attrs = attrs.iter()
            .filter(|a| !a.meta.path().is_ident("doc"))
            .map(token_to_string_literal)
            .collect();

        let public = matches!(vis, Visibility::Public(_));
        let name = token_to_string_literal(&ident);
        let ty = ty.clone();

        Ok(Self::StructField { public, name, ty, docs, attrs })
    }
}

impl TryFrom<&FieldMeta> for GenItemInfo {
    type Error = Error;

    fn try_from(FieldMeta{ ident, ty, public, doc_attrs, attrs, .. }: &FieldMeta) -> Result<Self> {
        let docs = doc_attrs.iter()
            .map(doc_attr_to_string_literal)
            .collect::<Result<_>>()?;

        let name = token_to_string_literal(ident);
        let public = *public;
        let ty = ty.clone();
        let attrs = attrs.iter()
            .map(token_to_string_literal)
            .collect();

        Ok(Self::StructField { public, name, ty, docs, attrs })
    }
}

impl TryFrom<&DeriveInput> for GenTypeInfo {
    type Error = Error;

    fn try_from(DeriveInput{ attrs, vis, ident, generics: _, data }: &DeriveInput) -> Result<Self> {
        let Visibility::Public(..) = vis else {
            return Err(Error::new_spanned(&ident, "TypeInfo can only be derived on public types"));
        };

        let items: Punctuated<GenItemInfo, Token![,]> = match data {
            Data::Enum(DataEnum{ variants, .. }) => {
                variants.iter()
                    .map(<GenItemInfo as TryFrom<&Variant>>::try_from)
                    .collect::<Result<Vec<_>>>()?
                    .into_iter()
                    .filter(GenItemInfo::is_public)
                    .collect()
            },
            Data::Struct(DataStruct{ fields, .. }) => {
                let Fields::Named(FieldsNamed{ named, .. }) = fields else {
                    return Err(Error::new_spanned(&ident, "TypeInfo cannot be derived on unit or tuple structs"));
                };

                named.iter()
                    .map(<GenItemInfo as TryFrom<&Field>>::try_from)
                    .collect::<Result<Vec<_>>>()?
                    .into_iter()
                    .filter(GenItemInfo::is_public)
                    .collect()
            },
            _ => return Err(Error::new_spanned(&ident, "TypeInfo cannot be derived on unions")),
        };

        let docs: Punctuated<LitStr, Token![,]> = attrs.iter()
            .filter(|a| a.meta.path().is_ident("doc"))
            .map(doc_attr_to_string_literal)
            .collect::<Result<_>>()?;

        let name = ident.clone();
        let attrs: Punctuated<LitStr, Token![,]> = attrs.iter()
            .filter(|a| !a.meta.path().is_ident("doc"))
            .map(token_to_string_literal)
            .collect();

        Ok(Self { name, docs, items, attrs })
    }
}
