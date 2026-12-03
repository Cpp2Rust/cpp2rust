// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use proc_macro::TokenStream;
use proc_macro2::{Span, TokenStream as TokenStream2};
use quote::{quote, quote_spanned};
use syn::{Expr, ExprAssign, UnOp, parse_macro_input};

// The argument of Moved(x), the C++ std::move(x).
fn moved(expr: &Expr) -> Option<&Expr> {
    match expr {
        Expr::Call(call) if call.args.len() == 1 => match &*call.func {
            Expr::Path(path) if path.path.is_ident("Moved") => call.args.first(),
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
        let src = match moved(&right) {
            Some(object) => quote!(::libcc2rs::Moved(&raw mut #object)),
            None => quote!(&raw const #right),
        };
        quote! {
            unsafe {
                let #src_name = #src;
                ::libcc2rs::AssignFromUnsafe::assign_from(&raw mut #left, #src_name)
            }
        }
    } else {
        let src = match moved(&right) {
            Some(object) => {
                let ptr = object_ptr(object);
                quote!(::libcc2rs::Moved(#ptr))
            }
            None => object_ptr(&right),
        };
        let dst = object_ptr(&left);
        quote! {
            {
                let #src_name = #src;
                ::libcc2rs::AssignFrom::assign_from(#dst, #src_name)
            }
        }
    };
    expanded.into()
}
