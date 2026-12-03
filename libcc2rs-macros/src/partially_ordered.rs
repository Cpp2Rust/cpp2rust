// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use proc_macro::TokenStream;
use quote::quote;
use syn::{DeriveInput, parse_macro_input};

pub fn expand(input: TokenStream, is_unsafe: bool) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    let three_way: syn::Path = input
        .attrs
        .iter()
        .find(|attr| attr.path().is_ident("three_way"))
        .expect("three_way(path) names the operator<=> of the type")
        .parse_args()
        .expect("three_way(path)");
    let relations = [
        (quote!(greater), quote!(is_gt)),
        (quote!(less_equal), quote!(is_lteq)),
        (quote!(greater_equal), quote!(is_gteq)),
    ];
    if is_unsafe {
        let methods = relations.iter().map(|(method, relation)| {
            quote! {
                unsafe fn #method(this: *const Self, rhs: *const Self) -> bool {
                    ::libcc2rs::#relation(unsafe { #three_way(this, rhs) })
                }
            }
        });
        return quote! {
            impl #impl_generics ::libcc2rs::PartiallyOrderedWithUnsafe for #name #ty_generics #where_clause {
                unsafe fn less(this: *const Self, rhs: *const Self) -> bool {
                    unsafe { <Self as ::libcc2rs::LessThanComparableUnsafe>::less(this, rhs) }
                }
                #(#methods)*
            }
        }
        .into();
    }
    let methods = relations.iter().map(|(method, relation)| {
        quote! {
            fn #method(this: ::libcc2rs::Ptr<Self>, rhs: ::libcc2rs::Ptr<Self>) -> bool {
                ::libcc2rs::#relation(#three_way(this, rhs))
            }
        }
    });
    quote! {
        impl #impl_generics ::libcc2rs::PartiallyOrderedWith for #name #ty_generics #where_clause {
            fn less(this: ::libcc2rs::Ptr<Self>, rhs: ::libcc2rs::Ptr<Self>) -> bool {
                <Self as ::libcc2rs::LessThanComparable>::less(this, rhs)
            }
            #(#methods)*
        }
    }
    .into()
}
