//! `#[derive(Record)]` for Lumen: describes a struct's fields as the columns of a
//! table, so output formats can write any such struct as a row.
//!
//! ```ignore
//! #[derive(Record)]
//! struct Hit<'a> {
//!     path: &'a str,
//!     #[record(rename = "heading")]
//!     title: &'a str,
//!     #[record(skip)]
//!     internal: u32,
//! }
//! ```
//!
//! The generated code names the trait as `::lumen_core::Record`, so it works in any
//! crate that depends on `lumen-core`, and in `lumen-core` itself.
use proc_macro::TokenStream;
use quote::{quote, quote_spanned};
use syn::{Data, DeriveInput, Fields, LitStr, parse_macro_input};

#[proc_macro_derive(Record, attributes(record))]
pub fn derive_record(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand(&input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// One field that becomes a column: the field's name, and the column's.
struct Column {
    field: syn::Ident,
    name: String,
}

fn expand(input: &DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let columns = columns(input)?;
    let name = &input.ident;
    let headings = columns.iter().map(|column| &column.name);
    // Each value is made with the field's span, so that a field whose type can't be
    // shown is the one the compiler points at.
    let values = columns.iter().map(|column| {
        let field = &column.field;
        quote_spanned!(field.span()=> ::std::string::ToString::to_string(&self.#field))
    });
    let (impl_generics, type_generics, where_clause) = input.generics.split_for_impl();
    Ok(quote! {
        impl #impl_generics ::lumen_core::Record for #name #type_generics #where_clause {
            const COLUMNS: &'static [&'static str] = &[#(#headings),*];

            fn values(&self) -> ::std::vec::Vec<::std::string::String> {
                ::std::vec![#(#values),*]
            }
        }
    })
}

/// The struct's columns, in field order, checking every `#[record(...)]` option.
fn columns(input: &DeriveInput) -> syn::Result<Vec<Column>> {
    let Data::Struct(data) = &input.data else {
        return Err(syn::Error::new_spanned(
            &input.ident,
            "Record can only be derived for structs",
        ));
    };
    let Fields::Named(fields) = &data.fields else {
        return Err(syn::Error::new_spanned(
            &input.ident,
            "Record needs a struct with named fields",
        ));
    };
    let mut columns: Vec<Column> = Vec::new();
    for field in &fields.named {
        let ident = field.ident.clone().expect("named fields have names");
        let mut name = ident.to_string();
        let mut skip = false;
        for attribute in field.attrs.iter().filter(|a| a.path().is_ident("record")) {
            attribute.parse_nested_meta(|meta| {
                if meta.path.is_ident("skip") {
                    skip = true;
                    Ok(())
                } else if meta.path.is_ident("rename") {
                    let value: LitStr = meta.value()?.parse()?;
                    if value.value().is_empty() {
                        return Err(syn::Error::new_spanned(value, "a column needs a name"));
                    }
                    name = value.value();
                    Ok(())
                } else {
                    Err(meta.error("unknown record option; expected `skip` or `rename`"))
                }
            })?;
        }
        if skip {
            continue;
        }
        if columns.iter().any(|column| column.name == name) {
            return Err(syn::Error::new_spanned(
                &ident,
                format!("two columns are called {name:?}"),
            ));
        }
        columns.push(Column { field: ident, name });
    }
    if columns.is_empty() {
        return Err(syn::Error::new_spanned(
            &input.ident,
            "a Record needs at least one column",
        ));
    }
    Ok(columns)
}
