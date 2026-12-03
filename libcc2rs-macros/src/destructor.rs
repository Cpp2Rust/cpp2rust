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
        for (field, member) in data.fields.iter().zip(data.fields.members()) {
            if field.attrs.iter().any(|a| a.path().is_ident("destroy")) {
                destroyed.push(member);
            }
        }
    }
    destroyed.reverse();
    // With no field to destroy, the destructor does nothing.
    let trivial = destroyed.is_empty().then(|| {
        let tr = if is_unsafe {
            quote!(::libcc2rs::TriviallyDestructibleUnsafe)
        } else {
            quote!(::libcc2rs::TriviallyDestructible)
        };
        quote!(impl #impl_generics #tr for #name #ty_generics #where_clause {})
    });
    let destroy = if is_unsafe {
        quote! {
            impl #impl_generics ::libcc2rs::DestructibleUnsafe for #name #ty_generics #where_clause {
                unsafe fn destroy(this: *mut Self) {
                    #(unsafe { ::libcc2rs::DestructibleUnsafe::destroy(&raw mut (*this).#destroyed) };)*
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
                fn destroy(#this: ::libcc2rs::Ptr<Self>) {
                    #(::libcc2rs::Destructible::destroy(::libcc2rs::field_ptr!(this, #destroyed));)*
                }
            }
        }
    };
    quote!(#destroy #trivial).into()
}
