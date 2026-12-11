//! The derive macro for Chapter 25's Exercise 6.
use proc_macro::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Fields, parse_macro_input};

/// `#[derive(Getters)]` gives each named field a method of the same name that returns
/// a reference to it.
#[proc_macro_derive(Getters)]
pub fn derive_getters(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let fields = match &input.data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(fields) => &fields.named,
            _ => {
                return syn::Error::new_spanned(name, "Getters needs named fields")
                    .to_compile_error()
                    .into();
            }
        },
        _ => {
            return syn::Error::new_spanned(name, "Getters can only be derived for structs")
                .to_compile_error()
                .into();
        }
    };
    let getters = fields.iter().map(|field| {
        let field_name = field.ident.as_ref().expect("named fields have names");
        let ty = &field.ty;
        quote! {
            pub fn #field_name(&self) -> &#ty {
                &self.#field_name
            }
        }
    });
    let (impl_generics, type_generics, where_clause) = input.generics.split_for_impl();
    quote! {
        impl #impl_generics #name #type_generics #where_clause {
            #(#getters)*
        }
    }
    .into()
}
