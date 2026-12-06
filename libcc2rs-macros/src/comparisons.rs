// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{Block, Ident, Token, Type, braced, parse_macro_input};

struct Relation {
    name: &'static str,
    trait_name: &'static str,
    test: Option<&'static str>,
    result: &'static str,
}

const RELATIONS: &[Relation] = &[
    Relation {
        name: "equal",
        trait_name: "Cpp17EqualityComparable",
        test: Some("is_equal"),
        result: "EqualResult",
    },
    Relation {
        name: "not_equal",
        trait_name: "WeaklyEqualityComparableWith",
        test: Some("is_not_equal"),
        result: "NotEqualResult",
    },
    Relation {
        name: "less",
        trait_name: "LessThanComparable",
        test: Some("is_less"),
        result: "Result",
    },
    Relation {
        name: "greater",
        trait_name: "PartiallyOrderedWith",
        test: Some("is_greater"),
        result: "GreaterResult",
    },
    Relation {
        name: "less_equal",
        trait_name: "PartiallyOrderedWith",
        test: Some("is_less_equal"),
        result: "LessEqualResult",
    },
    Relation {
        name: "greater_equal",
        trait_name: "PartiallyOrderedWith",
        test: Some("is_greater_equal"),
        result: "GreaterEqualResult",
    },
    Relation {
        name: "three_way",
        trait_name: "ThreeWayComparable",
        test: None,
        result: "Category",
    },
];

// name: { test }
// name -> T: { slot_body } { test }
// three_way -> T: { body }
struct Entry {
    name: Ident,
    result: Option<Type>,
    slot: Option<Block>,
    body: Block,
}

impl Parse for Entry {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let name = input.parse()?;
        let result = if input.parse::<Option<Token![->]>>()?.is_some() {
            Some(input.parse()?)
        } else {
            None
        };
        input.parse::<Token![:]>()?;
        let first: Block = input.parse()?;
        let (slot, body) = if input.peek(syn::token::Brace) {
            (Some(first), input.parse()?)
        } else {
            (None, first)
        };
        Ok(Entry {
            name,
            result,
            slot,
            body,
        })
    }
}

struct Comparisons {
    lhs: Type,
    rhs: Option<Type>,
    a: Ident,
    b: Ident,
    entries: Punctuated<Entry, Token![,]>,
}

impl Parse for Comparisons {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let lhs = input.parse()?;
        input.parse::<Token![,]>()?;
        let rhs = if input.peek(Token![|]) {
            None
        } else {
            let rhs = input.parse()?;
            input.parse::<Token![,]>()?;
            Some(rhs)
        };
        input.parse::<Token![|]>()?;
        let a = input.parse()?;
        input.parse::<Token![,]>()?;
        let b = input.parse()?;
        input.parse::<Token![|]>()?;
        let content;
        braced!(content in input);
        let entries = Punctuated::parse_terminated(&content)?;
        Ok(Comparisons {
            lhs,
            rhs,
            a,
            b,
            entries,
        })
    }
}

struct Model {
    is_unsafe: bool,
}

impl Model {
    fn trait_path(&self, name: &str, rhs: &Option<Type>) -> TokenStream2 {
        let name = if self.is_unsafe {
            format_ident!("{}Unsafe", name)
        } else {
            format_ident!("{}", name)
        };
        match rhs {
            Some(rhs) => quote!(::libcc2rs::#name<#rhs>),
            None => quote!(::libcc2rs::#name),
        }
    }

    fn reference(&self, ty: &TokenStream2) -> TokenStream2 {
        if self.is_unsafe {
            quote!(::libcc2rs::LvalueRefUnsafe<::libcc2rs::Const<#ty>>)
        } else {
            quote!(::libcc2rs::LvalueRef<::libcc2rs::Const<#ty>>)
        }
    }

    fn pointer(&self, operand: &Ident, ty: &TokenStream2) -> TokenStream2 {
        if self.is_unsafe {
            quote!(let #operand = #operand.as_ptr() as *const #ty;)
        } else {
            quote!(let #operand = #operand.as_pointer();)
        }
    }

    fn slot(&self, ty: &TokenStream2) -> TokenStream2 {
        if self.is_unsafe {
            quote!(*mut #ty)
        } else {
            quote!(::libcc2rs::Ptr<#ty>)
        }
    }

    fn fn_keyword(&self) -> TokenStream2 {
        if self.is_unsafe {
            quote!(unsafe fn)
        } else {
            quote!(fn)
        }
    }
}

fn expand_entry(
    model: &Model,
    comparisons: &Comparisons,
    relation: &Relation,
    trait_path: &TokenStream2,
    entry: &Entry,
) -> syn::Result<TokenStream2> {
    let (a, b) = (&comparisons.a, &comparisons.b);
    let rhs = match &comparisons.rhs {
        Some(rhs) => quote!(#rhs),
        None => quote!(Self),
    };
    let fn_keyword = model.fn_keyword();
    let ref_lhs = model.reference(&quote!(Self));
    let ref_rhs = model.reference(&rhs);
    let ptr_a = model.pointer(a, &quote!(Self));
    let ptr_b = model.pointer(b, &rhs);
    let method = format_ident!("{}", relation.name);
    let result = format_ident!("{}", relation.result);
    let body = &entry.body;
    let Some(test) = relation.test else {
        let Some(ty) = &entry.result else {
            return Err(syn::Error::new(
                entry.name.span(),
                "three_way needs -> Category",
            ));
        };
        return Ok(quote! {
            type #result = #ty;
            #fn_keyword #method(#a: #ref_lhs, #b: #ref_lhs) -> #ty {
                #ptr_a
                #ptr_b
                #body
            }
        });
    };
    let test = format_ident!("{}", test);
    let test_fn = quote! {
        #fn_keyword #test(#a: #ref_lhs, #b: #ref_rhs) -> bool {
            #ptr_a
            #ptr_b
            #body
        }
    };
    match (&entry.result, &entry.slot) {
        (None, None) => {
            let slot_ty = model.slot(&quote!(bool));
            let write = quote!(__return.write(<Self as #trait_path>::#test(#a, #b)));
            let write = if model.is_unsafe {
                quote!(unsafe { #write })
            } else {
                write
            };
            Ok(quote! {
                type #result = bool;
                #fn_keyword #method(__return: #slot_ty, #a: #ref_lhs, #b: #ref_rhs) {
                    #write
                }
                #test_fn
            })
        }
        (Some(ty), Some(slot_body)) => {
            let slot_ty = model.slot(&quote!(#ty));
            Ok(quote! {
                type #result = #ty;
                #fn_keyword #method(__return: #slot_ty, #a: #ref_lhs, #b: #ref_rhs) {
                    #ptr_a
                    #ptr_b
                    #slot_body
                }
                #test_fn
            })
        }
        _ => Err(syn::Error::new(
            entry.name.span(),
            "a relation has either no result type, or a result type and a return slot",
        )),
    }
}

fn expand_comparisons(model: &Model, comparisons: &Comparisons) -> syn::Result<TokenStream2> {
    let mut impls: Vec<(&'static str, Vec<TokenStream2>)> = Vec::new();
    for entry in &comparisons.entries {
        let Some(relation) = RELATIONS
            .iter()
            .find(|relation| entry.name == relation.name)
        else {
            return Err(syn::Error::new(entry.name.span(), "unknown comparison"));
        };
        let trait_path = model.trait_path(relation.trait_name, &comparisons.rhs);
        let item = expand_entry(model, comparisons, relation, &trait_path, entry)?;
        match impls
            .iter_mut()
            .find(|(name, _)| *name == relation.trait_name)
        {
            Some((_, items)) => items.push(item),
            None => impls.push((relation.trait_name, vec![item])),
        }
    }
    let lhs = &comparisons.lhs;
    let impls = impls.into_iter().map(|(name, items)| {
        let trait_path = model.trait_path(name, &comparisons.rhs);
        quote! {
            impl #trait_path for #lhs {
                #(#items)*
            }
        }
    });
    Ok(quote!(#(#impls)*))
}

pub fn expand(input: TokenStream, is_unsafe: bool) -> TokenStream {
    let comparisons = parse_macro_input!(input as Comparisons);
    expand_comparisons(&Model { is_unsafe }, &comparisons)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
