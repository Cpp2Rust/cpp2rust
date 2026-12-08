// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{DeriveInput, Ident, Token, Type, parse_macro_input};

//     #[derive(Constructors)]
//     #[constructor(constructor_1, LvalueRef<Const<W>>)]                 // S(const W &)
//     #[constructor(constructor_2, i32, LvalueRef<T>, ParameterObject<U>)] // S(int, T &, U)
//     pub struct S { ... }
//
// Implements Constructor for the arguments of each constructor of S, by
// calling the inherent method that holds its body, such that the copy, move
// and default constructors implement CopyConstructible, MoveConstructible and
// DefaultConstructible. Parameters are their Rust types, with markers for
// references, pointers and objects passed by value. ConstructorsUnsafe is the
// same for the unsafe model.

struct Constructor {
    method: Ident,
    params: Vec<Type>,
}

impl Parse for Constructor {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let method = input.parse()?;
        input.parse::<Option<Token![,]>>()?;
        let params = Punctuated::<Type, Token![,]>::parse_terminated(input)?;
        Ok(Constructor {
            method,
            params: params.into_iter().collect(),
        })
    }
}

pub fn expand(input: TokenStream, is_unsafe: bool) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    let self_ty = quote!(#name #ty_generics);

    let mut constructors = Vec::new();
    for attr in &input.attrs {
        if attr.path().is_ident("constructor") {
            match attr.parse_args::<Constructor>() {
                Ok(constructor) => constructors.push(constructor),
                Err(err) => return err.to_compile_error().into(),
            }
        }
    }

    let (constructor, ptr_ty, fn_kw) = if is_unsafe {
        (
            format_ident!("ConstructorUnsafe"),
            quote!(*mut Self),
            quote!(unsafe fn),
        )
    } else {
        (
            format_ident!("Constructor"),
            quote!(::libcc2rs::Ptr<Self>),
            quote!(fn),
        )
    };

    let impls = constructors.iter().map(|ctor| {
        let method = &ctor.method;
        let types = &ctor.params;
        let names: Vec<_> = (0..types.len()).map(|i| format_ident!("a{}", i)).collect();
        quote! {
            impl #impl_generics ::libcc2rs::#constructor<(#(#types,)*)> for #self_ty #where_clause {
                #fn_kw constructor(this: #ptr_ty, (#(#names,)*): (#(#types,)*)) {
                    #[allow(unused_unsafe)]
                    unsafe { <#self_ty>::#method(this, #(#names),*) }
                }
            }
        }
    });

    quote! {
        #(#impls)*
    }
    .into()
}
