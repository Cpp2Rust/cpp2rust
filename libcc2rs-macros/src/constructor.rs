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
                    unsafe { ::libcc2rs::swap_by_move_unsafe(self, other) }
                }
            }
        }
    } else {
        quote! {
            impl #impl_generics ::libcc2rs::Swappable for #name #ty_generics #where_clause {
                fn swap(this: &::libcc2rs::Ptr<Self>, other: ::libcc2rs::Ptr<Self>) {
                    ::libcc2rs::swap_by_move(this, other)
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
        // Copying is cloning, and so is moving, which can be done by value.
        let by_value = if is_move {
            quote! {
                const BY_VALUE: bool = true;
                fn moved_value(src: &mut Self) -> Self {
                    src.clone()
                }
            }
        } else {
            quote! {
                const BY_VALUE: bool = true;
                fn copied_value(src: &Self) -> Self {
                    src.clone()
                }
            }
        };
        quote! {
            impl #impl_generics ::libcc2rs::#trait_name for #name #ty_generics #where_clause {
                fn #method(this: &::libcc2rs::Ptr<Self>, src: ::libcc2rs::Ptr<Self>) #ret {
                    this.write(src.read());
                    #tail
                }
                #by_value
            }
        }
    }
}

// The C++ defaulted copy and move members of a struct that its memberwise
// attribute names, which do the operation on each field, in declaration order.
pub fn expand_memberwise(input: TokenStream, is_unsafe: bool) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let mut methods = Vec::new();
    for attr in input
        .attrs
        .iter()
        .filter(|a| a.path().is_ident("memberwise"))
    {
        let parsed = attr.parse_args_with(
            syn::punctuated::Punctuated::<syn::Ident, syn::Token![,]>::parse_terminated,
        );
        match parsed {
            Ok(idents) => methods.extend(idents),
            Err(err) => return err.to_compile_error().into(),
        }
    }
    let mut impls = Vec::new();
    for method in methods {
        let (op, is_assign) = match method.to_string().as_str() {
            "copy_constructor" => ("copy", false),
            "move_constructor" => ("move", false),
            "copy_assign" => ("copy", true),
            "move_assign" => ("move", true),
            _ => {
                return syn::Error::new(method.span(), "unknown memberwise member")
                    .to_compile_error()
                    .into();
            }
        };
        impls.push(impl_memberwise(&input, op, is_assign, is_unsafe));
    }
    quote!(#(#impls)*).into()
}

fn impl_memberwise(
    input: &DeriveInput,
    op: &str,
    is_assign: bool,
    is_unsafe: bool,
) -> TokenStream2 {
    let syn::Data::Struct(data) = &input.data else {
        return syn::Error::new_spanned(input, "memberwise derives need a struct")
            .to_compile_error();
    };
    let members: Vec<_> = data.fields.members().collect();
    let types: Vec<_> = data.fields.iter().map(|field| &field.ty).collect();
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
    let tr = quote!(::libcc2rs::#trait_name);
    if is_unsafe {
        let (src_ty, src_field) = if is_move {
            (quote!(*mut Self), quote!(&raw mut))
        } else {
            (quote!(*const Self), quote!(&raw const))
        };
        let (ret, tail) = if is_assign {
            (quote!(-> *mut Self), quote!(self))
        } else {
            (quote!(), quote!())
        };
        return quote! {
            impl #impl_generics #tr for #name #ty_generics #where_clause {
                unsafe fn #method(&mut self, src: #src_ty) #ret {
                    #(unsafe { #tr::#method(&mut self.#members, #src_field (*src).#members) };)*
                    #tail
                }
            }
        };
    }
    // When no field depends on its address, all fields are moved or copied by
    // value, which borrows each object once. Otherwise, the fields that do are
    // moved or copied in place, through pointers to them, and the others by
    // value. BY_VALUE is a constant, and so the branches are folded.
    let (value_fn, src_ref, with) = if is_move {
        (
            format_ident!("moved_value"),
            quote!(&mut),
            format_ident!("with_mut"),
        )
    } else {
        (
            format_ident!("copied_value"),
            quote!(&),
            format_ident!("with"),
        )
    };
    let value = quote!(Self { #(#members: <#types as #tr>::#value_fn(#src_ref __src.#members),)* });
    let (ret, tail) = if is_assign {
        (quote!(-> ::libcc2rs::Ptr<Self>), quote!(this.clone()))
    } else {
        (quote!(), quote!())
    };
    let body = quote! {
        if <Self as #tr>::BY_VALUE {
            let __value = src.#with(|__src| #value);
            this.write(__value);
        } else {
            #(if <#types as #tr>::BY_VALUE {
                let __value = src.#with(|__src| <#types as #tr>::#value_fn(#src_ref __src.#members));
                this.with_mut(|__dst| __dst.#members = __value);
            } else {
                #tr::#method(
                    &::libcc2rs::field_ptr!(this, #members),
                    ::libcc2rs::field_ptr!(src, #members),
                );
            })*
        }
        #tail
    };
    quote! {
        impl #impl_generics #tr for #name #ty_generics #where_clause {
            fn #method(this: &::libcc2rs::Ptr<Self>, src: ::libcc2rs::Ptr<Self>) #ret {
                #body
            }

            const BY_VALUE: bool = true #(&& <#types as #tr>::BY_VALUE)*;

            fn #value_fn(__src: #src_ref Self) -> Self {
                #value
            }
        }
    }
}
