// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use proc_macro::TokenStream;
use quote::quote;
use syn::{Attribute, Data, DeriveInput, Expr, Fields, parse_macro_input};

fn attr_arg(attrs: &[Attribute], name: &str) -> Option<Expr> {
    attrs
        .iter()
        .find(|attr| attr.path().is_ident(name))
        .map(|attr| attr.parse_args().unwrap())
}

fn byte_size(attrs: &[Attribute]) -> Option<Expr> {
    attr_arg(attrs, "byte_size")
}

pub fn expand(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let Data::Struct(data) = &input.data else {
        panic!("derive(ByteRepr) is only supported on structs, `{name}` is not one");
    };
    let fields = match &data.fields {
        Fields::Named(fields) => fields.named.iter().collect(),
        Fields::Unit => Vec::new(),
        Fields::Unnamed(_) => {
            panic!("derive(ByteRepr) is not supported on tuple structs, `{name}` is one")
        }
    };

    let size = byte_size(&input.attrs)
        .unwrap_or_else(|| panic!("struct `{name}` has no #[byte_size(...)]"));
    // Only over-aligned structs give their alignment.
    let align = attr_arg(&input.attrs, "byte_align").map(|align| {
        quote! {
            fn byte_align() -> usize {
                #align
            }
        }
    });

    // The bytes of each field are at its offset, and span the byte size of
    // its type, unless given by its byte_size attribute.
    let ranges: Vec<_> = fields
        .iter()
        .map(|field| {
            let ty = &field.ty;
            let offset = crate::record::offset(name, field);
            let size = byte_size(&field.attrs)
                .map(|size| quote! { #size })
                .unwrap_or_else(|| quote! { <#ty as ::libcc2rs::ByteRepr>::byte_size() });
            quote! { (#offset)..(#offset) + #size }
        })
        .collect();
    let idents: Vec<_> = fields.iter().map(|field| &field.ident).collect();
    let types: Vec<_> = fields.iter().map(|field| &field.ty).collect();

    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    quote! {
        impl #impl_generics ::libcc2rs::ByteRepr for #name #ty_generics #where_clause {
            #[inline]
            fn byte_size() -> usize {
                #size
            }

            #align

            #[allow(unused_variables)]
            fn to_bytes(&self, buf: &mut [u8]) {
                #(::libcc2rs::ByteRepr::to_bytes(&self.#idents, &mut buf[#ranges]);)*
            }

            #[allow(unused_variables)]
            fn from_bytes(buf: &[u8]) -> Self {
                Self {
                    #(#idents: <#types as ::libcc2rs::ByteRepr>::from_bytes(&buf[#ranges]),)*
                }
            }

            // Keeps the lengths of the arrays in the fields, which the bytes
            // of rows don't give.
            #[allow(unused_variables)]
            fn assign_bytes(&mut self, buf: &[u8]) {
                #(::libcc2rs::ByteRepr::assign_bytes(&mut self.#idents, &buf[#ranges]);)*
            }
        }
    }
    .into()
}

pub fn expand_unsafe(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    quote! {
        impl #impl_generics ::libcc2rs::ByteRepr for #name #ty_generics #where_clause {}
    }
    .into()
}
