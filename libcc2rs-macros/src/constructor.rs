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

pub fn expand_trivially_default_constructible(input: TokenStream, is_unsafe: bool) -> TokenStream {
    let mut impls = expand_default_constructible(input.clone(), is_unsafe);
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    let tr = if is_unsafe {
        quote!(::libcc2rs::TriviallyDefaultConstructibleUnsafe)
    } else {
        quote!(::libcc2rs::TriviallyDefaultConstructible)
    };
    let marker: TokenStream =
        quote!(impl #impl_generics #tr for #name #ty_generics #where_clause {}).into();
    impls.extend(marker);
    impls
}

pub fn expand_default_constructible(input: TokenStream, is_unsafe: bool) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    if is_unsafe {
        quote! {
            impl #impl_generics ::libcc2rs::ConstructibleFromUnsafe<()> for #name #ty_generics #where_clause {
                unsafe fn constructor(this: *mut Self, _: ()) {
                    unsafe {
                        ::std::ptr::write(
                            this,
                            <Self as ::libcc2rs::ZeroInitializationUnsafe>::zero_init(),
                        )
                    }
                }
            }
        }
    } else {
        quote! {
            impl #impl_generics ::libcc2rs::ConstructibleFrom<()> for #name #ty_generics #where_clause {
                fn constructor(this: ::libcc2rs::Ptr<Self>, _: ()) {
                    this.write(<Self as ::libcc2rs::ZeroInitialization>::zero_init());
                }
            }
        }
    }
    .into()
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
                unsafe fn swap(this: *mut Self, other: *mut Self) {
                    unsafe { ::libcc2rs::swap_by_move_unsafe(this, other) }
                }
            }
        }
    } else {
        quote! {
            impl #impl_generics ::libcc2rs::Swappable for #name #ty_generics #where_clause {
                fn swap(this: ::libcc2rs::Ptr<Self>, other: ::libcc2rs::Ptr<Self>) {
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
    let source = match (is_move, is_unsafe) {
        (true, true) => quote!(::libcc2rs::RvalueRefUnsafe<#name #ty_generics>),
        (false, true) => {
            quote!(::libcc2rs::LvalueRefUnsafe<::libcc2rs::Const<#name #ty_generics>>)
        }
        (true, false) => quote!(::libcc2rs::RvalueRef<#name #ty_generics>),
        (false, false) => quote!(::libcc2rs::LvalueRef<::libcc2rs::Const<#name #ty_generics>>),
    };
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
    let copy_trait = format_ident!(
        "Copy{}{}",
        if is_assign {
            "Assignable"
        } else {
            "Constructible"
        },
        if is_unsafe { "Unsafe" } else { "" }
    );
    let copy_method = if is_assign {
        format_ident!("copy_assign")
    } else {
        format_ident!("copy_constructor")
    };
    if is_unsafe {
        let src_ty = if is_move {
            quote!(::libcc2rs::RvalueRefUnsafe<Self>)
        } else {
            quote!(::libcc2rs::LvalueRefUnsafe<::libcc2rs::Const<Self>>)
        };
        let body = if is_move && !is_assign {
            quote!(unsafe {
                <Self as ::libcc2rs::ConstructibleFromUnsafe<(
                    ::libcc2rs::LvalueRefUnsafe<::libcc2rs::Const<Self>>,
                )>>::constructor(
                    this, (::libcc2rs::LvalueRefUnsafe::bind(src.as_ptr()),)
                )
            })
        } else if is_move {
            quote!(unsafe {
                ::libcc2rs::#copy_trait::#copy_method(
                    this,
                    ::libcc2rs::LvalueRefUnsafe::bind(src.as_ptr()),
                )
            })
        } else if is_assign {
            quote! {
                unsafe { *this = (*src.as_const_ptr()).clone() };
                this
            }
        } else {
            quote!(unsafe { ::std::ptr::write(this, (*src.as_const_ptr()).clone()) })
        };
        let ret = if is_assign {
            quote!(-> *mut Self)
        } else {
            quote!()
        };
        if !is_assign {
            return quote! {
                impl #impl_generics ::libcc2rs::ConstructibleFromUnsafe<(#src_ty,)> for #name #ty_generics #where_clause {
                    unsafe fn constructor(this: *mut Self, (src,): (#src_ty,)) {
                        #body
                    }
                }

                impl #impl_generics ::libcc2rs::#trait_name for #name #ty_generics #where_clause {}

                impl #impl_generics ::libcc2rs::ConvertibleToUnsafe<#name #ty_generics> for #source #where_clause {}
            };
        }
        quote! {
            impl #impl_generics ::libcc2rs::#trait_name for #name #ty_generics #where_clause {
                unsafe fn #method(this: *mut Self, src: #src_ty) #ret {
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
        let src_ty = if is_move {
            quote!(::libcc2rs::RvalueRef<Self>)
        } else {
            quote!(::libcc2rs::LvalueRef<::libcc2rs::Const<Self>>)
        };
        let body = if is_move && !is_assign {
            quote!(<Self as ::libcc2rs::ConstructibleFrom<(
                ::libcc2rs::LvalueRef<::libcc2rs::Const<Self>>,
            )>>::constructor(
                this,
                (::libcc2rs::LvalueRef::bind(src.as_pointer()),),
            ))
        } else if is_move {
            quote!(::libcc2rs::#copy_trait::#copy_method(
                this,
                ::libcc2rs::LvalueRef::bind(src.as_pointer()),
            ))
        } else if is_assign {
            quote! {
                this.write(src.as_pointer().with(Self::clone));
                this.clone()
            }
        } else {
            quote!(this.write(src.as_pointer().with(Self::clone));)
        };
        // The copy of a type with Clone is a clone, and its move is its copy.
        let copied = match (is_move, is_assign) {
            (false, false) => Some(quote! {
                fn copied(src: ::libcc2rs::Ptr<Self>) -> Self {
                    src.with(<Self as ::std::clone::Clone>::clone)
                }

                fn copied_elems(src: &::libcc2rs::Ptr<Vec<Self>>) -> Vec<Self> {
                    src.with(|elems| elems.clone())
                }

                fn push_copied(v: &::libcc2rs::Ptr<Vec<Self>>, src: ::libcc2rs::Ptr<Self>) {
                    let value = src.with(<Self as ::std::clone::Clone>::clone);
                    v.with_mut(|elems| elems.push(value));
                }
            }),
            (true, false) => Some(quote! {
                fn push_moved(v: &::libcc2rs::Ptr<Vec<Self>>, src: ::libcc2rs::Ptr<Self>)
                where
                    Self: ::libcc2rs::ZeroInitialization + ::libcc2rs::ByteRepr,
                {
                    <Self as ::libcc2rs::CopyConstructible>::push_copied(v, src)
                }
            }),
            _ => None,
        };
        if !is_assign {
            return quote! {
                impl #impl_generics ::libcc2rs::ConstructibleFrom<(#src_ty,)> for #name #ty_generics #where_clause {
                    fn constructor(this: ::libcc2rs::Ptr<Self>, (src,): (#src_ty,)) {
                        #body
                    }
                }

                impl #impl_generics ::libcc2rs::#trait_name for #name #ty_generics #where_clause {
                    #copied
                }

                impl #impl_generics ::libcc2rs::ConvertibleTo<#name #ty_generics> for #source #where_clause {}
            };
        }
        quote! {
            impl #impl_generics ::libcc2rs::#trait_name for #name #ty_generics #where_clause {
                fn #method(this: ::libcc2rs::Ptr<Self>, src: #src_ty) #ret {
                    #body
                }
                #copied
            }
        }
    }
}

pub fn expand_trivially_copyable(input: TokenStream, is_unsafe: bool) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    let suffix = if is_unsafe { "Unsafe" } else { "" };
    let copy = format_ident!("TriviallyCopyConstructible{}", suffix);
    let mov = format_ident!("TriviallyMoveConstructible{}", suffix);
    let markers = [
        "TriviallyCopyAssignable",
        "TriviallyMoveAssignable",
        "TriviallyDestructible",
    ]
    .map(|marker| format_ident!("{}{}", marker, suffix));
    let constructors = if is_unsafe {
        quote! {
            impl #impl_generics ::libcc2rs::#copy for #name #ty_generics #where_clause {
                unsafe fn trivial_copy(src: *const Self) -> Self {
                    unsafe { (*src).clone() }
                }
            }
            impl #impl_generics ::libcc2rs::#mov for #name #ty_generics #where_clause {
                unsafe fn trivial_move(src: *mut Self) -> Self {
                    unsafe { (*src).clone() }
                }
            }
        }
    } else {
        quote! {
            impl #impl_generics ::libcc2rs::#copy for #name #ty_generics #where_clause {
                fn trivial_copy(src: &Self) -> Self {
                    src.clone()
                }
            }
            impl #impl_generics ::libcc2rs::#mov for #name #ty_generics #where_clause {
                fn trivial_move(src: &mut Self) -> Self {
                    src.clone()
                }
            }
        }
    };
    let base = [
        ("copy", false),
        ("move", false),
        ("copy", true),
        ("move", true),
    ]
    .map(|(op, is_assign)| impl_trait(&input, op, is_assign, is_unsafe));
    let swap = impl_swap(&input, is_unsafe);
    let destroy = if is_unsafe {
        quote! {
            impl #impl_generics ::libcc2rs::DestructibleUnsafe for #name #ty_generics #where_clause {
                unsafe fn destroy(_: *mut Self) {}
            }
        }
    } else {
        quote! {
            impl #impl_generics ::libcc2rs::Destructible for #name #ty_generics #where_clause {
                fn destroy(_: ::libcc2rs::Ptr<Self>) {}
            }
        }
    };
    quote! {
        #(#base)*
        #swap
        #destroy
        #constructors
        #(impl #impl_generics ::libcc2rs::#markers for #name #ty_generics #where_clause {})*
    }
    .into()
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
    let field_types: Vec<_> = data.fields.iter().map(|field| &field.ty).collect();
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    let is_move = op == "move";
    let source = match (is_move, is_unsafe) {
        (true, true) => quote!(::libcc2rs::RvalueRefUnsafe<#name #ty_generics>),
        (false, true) => {
            quote!(::libcc2rs::LvalueRefUnsafe<::libcc2rs::Const<#name #ty_generics>>)
        }
        (true, false) => quote!(::libcc2rs::RvalueRef<#name #ty_generics>),
        (false, false) => quote!(::libcc2rs::LvalueRef<::libcc2rs::Const<#name #ty_generics>>),
    };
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
        let (src_ty, marker, object, src_field) = if is_move {
            (
                quote!(::libcc2rs::RvalueRefUnsafe<Self>),
                quote!(::libcc2rs::RvalueRefUnsafe),
                quote!(as_ptr),
                quote!(&raw mut),
            )
        } else {
            (
                quote!(::libcc2rs::LvalueRefUnsafe<::libcc2rs::Const<Self>>),
                quote!(::libcc2rs::LvalueRefUnsafe),
                quote!(as_const_ptr),
                quote!(&raw const),
            )
        };
        let (ret, tail) = if is_assign {
            (quote!(-> *mut Self), quote!(this))
        } else {
            (quote!(), quote!())
        };
        if !is_assign {
            let field_src = |ty: &syn::Type| {
                if is_move {
                    quote!(::libcc2rs::RvalueRefUnsafe<#ty>)
                } else {
                    quote!(::libcc2rs::LvalueRefUnsafe<::libcc2rs::Const<#ty>>)
                }
            };
            let field_srcs: Vec<_> = field_types.iter().map(|ty| field_src(ty)).collect();
            return quote! {
                impl #impl_generics ::libcc2rs::ConstructibleFromUnsafe<(#src_ty,)> for #name #ty_generics #where_clause {
                    unsafe fn constructor(this: *mut Self, (src,): (#src_ty,)) {
                        let src = src.#object();
                        #(unsafe {
                            <#field_types as ::libcc2rs::ConstructibleFromUnsafe<(#field_srcs,)>>::constructor(
                                &raw mut (*this).#members,
                                (#marker::bind(#src_field (*src).#members),),
                            )
                        };)*
                    }
                }

                impl #impl_generics #tr for #name #ty_generics #where_clause {}

                impl #impl_generics ::libcc2rs::ConvertibleToUnsafe<#name #ty_generics> for #source #where_clause {}
            };
        }
        return quote! {
            impl #impl_generics #tr for #name #ty_generics #where_clause {
                unsafe fn #method(this: *mut Self, src: #src_ty) #ret {
                    let src = src.#object();
                    #(unsafe {
                        #tr::#method(&raw mut (*this).#members, #marker::bind(#src_field (*src).#members))
                    };)*
                    #tail
                }
            }
        };
    }
    let (src_ty, marker) = if is_move {
        (
            quote!(::libcc2rs::RvalueRef<Self>),
            quote!(::libcc2rs::RvalueRef),
        )
    } else {
        (
            quote!(::libcc2rs::LvalueRef<::libcc2rs::Const<Self>>),
            quote!(::libcc2rs::LvalueRef),
        )
    };
    let (ret, tail) = if is_assign {
        (quote!(-> ::libcc2rs::Ptr<Self>), quote!(this.clone()))
    } else {
        (quote!(), quote!())
    };
    if !is_assign {
        let field_srcs: Vec<_> = field_types
            .iter()
            .map(|ty| {
                if is_move {
                    quote!(::libcc2rs::RvalueRef<#ty>)
                } else {
                    quote!(::libcc2rs::LvalueRef<::libcc2rs::Const<#ty>>)
                }
            })
            .collect();
        return quote! {
            impl #impl_generics ::libcc2rs::ConstructibleFrom<(#src_ty,)> for #name #ty_generics #where_clause {
                fn constructor(this: ::libcc2rs::Ptr<Self>, (src,): (#src_ty,)) {
                    let src = src.as_pointer();
                    #(<#field_types as ::libcc2rs::ConstructibleFrom<(#field_srcs,)>>::constructor(
                        ::libcc2rs::field_ptr!(this, #members),
                        (#marker::bind(::libcc2rs::field_ptr!(src, #members)),),
                    );)*
                }
            }

            impl #impl_generics #tr for #name #ty_generics #where_clause {}

            impl #impl_generics ::libcc2rs::ConvertibleTo<#name #ty_generics> for #source #where_clause {}
        };
    }
    quote! {
        impl #impl_generics #tr for #name #ty_generics #where_clause {
            fn #method(this: ::libcc2rs::Ptr<Self>, src: #src_ty) #ret {
                let src = src.as_pointer();
                #(#tr::#method(
                    ::libcc2rs::field_ptr!(this, #members),
                    #marker::bind(::libcc2rs::field_ptr!(src, #members)),
                );)*
                #tail
            }
        }
    }
}
