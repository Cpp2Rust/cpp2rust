// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::{format_ident, quote};
use syn::{DeriveInput, parse_macro_input};

pub fn expand(input: TokenStream, op: &str, is_assign: bool, is_unsafe: bool) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    impl_trait(&input, op, is_assign, is_unsafe).into()
}

pub fn expand_copyable(input: TokenStream, is_unsafe: bool) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let impls = [
        ("copy", false),
        ("move", false),
        ("copy", true),
        ("move", true),
    ]
    .map(|(op, is_assign)| impl_trait(&input, op, is_assign, is_unsafe));
    let swap = impl_swap(&input, is_unsafe);
    quote!(#(#impls)* #swap).into()
}

pub fn expand_movable(input: TokenStream, is_unsafe: bool) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let impls = [("move", false), ("move", true)]
        .map(|(op, is_assign)| impl_trait(&input, op, is_assign, is_unsafe));
    let swap = impl_swap(&input, is_unsafe);
    quote!(#(#impls)* #swap).into()
}

pub fn expand_swappable(input: TokenStream, is_unsafe: bool) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    impl_swap(&input, is_unsafe).into()
}

fn impl_swap(input: &DeriveInput, is_unsafe: bool) -> TokenStream2 {
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    if is_unsafe {
        quote! {
            impl #impl_generics ::libcc2rs::SwappableUnsafe for #name #ty_generics #where_clause {
                unsafe fn swap(&mut self, other: *mut Self) {
                    let mut tmp = ::std::mem::MaybeUninit::<Self>::uninit();
                    unsafe {
                        ::libcc2rs::MoveConstructibleUnsafe::move_constructor(
                            &mut *tmp.as_mut_ptr(),
                            self,
                        );
                        ::libcc2rs::MoveAssignableUnsafe::move_assign(self, other);
                        ::libcc2rs::MoveAssignableUnsafe::move_assign(&mut *other, tmp.as_mut_ptr());
                        <Self as ::libcc2rs::DestructibleUnsafe>::destroy(&mut *tmp.as_mut_ptr());
                    }
                }
            }
        }
    } else {
        quote! {
            impl #impl_generics ::libcc2rs::Swappable for #name #ty_generics #where_clause {
                fn swap(this: &::libcc2rs::Ptr<Self>, other: ::libcc2rs::Ptr<Self>) {
                    let tmp: ::libcc2rs::Value<Self> = ::std::rc::Rc::new(::std::cell::RefCell::new(
                        <Self as ::libcc2rs::ZeroInitialization>::zero_init(),
                    ));
                    let tmp = ::libcc2rs::AsPointer::<Self>::as_pointer(&tmp);
                    ::libcc2rs::MoveConstructible::move_constructor(&tmp, this.clone());
                    ::libcc2rs::MoveAssignable::move_assign(this, other.clone());
                    ::libcc2rs::MoveAssignable::move_assign(&other, tmp.clone());
                    <Self as ::libcc2rs::Destructible>::destroy(&tmp);
                }
            }
        }
    }
}

fn impl_trait(input: &DeriveInput, op: &str, is_assign: bool, is_unsafe: bool) -> TokenStream2 {
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    let is_move = op == "move";
    let trait_name = format_ident!(
        "{}{}{}",
        if is_move { "Move" } else { "Copy" },
        if is_assign {
            "Assignable"
        } else {
            "Constructible"
        },
        if is_unsafe { "Unsafe" } else { "" }
    );
    let method = if is_assign {
        format_ident!("{}_assign", op)
    } else {
        format_ident!("{}_constructor", op)
    };
    if is_unsafe {
        let src_ty = if is_move {
            quote!(*mut Self)
        } else {
            quote!(*const Self)
        };
        let body = if is_assign {
            quote! {
                unsafe { *self = (*src).clone() };
                self
            }
        } else {
            quote!(unsafe { ::std::ptr::write(self, (*src).clone()) })
        };
        let ret = if is_assign {
            quote!(-> *mut Self)
        } else {
            quote!()
        };
        quote! {
            impl #impl_generics ::libcc2rs::#trait_name for #name #ty_generics #where_clause {
                unsafe fn #method(&mut self, src: #src_ty) #ret {
                    #body
                }
            }
        }
    } else {
        let ret = if is_assign {
            quote!(-> ::libcc2rs::Ptr<Self>)
        } else {
            quote!()
        };
        let tail = if is_assign {
            quote!(this.clone())
        } else {
            quote!()
        };
        quote! {
            impl #impl_generics ::libcc2rs::#trait_name for #name #ty_generics #where_clause {
                fn #method(this: &::libcc2rs::Ptr<Self>, src: ::libcc2rs::Ptr<Self>) #ret {
                    this.write(src.read());
                    #tail
                }
            }
        }
    }
}
