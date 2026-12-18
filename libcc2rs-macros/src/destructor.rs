// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use proc_macro::TokenStream;
use quote::quote;
use syn::{DeriveInput, parse_macro_input};

pub fn expand(input: TokenStream, is_unsafe: bool) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    let mut destroyed = Vec::new();
    if let syn::Data::Struct(data) = &input.data {
        destroyed.extend(data.fields.members());
    }
    destroyed.reverse();
    let destroy = if is_unsafe {
        quote! {
            impl #impl_generics ::libcc2rs::DestructibleUnsafe for #name #ty_generics #where_clause {
                unsafe fn destroy(this: ::libcc2rs::LvalueRefUnsafe<Self>) {
                    #(unsafe { ::libcc2rs::DestructibleUnsafe::destroy(::libcc2rs::ReferenceBinding::bind_lvalue(&raw mut (*this.as_ptr()).#destroyed)) };)*
                }
            }
        }
    } else {
        let this = if destroyed.is_empty() {
            quote!(_)
        } else {
            quote!(this)
        };
        quote! {
            impl #impl_generics ::libcc2rs::Destructible for #name #ty_generics #where_clause {
                fn destroy(#this: ::libcc2rs::LvalueRef<Self>) {
                    #(::libcc2rs::Destructible::destroy(::libcc2rs::ReferenceBinding::bind_lvalue(::libcc2rs::field_ptr!(this.as_pointer(), #destroyed)));)*
                }
            }
        }
    };
    destroy.into()
}

pub fn expand_trivially_destructible(input: TokenStream, is_unsafe: bool) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    let tr = if is_unsafe {
        quote!(::libcc2rs::TriviallyDestructibleUnsafe)
    } else {
        quote!(::libcc2rs::TriviallyDestructible)
    };
    quote!(impl #impl_generics #tr for #name #ty_generics #where_clause {}).into()
}
