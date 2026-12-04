// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{DeriveInput, Ident, Token, Type, parenthesized, parse_macro_input};

//     #[derive(Conversions)]
//     #[conversions(copy = copy_from, move = move_from, default = default_constructor)]
//     #[constructor(construct_1, explicit, const_lvalue_ref(W))]  // explicit S(const W &)
//     #[constructor(construct_2, value(i32), lvalue_ref(T))]      // S(int, T &)
//     #[conversion_function(operator_int, i32, const_lvalue_ref)] // operator int() const
//     pub struct S { ... }
//
// Implements libcc2rs::overload::Conversions for S, the table of its
// constructors and conversion functions, each naming the inherent method that
// holds its body, which libcc2rs resolves initializations against at run time.
// copy = m, move = m and default = m also implement CopyConstructible,
// MoveConstructible and DefaultConstructible by calling m; a bare copy or move
// says that the trait is implemented elsewhere. A parameter is value(T),
// by_value(T) for a class passed by value, which the caller constructs,
// lvalue_ref(T), const_lvalue_ref(T), rvalue_ref(T) or const_rvalue_ref(T).
// ConversionsUnsafe is the same for the unsafe model.

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Value,
    ByValue,
    Ref,
    ConstRef,
    RvalueRef,
    ConstRvalueRef,
}

impl Kind {
    fn parse(ident: &Ident) -> syn::Result<Self> {
        Ok(match ident.to_string().as_str() {
            "value" => Kind::Value,
            "by_value" => Kind::ByValue,
            "lvalue_ref" => Kind::Ref,
            "const_lvalue_ref" => Kind::ConstRef,
            "rvalue_ref" => Kind::RvalueRef,
            "const_rvalue_ref" => Kind::ConstRvalueRef,
            _ => return Err(syn::Error::new(ident.span(), "unknown parameter kind")),
        })
    }

    fn passing(self) -> TokenStream2 {
        let passing = match self {
            Kind::Value | Kind::ByValue => "Value",
            Kind::Ref => "LvalueRef",
            Kind::ConstRef => "ConstLvalueRef",
            Kind::RvalueRef | Kind::ConstRvalueRef => "RvalueRef",
        };
        let passing = format_ident!("{}", passing);
        quote!(::libcc2rs::overload::Passing::#passing)
    }

    // The reference a parameter of this kind is in the Constructor
    // arguments, or None for a value.
    fn reference(self, ty: &TokenStream2, is_unsafe: bool) -> Option<TokenStream2> {
        let (lvalue, rvalue) = if is_unsafe {
            (
                quote!(::libcc2rs::LvalueRefUnsafe),
                quote!(::libcc2rs::RvalueRefUnsafe),
            )
        } else {
            (quote!(::libcc2rs::LvalueRef), quote!(::libcc2rs::RvalueRef))
        };
        match self {
            Kind::Value => None,
            Kind::ByValue | Kind::Ref => Some(quote!(#lvalue<#ty>)),
            Kind::ConstRef => Some(quote!(#lvalue<::libcc2rs::Const<#ty>>)),
            Kind::RvalueRef => Some(quote!(#rvalue<#ty>)),
            Kind::ConstRvalueRef => Some(quote!(#rvalue<::libcc2rs::Const<#ty>>)),
        }
    }
}

struct Parameter {
    kind: Kind,
    ty: Type,
}

impl Parse for Parameter {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let kind: Ident = input.parse()?;
        let content;
        parenthesized!(content in input);
        Ok(Parameter {
            kind: Kind::parse(&kind)?,
            ty: content.parse()?,
        })
    }
}

struct Constructor {
    method: Ident,
    is_explicit: bool,
    params: Vec<Parameter>,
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
        let params = Punctuated::<Parameter, Token![,]>::parse_terminated(input)?;
        Ok(Constructor {
            method,
            is_explicit,
            params: params.into_iter().collect(),
        })
    }
}

struct ConversionFunction {
    method: Ident,
    to: Type,
    object: Kind,
    is_explicit: bool,
}

impl Parse for ConversionFunction {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let method = input.parse()?;
        input.parse::<Token![,]>()?;
        let to = input.parse()?;
        input.parse::<Token![,]>()?;
        let object = Kind::parse(&input.parse()?)?;
        let mut is_explicit = false;
        if input.parse::<Option<Token![,]>>()?.is_some() {
            let spelled: Ident = input.parse()?;
            if spelled != "explicit" {
                return Err(syn::Error::new(spelled.span(), "expected `explicit`"));
            }
            is_explicit = true;
        }
        Ok(ConversionFunction {
            method,
            to,
            object,
            is_explicit,
        })
    }
}

// A special member: whether S has it, and the inherent method that holds its
// body when this derive implements its trait.
#[derive(Default)]
struct Special {
    exists: bool,
    method: Option<Ident>,
}

impl Special {
    fn parse(&mut self, meta: &syn::meta::ParseNestedMeta) -> syn::Result<()> {
        self.exists = true;
        if meta.input.peek(Token![=]) {
            self.method = Some(meta.value()?.parse()?);
        }
        Ok(())
    }
}

pub fn expand(input: TokenStream, is_unsafe: bool) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    let self_ty = quote!(#name #ty_generics);

    let mut constructors = Vec::new();
    let mut functions = Vec::new();
    let (mut copy, mut moves, mut default) =
        (Special::default(), Special::default(), Special::default());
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
                    copy.parse(&meta)
                } else if meta.path.is_ident("move") {
                    moves.parse(&meta)
                } else if meta.path.is_ident("default") {
                    default.parse(&meta)
                } else {
                    Err(meta.error("expected `copy`, `move` or `default`"))
                }
            })
        } else {
            Ok(())
        };
        if let Err(err) = result {
            return err.to_compile_error().into();
        }
    }

    let (trait_name, table_ty, cast, ptr_ty) = if is_unsafe {
        (
            quote!(::libcc2rs::overload::ConversionsUnsafe),
            quote!(::libcc2rs::overload::Table<*mut ::std::ffi::c_void>),
            format_ident!("cast"),
            quote!(*mut Self),
        )
    } else {
        (
            quote!(::libcc2rs::overload::Conversions),
            quote!(::libcc2rs::overload::Table<::libcc2rs::AnyPtr>),
            format_ident!("downcast"),
            quote!(::libcc2rs::Ptr<Self>),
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

    let candidates = constructors.iter().map(|ctor| {
        let method = &ctor.method;
        let params = ctor.params.iter().map(|param| {
            let ty = &param.ty;
            let table = table_of(&quote!(#ty));
            let passing = param.kind.passing();
            quote!(::libcc2rs::overload::Param { table: #table, passing: #passing })
        });
        let values = ctor.params.iter().enumerate().map(|(i, param)| {
            let ty = &param.ty;
            let pointer = quote!(args[#i].#cast::<#ty>());
            match param.kind.reference(&quote!(#ty), is_unsafe) {
                Some(reference) => quote!(<#reference>::bind(#pointer)),
                None => quote!(#pointer.read()),
            }
        });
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
        let object = function
            .object
            .reference(&self_ty, is_unsafe)
            .expect("a conversion function takes its object by reference");
        let passing = function.object.passing();
        let self_table = table_of(&self_ty);
        let result = table_of(&quote!(#to));
        let is_explicit = function.is_explicit;
        quote! {
            ::libcc2rs::overload::Candidate {
                params: vec![::libcc2rs::overload::Param { table: #self_table, passing: #passing }],
                is_explicit: #is_explicit,
                result: Some(#result),
                call: |to, args| {
                    #[allow(unused_unsafe)]
                    unsafe {
                        <#self_ty>::#method(
                            <#object>::bind(args[0].#cast::<#self_ty>()),
                            to.#cast::<#to>(),
                        )
                    }
                },
            }
        }
    });

    let copy_ref = Kind::ConstRef.reference(&self_ty, is_unsafe).unwrap();
    let move_ref = Kind::RvalueRef.reference(&self_ty, is_unsafe).unwrap();
    let lvalue_marker = if is_unsafe {
        quote!(::libcc2rs::LvalueRefUnsafe)
    } else {
        quote!(::libcc2rs::LvalueRef)
    };
    let moved_object = if is_unsafe {
        quote!(src.as_ptr())
    } else {
        quote!(src.as_pointer())
    };

    let mut impls = TokenStream2::new();
    if let Some(method) = &copy.method {
        impls.extend(quote! {
            impl #impl_generics ::libcc2rs::#constructor<(#copy_ref,)> for #self_ty #where_clause {
                #fn_kw constructor(this: #ptr_ty, (src,): (#copy_ref,)) {
                    #[allow(unused_unsafe)]
                    unsafe { <#self_ty>::#method(this, src) }
                }
            }

            impl #impl_generics ::libcc2rs::#copy_trait for #self_ty #where_clause {}
        });
    }
    if let Some(method) = &moves.method {
        impls.extend(quote! {
            impl #impl_generics ::libcc2rs::#constructor<(#move_ref,)> for #self_ty #where_clause {
                #fn_kw constructor(this: #ptr_ty, (src,): (#move_ref,)) {
                    #[allow(unused_unsafe)]
                    unsafe { <#self_ty>::#method(this, src) }
                }
            }

            impl #impl_generics ::libcc2rs::#move_trait for #self_ty #where_clause {}
        });
    } else if let (Some(method), false) = (&copy.method, moves.exists) {
        impls.extend(quote! {
            impl #impl_generics ::libcc2rs::#constructor<(#move_ref,)> for #self_ty #where_clause {
                #fn_kw constructor(this: #ptr_ty, (src,): (#move_ref,)) {
                    #[allow(unused_unsafe)]
                    unsafe { <#self_ty>::#method(this, #lvalue_marker::bind(#moved_object)) }
                }
            }

            impl #impl_generics ::libcc2rs::#move_trait for #self_ty #where_clause {}
        });
    }
    if let Some(method) = &default.method {
        impls.extend(quote! {
            impl #impl_generics ::libcc2rs::#constructor<()> for #self_ty #where_clause {
                #fn_kw constructor(this: #ptr_ty, _: ()) {
                    #[allow(unused_unsafe)]
                    unsafe { <#self_ty>::#method(this) }
                }
            }
        });
    }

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
    let copy_fn = special(&copy_trait, "copy_constructor", &copy_ref, copy.exists);
    let move_fn = if moves.exists || copy.method.is_some() {
        special(&move_trait, "move_constructor", &move_ref, true)
    } else {
        special(&copy_trait, "copy_constructor", &copy_ref, copy.exists)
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
        #impls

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
                }
            }
        }
    }
    .into()
}
