// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use proc_macro::TokenStream;
use quote::quote;
use syn::{DeriveInput, parse_macro_input};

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
            .any(|attr| attr.path().is_ident("is_copy_constructible")),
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
