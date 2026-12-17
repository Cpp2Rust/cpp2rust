// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use proc_macro::TokenStream;
use proc_macro2::{Span, TokenStream as TokenStream2};
use quote::{quote, quote_spanned};
use syn::{Expr, ExprAssign, UnOp, parse_macro_input};

// The argument of RvalueRef(x), or of RvalueRefUnsafe(x) in the unsafe model,
// the C++ std::move(x).
fn moved(expr: &Expr) -> Option<&Expr> {
    match expr {
        Expr::Call(call) if call.args.len() == 1 => match &*call.func {
            Expr::Path(path)
                if path.path.is_ident("RvalueRef") || path.path.is_ident("RvalueRefUnsafe") =>
            {
                call.args.first()
            }
            _ => None,
        },
        _ => None,
    }
}

// The object `object` as a Ptr: *p is the object p points to, and any other
// object is a Value or a reference (a Ptr) to it.
fn object_ptr(object: &Expr) -> TokenStream2 {
    match object {
        Expr::Unary(unary) if matches!(unary.op, UnOp::Deref(_)) => {
            let ptr = &unary.expr;
            quote!(::libcc2rs::__object::ObjectPtr::object_ptr(&#ptr))
        }
        _ => quote!(::libcc2rs::__object::ObjectPtr::object_ptr(&#object)),
    }
}

pub fn expand(input: TokenStream, is_unsafe: bool) -> TokenStream {
    let ExprAssign { left, right, .. } = parse_macro_input!(input as ExprAssign);
    let src_name = quote_spanned!(Span::mixed_site() => __src);
    // The source is evaluated first, as the right operand of a C++ =.
    let expanded = if is_unsafe {
        let assign = match moved(&right) {
            Some(object) => quote! {
                let #src_name = ::libcc2rs::RvalueRefUnsafe::bind(&raw mut #object);
                ::libcc2rs::MoveAssignableUnsafe::move_assign(
                    ::libcc2rs::BindToUnsafe::bind_lvalue(&raw mut #left),
                    #src_name,
                )
                .as_ptr()
            },
            None => quote! {
                let #src_name = ::libcc2rs::LvalueRefUnsafe::bind(&raw const #right);
                ::libcc2rs::CopyAssignableUnsafe::copy_assign(
                    ::libcc2rs::BindToUnsafe::bind_lvalue(&raw mut #left),
                    #src_name,
                )
                .as_ptr()
            },
        };
        quote!(unsafe { #assign })
    } else {
        let dst = object_ptr(&left);
        match moved(&right) {
            Some(object) => {
                let ptr = object_ptr(object);
                quote! {
                    {
                        let #src_name = ::libcc2rs::RvalueRef::bind(#ptr);
                        ::libcc2rs::MoveAssignable::move_assign(::libcc2rs::BindTo::bind_lvalue(#dst), #src_name).as_pointer()
                    }
                }
            }
            None => {
                let ptr = object_ptr(&right);
                quote! {
                    {
                        let #src_name = ::libcc2rs::LvalueRef::bind(#ptr);
                        ::libcc2rs::CopyAssignable::copy_assign(::libcc2rs::BindTo::bind_lvalue(#dst), #src_name).as_pointer()
                    }
                }
            }
        }
    };
    expanded.into()
}
