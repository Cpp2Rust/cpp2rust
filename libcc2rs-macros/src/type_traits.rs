// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use proc_macro::TokenStream;
use quote::quote;
use syn::punctuated::Punctuated;
use syn::{Attribute, DeriveInput, Ident, Path, Token, Type, parse_macro_input};

const COPY_CONSTRUCTIBLE_DERIVES: [&str; 4] = [
    "CopyConstructible",
    "Copyable",
    "Trivial",
    "TriviallyCopyable",
];

fn derives_copy_constructible(attr: &Attribute) -> bool {
    attr.path().is_ident("derive")
        && attr
            .parse_args_with(Punctuated::<Path, Token![,]>::parse_terminated)
            .unwrap()
            .iter()
            .any(|derive| {
                let name = derive.segments.last().unwrap().ident.to_string();
                let name = name.strip_suffix("Unsafe").unwrap_or(&name);
                COPY_CONSTRUCTIBLE_DERIVES.contains(&name)
            })
}

fn is_copy_constructor(attr: &Attribute, name: &Ident) -> bool {
    if !attr.path().is_ident("constructor") {
        return false;
    }
    let args = attr
        .parse_args_with(Punctuated::<Type, Token![,]>::parse_terminated)
        .unwrap();
    let params: Vec<String> = args
        .iter()
        .skip(1)
        .map(|param| quote!(#param).to_string().replace(' ', ""))
        .collect();
    params == [format!("LvalueRef<Const<{name}>>")]
}

pub fn expand(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    let bool_constant = |value: bool| {
        if value {
            quote!(::libcc2rs::TrueType)
        } else {
            quote!(::libcc2rs::FalseType)
        }
    };
    let nothrow_move = bool_constant(
        input
            .attrs
            .iter()
            .any(|attr| attr.path().is_ident("is_nothrow_move_constructible")),
    );
    let three_way = bool_constant(
        input
            .attrs
            .iter()
            .any(|attr| attr.path().is_ident("is_three_way_comparable")),
    );
    let copy = bool_constant(
        input
            .attrs
            .iter()
            .any(|attr| derives_copy_constructible(attr) || is_copy_constructor(attr, name)),
    );
    quote! {
        impl #impl_generics ::libcc2rs::IsNothrowMoveConstructible for #name #ty_generics #where_clause {
            type Type = #nothrow_move;
        }

        impl #impl_generics ::libcc2rs::IsCopyConstructible for #name #ty_generics #where_clause {
            type Type = #copy;
        }

        impl #impl_generics ::libcc2rs::IsThreeWayComparable for #name #ty_generics #where_clause {
            type Type = #three_way;
        }

        impl #impl_generics ::libcc2rs::Decay for #name #ty_generics #where_clause {
            type Type = Self;
        }
    }
    .into()
}
