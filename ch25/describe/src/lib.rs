//! Procedural macros for Chapter 25: a derive, an attribute and a function-like macro.
//! A procedural macro is a function the compiler calls while compiling: it takes
//! tokens and returns tokens.
use proc_macro::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Fields, ItemFn, LitStr, ReturnType, parse_macro_input};

/// `#[derive(Describe)]` gives a struct with named fields a constant, `FIELDS`, listing
/// each field's name and type, and a method, `describe`, that shows every field's
/// value. A field marked `#[describe(skip)]` is left out of both.
#[proc_macro_derive(Describe, attributes(describe))]
pub fn derive_describe(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match describe(&input) {
        Ok(tokens) => tokens.into(),
        Err(error) => error.to_compile_error().into(),
    }
}

fn describe(input: &DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let name = &input.ident;
    let Data::Struct(data) = &input.data else {
        return Err(syn::Error::new_spanned(
            name,
            "Describe can only be derived for structs",
        ));
    };
    let Fields::Named(fields) = &data.fields else {
        return Err(syn::Error::new_spanned(
            name,
            "Describe needs a struct with named fields",
        ));
    };

    let mut names = Vec::new();
    let mut types = Vec::new();
    for field in &fields.named {
        if skipped(field)? {
            continue;
        }
        names.push(field.ident.clone().expect("named fields have names"));
        types.push(&field.ty);
    }
    let labels: Vec<String> = names.iter().map(ToString::to_string).collect();
    let type_names: Vec<String> = types
        .iter()
        .map(|ty| tidy(&quote!(#ty).to_string()))
        .collect();

    // The generics are split three ways, so the impl works for generic structs too.
    let (impl_generics, type_generics, where_clause) = input.generics.split_for_impl();
    Ok(quote! {
        impl #impl_generics #name #type_generics #where_clause {
            /// Each described field's name and type, in order.
            pub const FIELDS: &'static [(&'static str, &'static str)] =
                &[#( (#labels, #type_names) ),*];

            /// Each described field's name and value, as `name: value` lines.
            pub fn describe(&self) -> ::std::string::String {
                let mut out = ::std::string::String::new();
                #(
                    out.push_str(&::std::format!("{}: {:?}\n", #labels, self.#names));
                )*
                out
            }
        }
    })
}

/// Tokens printed by `quote` have spaces between them all, as in `Vec < & 'static str >`.
/// This keeps only the spaces between two words: `Vec<&'static str>`.
fn tidy(text: &str) -> String {
    let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    for (i, &c) in chars.iter().enumerate() {
        let before = i.checked_sub(1).map(|j| chars[j]);
        if c != ' ' || (word(before) && word(chars.get(i + 1).copied())) {
            out.push(c);
        }
    }
    out
}

/// Whether a field has `#[describe(skip)]`. Any other option is an error.
fn skipped(field: &syn::Field) -> syn::Result<bool> {
    let mut skip = false;
    for attribute in &field.attrs {
        if !attribute.path().is_ident("describe") {
            continue;
        }
        attribute.parse_nested_meta(|meta| {
            if meta.path.is_ident("skip") {
                skip = true;
                Ok(())
            } else {
                Err(meta.error("unknown describe option; expected `skip`"))
            }
        })?;
    }
    Ok(skip)
}

/// `#[logged]` makes a function print its name when it's called, and its result when
/// it returns.
#[proc_macro_attribute]
pub fn logged(attribute: TokenStream, item: TokenStream) -> TokenStream {
    if !attribute.is_empty() {
        let attribute = proc_macro2::TokenStream::from(attribute);
        return syn::Error::new_spanned(attribute, "#[logged] takes no arguments")
            .to_compile_error()
            .into();
    }
    let function = parse_macro_input!(item as ItemFn);
    let ItemFn {
        attrs,
        vis,
        sig,
        block,
    } = function;
    let name = sig.ident.to_string();
    let output = match &sig.output {
        ReturnType::Default => quote!(()),
        ReturnType::Type(_, ty) => quote!(#ty),
    };
    // The original body runs in a closure that's called at once, so a `return` inside
    // it still gives back the value to be logged.
    quote! {
        #(#attrs)*
        #vis #sig {
            ::std::println!("-> {}", #name);
            let result = (move || -> #output #block)();
            ::std::println!("<- {} returned {:?}", #name, result);
            result
        }
    }
    .into()
}

/// `hex!("ff 00 a1")` is the byte array `[0xff, 0x00, 0xa1]`, worked out while
/// compiling. Spaces are ignored; anything else that isn't a pair of hex digits is a
/// compile error.
#[proc_macro]
pub fn hex(input: TokenStream) -> TokenStream {
    let literal = parse_macro_input!(input as LitStr);
    let digits: Vec<char> = literal
        .value()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    if let Some(bad) = digits.iter().find(|c| !c.is_ascii_hexdigit()) {
        let message = format!("{bad:?} is not a hex digit");
        return syn::Error::new(literal.span(), message)
            .to_compile_error()
            .into();
    }
    if !digits.len().is_multiple_of(2) {
        return syn::Error::new(literal.span(), "hex digits must come in pairs")
            .to_compile_error()
            .into();
    }
    let bytes = digits.chunks(2).map(|pair| {
        let text: String = pair.iter().collect();
        u8::from_str_radix(&text, 16).expect("checked above")
    });
    quote!([#(#bytes),*]).into()
}
