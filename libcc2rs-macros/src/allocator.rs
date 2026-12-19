// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use proc_macro::TokenStream;
use quote::quote;
use syn::{Attribute, DeriveInput, Type, parse_macro_input, parse_quote};

fn member_type(attrs: &[Attribute], name: &str) -> Option<Type> {
    attrs
        .iter()
        .find(|attr| attr.path().is_ident(name))
        .map(|attr| attr.parse_args().unwrap())
}

pub fn expand(input: TokenStream, unsafe_model: bool) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    let value_type =
        member_type(&input.attrs, "value_type").expect("Cpp17Allocator needs #[value_type(T)]");
    let size_type = member_type(&input.attrs, "size_type").unwrap_or(parse_quote!(usize));
    let difference_type =
        member_type(&input.attrs, "difference_type").unwrap_or(parse_quote!(isize));
    let bool_constant = |fact: &str| {
        if input.attrs.iter().any(|attr| attr.path().is_ident(fact)) {
            quote!(::libcc2rs::TrueType)
        } else {
            quote!(::libcc2rs::FalseType)
        }
    };
    let copy_assignment = bool_constant("propagate_on_container_copy_assignment");
    let move_assignment = bool_constant("propagate_on_container_move_assignment");
    let swap = bool_constant("propagate_on_container_swap");
    let always_equal = bool_constant("is_always_equal");
    let types = quote! {
        type ValueType = #value_type;
        type SizeType = #size_type;
        type DifferenceType = #difference_type;
        type PropagateOnContainerCopyAssignment = #copy_assignment;
        type PropagateOnContainerMoveAssignment = #move_assignment;
        type PropagateOnContainerSwap = #swap;
        type IsAlwaysEqual = #always_equal;
    };
    let mut destroy_generics = input.generics.clone();
    destroy_generics.params.push(parse_quote!(__C));
    let mut construct_generics = destroy_generics.clone();
    construct_generics.params.push(parse_quote!(__Args));
    let (destroy_generics, _, _) = destroy_generics.split_for_impl();
    let (construct_generics, _, _) = construct_generics.split_for_impl();
    // TODO: TrueType for the construct and destroy members of the class.
    let members = quote! {
        impl #construct_generics ::libcc2rs::HasConstruct<__C, __Args> for #name #ty_generics #where_clause {
            type Type = ::libcc2rs::FalseType;
        }

        impl #destroy_generics ::libcc2rs::HasDestroy<__C> for #name #ty_generics #where_clause {
            type Type = ::libcc2rs::FalseType;
        }
    };
    if unsafe_model {
        quote! {
            #members

            impl #impl_generics ::libcc2rs::Cpp17AllocatorUnsafe for #name #ty_generics #where_clause {
                #types

                unsafe fn allocate(
                    this: ::libcc2rs::LvalueRefUnsafe<Self>,
                    n: #size_type,
                ) -> *mut #value_type {
                    unsafe { #name::allocate(this, n) }
                }

                unsafe fn deallocate(
                    this: ::libcc2rs::LvalueRefUnsafe<Self>,
                    p: *mut #value_type,
                    n: #size_type,
                ) {
                    unsafe { #name::deallocate(this, p, n) }
                }
            }
        }
    } else {
        quote! {
            #members

            impl #impl_generics ::libcc2rs::Cpp17Allocator for #name #ty_generics #where_clause {
                #types

                fn allocate(
                    this: ::libcc2rs::LvalueRef<Self>,
                    n: #size_type,
                ) -> ::libcc2rs::Ptr<#value_type> {
                    #name::allocate(this, n)
                }

                fn deallocate(
                    this: ::libcc2rs::LvalueRef<Self>,
                    p: ::libcc2rs::Ptr<#value_type>,
                    n: #size_type,
                ) {
                    #name::deallocate(this, p, n)
                }
            }
        }
    }
    .into()
}
