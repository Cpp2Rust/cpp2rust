// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{DeriveInput, parse_macro_input};

const TYPE_TRAITS: [(&str, &str); 2] = [
    (
        "IsNothrowMoveConstructible",
        "is_nothrow_move_constructible",
    ),
    ("IsCopyConstructible", "is_copy_constructible"),
];

pub fn expand(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    let impls = TYPE_TRAITS.iter().map(|(trait_name, attribute)| {
        let trait_ident = format_ident!("{trait_name}");
        let bool_constant = if input
            .attrs
            .iter()
            .any(|attr| attr.path().is_ident(attribute))
        {
            quote!(::libcc2rs::TrueType)
        } else {
            quote!(::libcc2rs::FalseType)
        };
        quote! {
            impl #impl_generics ::libcc2rs::#trait_ident for #name #ty_generics #where_clause {
                type Type = #bool_constant;
            }
        }
    });
    quote!(#(#impls)*).into()
}
