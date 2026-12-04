// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{DeriveInput, Ident, Token, Type, parse_macro_input};

//     #[derive(Conversions)]
//     #[conversions(copy, move)]
//     #[constructor(constructor_1, explicit, LvalueRef<Const<W>>)]           // explicit S(const W &)
//     #[constructor(constructor_2, i32, LvalueRef<T>, ParameterObject<U>)]   // S(int, T &, U)
//     #[conversion_function(to_i32, LvalueRef<Const<S>>, i32)]                // operator int() const
//     #[conversion_function(to_t, LvalueRef<S>, T, return_slot)]               // operator T()
//     pub struct S { ... }
//
// Implements libcc2rs::overload::Conversions for S, the table of its
// constructors and conversion functions, each naming the inherent method that
// holds its body, which libcc2rs resolves initializations against at run time.
// Each constructor also implements Constructor for its arguments, by calling
// its method, such that the copy, move and default constructors implement
// CopyConstructible, MoveConstructible and DefaultConstructible. copy and move
// say that S is copy or move constructible. Parameters, and the object
// parameter of a conversion function, are their Rust types, whose Parameter
// impls say how they are passed. A conversion function is an ordinary method,
// which returns its result, or writes it through its return slot with
// return_slot. ConversionsUnsafe is the same for the unsafe model.

struct Constructor {
    method: Ident,
    is_explicit: bool,
    params: Vec<Type>,
}

impl Parse for Constructor {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let method = input.parse()?;
        let mut is_explicit = false;
        if input.parse::<Option<Token![,]>>()?.is_some()
            && input.peek(Ident)
            && input.fork().parse::<Ident>()? == "explicit"
        {
            input.parse::<Ident>()?;
            is_explicit = true;
            input.parse::<Option<Token![,]>>()?;
        }
        let params = Punctuated::<Type, Token![,]>::parse_terminated(input)?;
        Ok(Constructor {
            method,
            is_explicit,
            params: params.into_iter().collect(),
        })
    }
}

struct ConversionFunction {
    method: Ident,
    object: Type,
    to: Type,
    is_explicit: bool,
    return_slot: bool,
}

impl Parse for ConversionFunction {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let method = input.parse()?;
        input.parse::<Token![,]>()?;
        let object = input.parse()?;
        input.parse::<Token![,]>()?;
        let to = input.parse()?;
        let (mut is_explicit, mut return_slot) = (false, false);
        while input.parse::<Option<Token![,]>>()?.is_some() {
            let flag: Ident = input.parse()?;
            if flag == "explicit" {
                is_explicit = true;
            } else if flag == "return_slot" {
                return_slot = true;
            } else {
                return Err(syn::Error::new(
                    flag.span(),
                    "expected `explicit` or `return_slot`",
                ));
            }
        }
        Ok(ConversionFunction {
            method,
            object,
            to,
            is_explicit,
            return_slot,
        })
    }
}

pub fn expand(input: TokenStream, is_unsafe: bool) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    let self_ty = quote!(#name #ty_generics);

    let mut constructors = Vec::new();
    let mut functions = Vec::new();
    let (mut copy, mut moves) = (false, false);
    for attr in &input.attrs {
        let result = if attr.path().is_ident("constructor") {
            attr.parse_args::<Constructor>()
                .map(|c| constructors.push(c))
        } else if attr.path().is_ident("conversion_function") {
            attr.parse_args::<ConversionFunction>()
                .map(|f| functions.push(f))
        } else if attr.path().is_ident("conversions") {
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("copy") {
                    copy = true;
                } else if meta.path.is_ident("move") {
                    moves = true;
                } else {
                    return Err(meta.error("expected `copy` or `move`"));
                }
                Ok(())
            })
        } else {
            Ok(())
        };
        if let Err(err) = result {
            return err.to_compile_error().into();
        }
    }

    let (trait_name, parameter, table_ty, cast, ptr_ty, arg) = if is_unsafe {
        (
            quote!(::libcc2rs::overload::ConversionsUnsafe),
            quote!(::libcc2rs::overload::ParameterUnsafe),
            quote!(::libcc2rs::overload::Table<*mut ::std::ffi::c_void>),
            format_ident!("cast"),
            quote!(*mut Self),
            quote!(args),
        )
    } else {
        (
            quote!(::libcc2rs::overload::Conversions),
            quote!(::libcc2rs::overload::Parameter),
            quote!(::libcc2rs::overload::Table<::libcc2rs::AnyPtr>),
            format_ident!("downcast"),
            quote!(::libcc2rs::Ptr<Self>),
            quote!(&args),
        )
    };
    let suffix = if is_unsafe { "Unsafe" } else { "" };
    let constructor = format_ident!("Constructor{}", suffix);
    let copy_trait = format_ident!("CopyConstructible{}", suffix);
    let move_trait = format_ident!("MoveConstructible{}", suffix);
    let fn_kw = if is_unsafe {
        quote!(unsafe fn)
    } else {
        quote!(fn)
    };
    let table_of = |ty: &TokenStream2| quote!(<#ty as #trait_name>::table);
    let param_of = |ty: &Type| quote!(<#ty as #parameter>::param());
    let bind = |ty: &Type, i: usize| quote!(<#ty as #parameter>::bind(#arg[#i]));

    let candidates = constructors.iter().map(|ctor| {
        let method = &ctor.method;
        let params = ctor.params.iter().map(param_of);
        let values = ctor.params.iter().enumerate().map(|(i, ty)| bind(ty, i));
        let is_explicit = ctor.is_explicit;
        quote! {
            ::libcc2rs::overload::Candidate {
                params: vec![#(#params),*],
                is_explicit: #is_explicit,
                result: None,
                call: |to, args| {
                    #[allow(unused_unsafe)]
                    unsafe { <#self_ty>::#method(to.#cast::<#self_ty>(), #(#values),*) }
                },
            }
        }
    });

    let conversions = functions.iter().map(|function| {
        let method = &function.method;
        let to = &function.to;
        let param = param_of(&function.object);
        let result = table_of(&quote!(#to));
        let is_explicit = function.is_explicit;
        let this = quote!(args[0].#cast::<#self_ty>());
        let to_ptr = quote!(to.#cast::<#to>());
        let body = if function.return_slot {
            quote!(<#self_ty>::#method(#this, #to_ptr))
        } else {
            quote!(#to_ptr.write(<#self_ty>::#method(#this)))
        };
        quote! {
            ::libcc2rs::overload::Candidate {
                params: vec![#param],
                is_explicit: #is_explicit,
                result: Some(#result),
                call: |to, args| {
                    #[allow(unused_unsafe)]
                    unsafe { #body }
                },
            }
        }
    });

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

    let lvalue_ref = format_ident!("LvalueRef{}", suffix);
    let rvalue_ref = format_ident!("RvalueRef{}", suffix);
    let copy_ref = quote!(::libcc2rs::#lvalue_ref<::libcc2rs::Const<#self_ty>>);
    let move_ref = quote!(::libcc2rs::#rvalue_ref<#self_ty>);
    let special = |trait_: &Ident, method: &str, reference: &TokenStream2, exists: bool| {
        if !exists {
            let message = format!("{} has no {}", name, method);
            return quote!(|_, _| panic!(#message));
        }
        let method = format_ident!("{}", method);
        quote! {
            |dst, src| {
                #[allow(unused_unsafe)]
                unsafe {
                    <#self_ty as ::libcc2rs::#trait_>::#method(
                        dst.#cast::<#self_ty>(),
                        <#reference>::bind(src.#cast::<#self_ty>()),
                    )
                }
            }
        }
    };
    let copy_fn = special(&copy_trait, "copy_constructor", &copy_ref, copy);
    let move_fn = if moves {
        special(&move_trait, "move_constructor", &move_ref, true)
    } else {
        special(&copy_trait, "copy_constructor", &copy_ref, copy)
    };
    let (storage, release) = if is_unsafe {
        (
            quote!(|| ::std::boxed::Box::into_raw(::std::boxed::Box::new(unsafe {
                <#self_ty as ::libcc2rs::ZeroInitializationUnsafe>::zero_init()
            }))
            .cast()),
            quote!(|ptr| unsafe {
                ::libcc2rs::DestructibleUnsafe::destroy(ptr.cast::<#self_ty>());
                drop(::std::boxed::Box::from_raw(ptr.cast::<#self_ty>()))
            }),
        )
    } else {
        (
            quote!(|| ::libcc2rs::Ptr::alloc(
                <#self_ty as ::libcc2rs::ZeroInitialization>::zero_init()
            )
            .to_any()),
            quote!(|ptr| {
                let object = ptr.downcast::<#self_ty>();
                ::libcc2rs::Destructible::destroy(object.clone());
                object.delete()
            }),
        )
    };

    let label = name.to_string();
    quote! {
        #(#impls)*

        impl #impl_generics #trait_name for #self_ty #where_clause {
            fn table() -> #table_ty {
                ::libcc2rs::overload::Table {
                    id: ::std::any::TypeId::of::<#self_ty>(),
                    name: #label,
                    arithmetic: None,
                    storage: #storage,
                    release: #release,
                    copy: #copy_fn,
                    move_from: #move_fn,
                    constructors: vec![#(#candidates),*],
                    conversion_functions: vec![#(#conversions),*],
                    qualification_of: None,
                }
            }
        }
    }
    .into()
}
