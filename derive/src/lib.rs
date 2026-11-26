//! Attribute macro support for `straight_to_json`.

use proc_macro::TokenStream;
use proc_macro_crate::{FoundCrate, crate_name};
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::parse::Parser;
use syn::{Attribute, Data, DeriveInput, Field, LitStr, Meta, Path, Token, parse_macro_input};

/// Derive Serde serialisation and a checked `InfallibleToJson` marker.
///
/// Use the re-export from `straight_to_json`; it supplies the runtime
/// traits and documents the supported representations and attributes.
#[proc_macro_attribute]
pub fn infallible_to_json(args: TokenStream, input: TokenStream) -> TokenStream {
    expand(args.into(), parse_macro_input!(input as DeriveInput))
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

fn expand(args: TokenStream2, input: DeriveInput) -> syn::Result<TokenStream2> {
    let path = library_path(args)?;
    let container = serde_options(&input.attrs, Position::Container)?;
    let mut fields = Vec::new();

    match &input.data {
        Data::Struct(data) => collect_fields(&data.fields, &mut fields)?,
        Data::Enum(data) => {
            if container.tag && !container.content {
                return Err(syn::Error::new_spanned(
                    &input.ident,
                    "internally tagged enums cannot guarantee JSON serialisation; use an \
                     externally tagged, adjacently tagged, or untagged enum",
                ));
            }
            for variant in &data.variants {
                serde_options(&variant.attrs, Position::Variant)?;
                collect_fields(&variant.fields, &mut fields)?;
            }
        }
        Data::Union(_) => {
            return Err(syn::Error::new_spanned(
                &input.ident,
                "infallible_to_json does not support unions",
            ));
        }
    }

    let name = &input.ident;
    let mut generics = input.generics.clone();
    let (_, type_generics, _) = generics.split_for_impl();
    let serialisable: syn::WherePredicate =
        syn::parse_quote!(#name #type_generics: #path::__serde::Serialize);
    let clause = generics.make_where_clause();
    clause.predicates.push(serialisable);
    for ty in fields {
        clause
            .predicates
            .push(syn::parse_quote!(#ty: #path::InfallibleToJson));
    }
    let (impl_generics, type_generics, where_clause) = generics.split_for_impl();
    let serde_path = LitStr::new(
        &quote!(#path::__serde).to_string(),
        proc_macro2::Span::call_site(),
    );
    let cfg = input
        .attrs
        .iter()
        .filter(|attr| attr.path().is_ident("cfg"));

    Ok(quote! {
        #[derive(#path::__serde::Serialize)]
        #[serde(crate = #serde_path)]
        #input

        // SAFETY: All serialised fields carry the marker and attributes that
        // could introduce fallible serialisation have been rejected. This
        // attribute generates Serialize too, preventing a separate custom impl.
        #(#cfg)*
        #[automatically_derived]
        unsafe impl #impl_generics #path::InfallibleToJson
            for #name #type_generics #where_clause {}
    })
}

fn collect_fields<'a>(fields: &'a syn::Fields, output: &mut Vec<&'a syn::Type>) -> syn::Result<()> {
    for Field { attrs, ty, .. } in fields {
        if !serde_options(attrs, Position::Field)?.skip {
            output.push(ty);
        }
    }
    Ok(())
}

fn library_path(args: TokenStream2) -> syn::Result<Path> {
    let mut path = None;
    syn::meta::parser(|meta| {
        if !meta.path.is_ident("crate") {
            return Err(meta.error("expected `crate = \"path::to::straight_to_json\"`"));
        }
        if path.is_some() {
            return Err(meta.error("duplicate crate path"));
        }
        path = Some(meta.value()?.parse::<LitStr>()?.parse::<Path>()?);
        Ok(())
    })
    .parse2(args)?;
    if let Some(path) = path {
        return Ok(path);
    }
    match crate_name("straight_to_json") {
        Ok(FoundCrate::Itself) => Ok(syn::parse_quote!(::straight_to_json)),
        // Cargo dependency aliases can be Rust keywords. Raw identifiers work
        // for ordinary aliases too, and parsing reports an error rather than
        // panicking if a future resolver returns an invalid identifier.
        Ok(FoundCrate::Name(name)) => syn::parse_str(&format!("::r#{name}")),
        Err(error) => Err(syn::Error::new(
            proc_macro2::Span::call_site(),
            format!(
                "cannot locate straight_to_json: {error}; use #[infallible_to_json(crate = \"...\")]"
            ),
        )),
    }
}

#[derive(Clone, Copy)]
enum Position {
    Container,
    Variant,
    Field,
}

#[derive(Default)]
struct SerdeOptions {
    skip: bool,
    tag: bool,
    content: bool,
}

fn serde_options(attrs: &[Attribute], position: Position) -> syn::Result<SerdeOptions> {
    let mut options = SerdeOptions::default();
    for attr in attrs {
        if attr.path().is_ident("cfg_attr")
            || (attr.path().is_ident("cfg") && !matches!(position, Position::Container))
        {
            return Err(syn::Error::new_spanned(
                attr,
                "conditional fields, variants, and cfg_attr cannot be checked by infallible_to_json; \
                 apply cfg to the whole type instead",
            ));
        }
    }
    for attr in attrs.iter().filter(|a| a.path().is_ident("serde")) {
        let items =
            attr.parse_args_with(syn::punctuated::Punctuated::<Meta, Token![,]>::parse_terminated)?;
        for item in items {
            let ident = item.path().get_ident().map(ToString::to_string);
            match ident.as_deref() {
                Some("crate") => {
                    return Err(syn::Error::new_spanned(
                        item,
                        "infallible_to_json selects the Serde implementation; remove serde(crate)",
                    ));
                }
                Some("rename") if !matches!(position, Position::Field) => {
                    check_reserved_name(&item)?;
                }
                Some("skip" | "skip_serializing") => match position {
                    Position::Field => options.skip = true,
                    _ => {
                        return Err(syn::Error::new_spanned(
                            item,
                            "skipped enum variants cannot guarantee JSON serialisation",
                        ));
                    }
                },
                Some("tag") => options.tag = true,
                Some("content") => options.content = true,
                // These change names/representation without introducing an
                // unsupported JSON value, or only affect deserialisation.
                Some(
                    "rename"
                    | "rename_all"
                    | "rename_all_fields"
                    | "transparent"
                    | "untagged"
                    | "bound"
                    | "default"
                    | "deny_unknown_fields"
                    | "expecting"
                    | "from"
                    | "try_from"
                    | "variant_identifier"
                    | "field_identifier"
                    | "skip_deserializing"
                    | "deserialize_with"
                    | "alias"
                    | "borrow"
                    | "other",
                ) => {}
                _ => {
                    return Err(syn::Error::new_spanned(
                        item,
                        "this Serde attribute cannot be checked for infallible JSON \
                         serialisation; remove it or audit the serialiser and implement \
                         InfallibleToJson manually with an unsafe impl",
                    ));
                }
            }
        }
    }
    Ok(options)
}

// Feature unification can enable serde_json's raw_value/arbitrary_precision
// protocols downstream. These struct names bypass ordinary object encoding.
// Adjacently tagged struct variants also pass their variant name to
// serialize_struct, so checking container names alone is insufficient.
fn check_reserved_name(meta: &Meta) -> syn::Result<()> {
    match meta {
        Meta::NameValue(value) => {
            if let syn::Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Str(name),
                ..
            }) = &value.value
                && name.value().starts_with("$serde_json::")
            {
                return Err(syn::Error::new_spanned(
                    name,
                    "reserved serde_json names cannot guarantee ordinary JSON serialisation",
                ));
            }
        }
        Meta::List(list) => {
            for nested in list
                .parse_args_with(syn::punctuated::Punctuated::<Meta, Token![,]>::parse_terminated)?
            {
                if nested.path().is_ident("serialize") {
                    check_reserved_name(&nested)?;
                }
            }
        }
        Meta::Path(_) => {}
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn checked(tokens: TokenStream2) -> syn::Result<TokenStream2> {
        expand(quote!(crate = "::straight_to_json"), syn::parse2(tokens)?)
    }

    #[test]
    fn rejects_fallible_attributes() {
        for attribute in [
            quote!(#[serde(serialize_with = "custom")]),
            quote!(#[serde(with = "custom")]),
            quote!(#[serde(flatten)]),
            quote!(#[serde(skip_serializing_if = "custom")]),
            quote!(#[serde(getter = "custom")]),
            quote!(#[serde(future_attribute)]),
        ] {
            let error = checked(quote!(struct Record { #attribute value: u32 }))
                .unwrap_err()
                .to_string();
            assert!(error.contains("cannot be checked"), "{error}");
        }
        for attribute in [
            quote!(#[serde(into = "Other")]),
            quote!(#[serde(remote = "Other")]),
        ] {
            assert!(checked(quote!(#attribute struct Record(u32);)).is_err());
        }
    }

    #[test]
    fn rejects_fallible_enum_representations() {
        let internal = checked(quote!(
            #[serde(tag = "kind")]
            enum Event {
                Number(u32),
            }
        ))
        .unwrap_err();
        assert!(internal.to_string().contains("internally tagged"));
        for attribute in [quote!(#[serde(skip)]), quote!(#[serde(skip_serializing)])] {
            let error = checked(quote!(enum Event { #attribute Hidden, Visible })).unwrap_err();
            assert!(error.to_string().contains("skipped enum variants"));
        }
    }

    #[test]
    fn rejects_reserved_protocol_names() {
        for name in [
            "$serde_json::private::RawValue",
            "$serde_json::private::Number",
        ] {
            for attribute in [
                quote!(#[serde(rename = #name)]),
                quote!(#[serde(rename(serialize = #name, deserialize = "Ordinary"))]),
            ] {
                let error =
                    checked(quote!(#attribute struct Record { value: String })).unwrap_err();
                assert!(error.to_string().contains("reserved serde_json"));
                let error = checked(quote!(
                    #[serde(tag = "kind", content = "data")]
                    enum Event {
                        #attribute
                        Record { value: String },
                    }
                ))
                .unwrap_err();
                assert!(error.to_string().contains("reserved serde_json"));
            }
        }
    }

    #[test]
    fn rejects_unions_and_invalid_crate_options() {
        assert!(checked(quote!(union Data { value: u32 })).is_err());
        let input = syn::parse_quote!(
            struct Record;
        );
        assert!(
            expand(quote!(unknown = "path"), input)
                .unwrap_err()
                .to_string()
                .contains("expected `crate")
        );
        let input = syn::parse_quote!(
            struct Record;
        );
        assert!(
            expand(quote!(crate = "first", crate = "second"), input)
                .unwrap_err()
                .to_string()
                .contains("duplicate")
        );
    }

    #[test]
    fn rejects_serde_path_overrides_and_conditional_attributes() {
        assert!(
            checked(quote!(
                #[serde(crate = "other")]
                struct Record;
            ))
            .unwrap_err()
            .to_string()
            .contains("selects the Serde implementation")
        );
        for tokens in [
            quote!(
                #[cfg_attr(feature = "custom", serde(into = "Other"))]
                struct Record;
            ),
            quote!(
                struct Record {
                    #[cfg(feature = "extra")]
                    value: u32,
                }
            ),
            quote!(
                enum Event {
                    #[cfg(feature = "extra")]
                    Value(u32),
                }
            ),
        ] {
            assert!(
                checked(tokens)
                    .unwrap_err()
                    .to_string()
                    .contains("cannot be checked")
            );
        }
    }
}
