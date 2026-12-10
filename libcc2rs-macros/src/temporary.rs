// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream};
use syn::{Expr, Ident, Token, Type, parse_macro_input};

enum Temporary {
    Storage {
        name: Ident,
        ty: Box<Type>,
        init: Option<Box<Expr>>,
    },
    Construct {
        name: Ident,
        construct: Box<Expr>,
    },
    Assign {
        name: Ident,
        value: Box<Expr>,
    },
}

impl Parse for Temporary {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let name: Ident = input.parse()?;
        if input.peek(Token![:]) {
            input.parse::<Token![:]>()?;
            let ty = input.parse()?;
            let init = if input.peek(Token![=]) {
                input.parse::<Token![=]>()?;
                Some(input.parse()?)
            } else {
                None
            };
            return Ok(Temporary::Storage { name, ty, init });
        }
        if input.peek(Token![,]) {
            input.parse::<Token![,]>()?;
            let construct = input.parse()?;
            return Ok(Temporary::Construct { name, construct });
        }
        input.parse::<Token![=]>()?;
        let value = input.parse()?;
        Ok(Temporary::Assign { name, value })
    }
}

fn guard(name: &Ident, is_unsafe: bool) -> TokenStream2 {
    if is_unsafe {
        quote! {
            ::std::mem::DropGuard::new(&raw mut #name, |__p| unsafe {
                ::libcc2rs::DestructibleUnsafe::destroy(__p)
            })
        }
    } else {
        quote! {
            ::std::mem::DropGuard::new(#name.clone(), |__p| {
                ::libcc2rs::Destructible::destroy(__p.as_pointer())
            })
        }
    }
}

fn reference(name: &Ident, is_unsafe: bool) -> TokenStream2 {
    if is_unsafe {
        quote!(&mut #name)
    } else {
        quote!(::libcc2rs::AsPointer::as_pointer(&#name))
    }
}

pub fn expand(input: TokenStream, is_unsafe: bool) -> TokenStream {
    let temporary = parse_macro_input!(input as Temporary);
    match temporary {
        Temporary::Storage { name, ty, init } => {
            let dtor = format_ident!("{}_dtor", name, span = name.span());
            let init = init.map(|init| quote!(= #init));
            quote! {
                let mut #name: #ty #init;
                let mut #dtor = ::core::option::Option::None;
            }
        }
        Temporary::Construct { name, construct } => {
            let dtor = format_ident!("{}_dtor", name, span = name.span());
            let guard = guard(&name, is_unsafe);
            let reference = reference(&name, is_unsafe);
            quote! {
                {
                    #construct;
                    #dtor = ::core::option::Option::Some(#guard);
                    #reference
                }
            }
        }
        Temporary::Assign { name, value } => {
            let dtor = format_ident!("{}_dtor", name, span = name.span());
            let guard = guard(&name, is_unsafe);
            let reference = reference(&name, is_unsafe);
            quote! {
                {
                    #name = #value;
                    #dtor = ::core::option::Option::Some(#guard);
                    #reference
                }
            }
        }
    }
    .into()
}
