// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{DeriveInput, LitBool, parse_macro_input};

pub fn expand(input: TokenStream, trait_name: &str, attribute: &str) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    let value = input
        .attrs
        .iter()
        .find(|attr| attr.path().is_ident(attribute))
        .is_none_or(|attr| attr.parse_args::<LitBool>().unwrap().value);
    let trait_ident = format_ident!("{trait_name}");
    let bool_constant = if value {
        quote!(::libcc2rs::TrueType)
    } else {
        quote!(::libcc2rs::FalseType)
    };
    quote! {
        impl #impl_generics ::libcc2rs::#trait_ident for #name #ty_generics #where_clause {
            type Type = #bool_constant;
        }
    }
    .into()
}
