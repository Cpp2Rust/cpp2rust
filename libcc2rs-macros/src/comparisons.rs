// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use proc_macro::TokenStream;
use proc_macro2::{Span, TokenStream as TokenStream2};
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{Expr, ExprClosure, Ident, Pat, ReturnType, Token, Type, parse_macro_input};

struct Relation {
    method: &'static str,
    trait_name: &'static str,
    test: Option<&'static str>,
    result: &'static str,
}

const RELATIONS: &[Relation] = &[
    Relation {
        method: "equal",
        trait_name: "Cpp17EqualityComparable",
        test: Some("is_equal"),
        result: "EqualResult",
    },
    Relation {
        method: "not_equal",
        trait_name: "WeaklyEqualityComparableWith",
        test: Some("is_not_equal"),
        result: "NotEqualResult",
    },
    Relation {
        method: "less",
        trait_name: "LessThanComparable",
        test: Some("is_less"),
        result: "Result",
    },
    Relation {
        method: "greater",
        trait_name: "PartiallyOrderedWith",
        test: Some("is_greater"),
        result: "GreaterResult",
    },
    Relation {
        method: "less_equal",
        trait_name: "PartiallyOrderedWith",
        test: Some("is_less_equal"),
        result: "LessEqualResult",
    },
    Relation {
        method: "greater_equal",
        trait_name: "PartiallyOrderedWith",
        test: Some("is_greater_equal"),
        result: "GreaterEqualResult",
    },
    Relation {
        method: "three_way",
        trait_name: "ThreeWayComparable",
        test: None,
        result: "Category",
    },
];

// method = |params| [-> T] body
struct Entry {
    method: Ident,
    params: Vec<Ident>,
    result: Option<Type>,
    body: Expr,
}

fn parse_entry(expr: Expr) -> syn::Result<Entry> {
    let error = |tokens: &dyn quote::ToTokens| {
        syn::Error::new_spanned(tokens, "expected `method = |params| body`")
    };
    let Expr::Assign(assign) = expr else {
        return Err(error(&expr));
    };
    let Expr::Path(path) = &*assign.left else {
        return Err(error(&assign));
    };
    let Some(method) = path.path.get_ident().cloned() else {
        return Err(error(&assign));
    };
    let Expr::Closure(ExprClosure {
        inputs,
        output,
        body,
        ..
    }) = *assign.right
    else {
        return Err(error(&method));
    };
    let params = inputs
        .iter()
        .map(|input| match input {
            Pat::Ident(pat) => Ok(pat.ident.clone()),
            _ => Err(error(input)),
        })
        .collect::<syn::Result<_>>()?;
    let result = match output {
        ReturnType::Default => None,
        ReturnType::Type(_, ty) => Some(*ty),
    };
    Ok(Entry {
        method,
        params,
        result,
        body: *body,
    })
}

struct Comparisons {
    lhs: Type,
    rhs: Option<Type>,
    entries: Vec<Entry>,
}

impl Parse for Comparisons {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let lhs = input.parse()?;
        input.parse::<Token![,]>()?;
        let rhs = if input.peek(Ident) && input.peek2(Token![=]) {
            None
        } else {
            let rhs = input.parse()?;
            input.parse::<Token![,]>()?;
            Some(rhs)
        };
        let entries = Punctuated::<Expr, Token![,]>::parse_terminated(input)?
            .into_iter()
            .map(parse_entry)
            .collect::<syn::Result<_>>()?;
        Ok(Comparisons { lhs, rhs, entries })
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

struct Expander<'a> {
    model: Model,
    comparisons: &'a Comparisons,
}

impl Expander<'_> {
    fn rhs(&self) -> TokenStream2 {
        match &self.comparisons.rhs {
            Some(rhs) => quote!(#rhs),
            None => quote!(Self),
        }
    }

    fn entry(&self, method: &str) -> Option<&Entry> {
        self.comparisons
            .entries
            .iter()
            .find(|entry| entry.method == method)
    }

    // fn method([slot,] a, b) [-> result] { body }, the operands a and b
    // pointers to the compared objects.
    fn function(
        &self,
        entry: &Entry,
        slot: Option<&Type>,
        rhs: &TokenStream2,
    ) -> syn::Result<TokenStream2> {
        let operands = if slot.is_some() { 3 } else { 2 };
        if entry.params.len() != operands {
            return Err(syn::Error::new(
                entry.method.span(),
                format!("expected {operands} parameters"),
            ));
        }
        let (a, b) = (&entry.params[operands - 2], &entry.params[operands - 1]);
        let fn_keyword = self.model.fn_keyword();
        let ref_lhs = self.model.reference(&quote!(Self));
        let ref_rhs = self.model.reference(rhs);
        let ptr_a = self.model.pointer(a, &quote!(Self));
        let ptr_b = self.model.pointer(b, rhs);
        let method = &entry.method;
        let body = &entry.body;
        let (slot_param, output) = match (slot, &entry.result) {
            (Some(ty), _) => {
                let slot = &entry.params[0];
                let slot_ty = self.model.slot(&quote!(#ty));
                (quote!(#slot: #slot_ty,), quote!())
            }
            (None, Some(ty)) => (quote!(), quote!(-> #ty)),
            (None, None) => (quote!(), quote!(-> bool)),
        };
        Ok(quote! {
            #fn_keyword #method(#slot_param #a: #ref_lhs, #b: #ref_rhs) #output {
                #ptr_a
                #ptr_b
                #body
            }
        })
    }

    fn relation(
        &self,
        relation: &Relation,
        trait_path: &TokenStream2,
    ) -> syn::Result<Option<TokenStream2>> {
        let result = format_ident!("{}", relation.result);
        let method = self.entry(relation.method);
        let Some(test) = relation.test else {
            let Some(method) = method else {
                return Ok(None);
            };
            let Some(ty) = &method.result else {
                return Err(syn::Error::new(
                    method.method.span(),
                    "expected -> Category",
                ));
            };
            let function = self.function(method, None, &quote!(Self))?;
            return Ok(Some(quote! {
                type #result = #ty;
                #function
            }));
        };
        let Some(test) = self.entry(test) else {
            return match method {
                Some(method) => Err(syn::Error::new(method.method.span(), "missing its test")),
                None => Ok(None),
            };
        };
        let rhs = self.rhs();
        let test_fn = self.function(test, None, &rhs)?;
        let Some(method) = method else {
            let fn_keyword = self.model.fn_keyword();
            let method = format_ident!("{}", relation.method);
            let test = &test.method;
            let ref_lhs = self.model.reference(&quote!(Self));
            let ref_rhs = self.model.reference(&rhs);
            let slot_ty = self.model.slot(&quote!(bool));
            let (slot, a, b) = (
                Ident::new("__return", Span::call_site()),
                Ident::new("__lhs", Span::call_site()),
                Ident::new("__rhs", Span::call_site()),
            );
            let write = quote!(#slot.write(<Self as #trait_path>::#test(#a, #b)));
            let write = if self.model.is_unsafe {
                quote!(unsafe { #write })
            } else {
                write
            };
            return Ok(Some(quote! {
                type #result = bool;
                #fn_keyword #method(#slot: #slot_ty, #a: #ref_lhs, #b: #ref_rhs) {
                    #write
                }
                #test_fn
            }));
        };
        let Some(ty) = &method.result else {
            return Err(syn::Error::new(method.method.span(), "expected -> Result"));
        };
        let method_fn = self.function(method, Some(ty), &rhs)?;
        Ok(Some(quote! {
            type #result = #ty;
            #method_fn
            #test_fn
        }))
    }

    fn expand(&self) -> syn::Result<TokenStream2> {
        for entry in &self.comparisons.entries {
            if !RELATIONS.iter().any(|relation| {
                entry.method == relation.method
                    || relation.test.is_some_and(|test| entry.method == test)
            }) {
                return Err(syn::Error::new(entry.method.span(), "unknown comparison"));
            }
        }
        let mut impls: Vec<(&'static str, Vec<TokenStream2>)> = Vec::new();
        for relation in RELATIONS {
            let trait_path = self
                .model
                .trait_path(relation.trait_name, &self.comparisons.rhs);
            let Some(item) = self.relation(relation, &trait_path)? else {
                continue;
            };
            match impls
                .iter_mut()
                .find(|(name, _)| *name == relation.trait_name)
            {
                Some((_, items)) => items.push(item),
                None => impls.push((relation.trait_name, vec![item])),
            }
        }
        let lhs = &self.comparisons.lhs;
        let impls = impls.into_iter().map(|(name, items)| {
            let trait_path = self.model.trait_path(name, &self.comparisons.rhs);
            quote! {
                impl #trait_path for #lhs {
                    #(#items)*
                }
            }
        });
        Ok(quote!(#(#impls)*))
    }
}

pub fn expand(input: TokenStream, is_unsafe: bool) -> TokenStream {
    let comparisons = parse_macro_input!(input as Comparisons);
    Expander {
        model: Model { is_unsafe },
        comparisons: &comparisons,
    }
    .expand()
    .unwrap_or_else(syn::Error::into_compile_error)
    .into()
}
