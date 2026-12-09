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
    let is_true = |fact: &str| input.attrs.iter().any(|attr| attr.path().is_ident(fact));
    let bool_constant = |fact: &str| {
        if is_true(fact) {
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
    let max_size = quote! {
        <#size_type>::MAX / (::std::mem::size_of::<#value_type>().max(1) as #size_type)
    };
    if unsafe_model {
        let propagate_copy = if is_true("propagate_on_container_copy_assignment") {
            quote!(unsafe { <Self as ::libcc2rs::CopyAssignableUnsafe>::copy_assign(this.as_ptr(), src); })
        } else {
            quote!(let _ = (this, src);)
        };
        let propagate_move = if is_true("propagate_on_container_move_assignment") {
            quote!(unsafe { <Self as ::libcc2rs::MoveAssignableUnsafe>::move_assign(this.as_ptr(), src); })
        } else {
            quote!(let _ = (this, src);)
        };
        let propagate_swap = if is_true("propagate_on_container_swap") {
            quote!(unsafe { <Self as ::libcc2rs::SwappableUnsafe>::swap(this, other) })
        } else {
            quote!(let _ = (this, other);)
        };
        quote! {
            impl #impl_generics ::libcc2rs::Cpp17AllocatorUnsafe for #name #ty_generics #where_clause {
                #types

                unsafe fn allocate(
                    this: ::libcc2rs::LvalueRefUnsafe<Self>,
                    n: #size_type,
                ) -> ::libcc2rs::PointerUnsafe<#value_type> {
                    unsafe { ::libcc2rs::PointerUnsafe::bind(#name::allocate(this.as_ptr(), n)) }
                }

                unsafe fn deallocate(
                    this: ::libcc2rs::LvalueRefUnsafe<Self>,
                    p: ::libcc2rs::PointerUnsafe<#value_type>,
                    n: #size_type,
                ) {
                    unsafe { #name::deallocate(this.as_ptr(), p.as_ptr(), n) }
                }

                unsafe fn max_size(
                    _this: ::libcc2rs::LvalueRefUnsafe<::libcc2rs::Const<Self>>,
                ) -> #size_type {
                    #max_size
                }

                unsafe fn propagate_on_container_copy_assignment(
                    this: ::libcc2rs::LvalueRefUnsafe<Self>,
                    src: ::libcc2rs::LvalueRefUnsafe<::libcc2rs::Const<Self>>,
                ) {
                    #propagate_copy
                }

                unsafe fn propagate_on_container_move_assignment(
                    this: ::libcc2rs::LvalueRefUnsafe<Self>,
                    src: ::libcc2rs::RvalueRefUnsafe<Self>,
                ) {
                    #propagate_move
                }

                unsafe fn propagate_on_container_swap(
                    this: ::libcc2rs::LvalueRefUnsafe<Self>,
                    other: ::libcc2rs::LvalueRefUnsafe<Self>,
                ) {
                    #propagate_swap
                }
            }
        }
    } else {
        let propagate_copy = if is_true("propagate_on_container_copy_assignment") {
            quote!(<Self as ::libcc2rs::CopyAssignable>::copy_assign(this.as_pointer(), src);)
        } else {
            quote!(let _ = (this, src);)
        };
        let propagate_move = if is_true("propagate_on_container_move_assignment") {
            quote!(<Self as ::libcc2rs::MoveAssignable>::move_assign(this.as_pointer(), src);)
        } else {
            quote!(let _ = (this, src);)
        };
        let propagate_swap = if is_true("propagate_on_container_swap") {
            quote!(<Self as ::libcc2rs::Swappable>::swap(this, other))
        } else {
            quote!(let _ = (this, other);)
        };
        quote! {
            impl #impl_generics ::libcc2rs::Cpp17Allocator for #name #ty_generics #where_clause {
                #types

                fn allocate(
                    this: ::libcc2rs::LvalueRef<Self>,
                    n: #size_type,
                ) -> ::libcc2rs::Pointer<#value_type> {
                    ::libcc2rs::Pointer::bind(#name::allocate(this.as_pointer(), n))
                }

                fn deallocate(
                    this: ::libcc2rs::LvalueRef<Self>,
                    p: ::libcc2rs::Pointer<#value_type>,
                    n: #size_type,
                ) {
                    #name::deallocate(this.as_pointer(), p.as_pointer(), n)
                }

                fn max_size(_this: ::libcc2rs::LvalueRef<::libcc2rs::Const<Self>>) -> #size_type {
                    #max_size
                }

                fn propagate_on_container_copy_assignment(
                    this: ::libcc2rs::LvalueRef<Self>,
                    src: ::libcc2rs::LvalueRef<::libcc2rs::Const<Self>>,
                ) {
                    #propagate_copy
                }

                fn propagate_on_container_move_assignment(
                    this: ::libcc2rs::LvalueRef<Self>,
                    src: ::libcc2rs::RvalueRef<Self>,
                ) {
                    #propagate_move
                }

                fn propagate_on_container_swap(
                    this: ::libcc2rs::LvalueRef<Self>,
                    other: ::libcc2rs::LvalueRef<Self>,
                ) {
                    #propagate_swap
                }
            }
        }
    }
    .into()
}
