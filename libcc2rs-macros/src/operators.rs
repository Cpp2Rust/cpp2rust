// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use proc_macro::TokenStream;
use proc_macro2::{Span, TokenStream as TokenStream2};
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{Expr, ExprClosure, Generics, Ident, Pat, ReturnType, Token, Type, parse_macro_input};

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
        trait_name: "NotEqualComparable",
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
        trait_name: "GreaterThanComparable",
        test: Some("is_greater"),
        result: "GreaterResult",
    },
    Relation {
        method: "less_equal",
        trait_name: "LessEqualComparable",
        test: Some("is_less_equal"),
        result: "LessEqualResult",
    },
    Relation {
        method: "greater_equal",
        trait_name: "GreaterEqualComparable",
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

#[derive(Clone, Copy, PartialEq)]
enum Operand {
    Const,
    Mut,
}

struct Operator {
    method: &'static str,
    trait_name: &'static str,
    result: &'static str,
    lhs: Operand,
    is_binary: bool,
    is_slot: bool,
}

macro_rules! operators {
    ($($method:literal, $trait_name:literal, $result:literal, $lhs:ident, $is_binary:literal,
       $is_slot:literal;)*) => {
        &[$(Operator {
            method: $method,
            trait_name: $trait_name,
            result: $result,
            lhs: Operand::$lhs,
            is_binary: $is_binary,
            is_slot: $is_slot,
        },)*]
    };
}

const OPERATORS: &[Operator] = operators!(
    "indirection", "Indirection", "IndirectionResult", Const, false, false;
    "class_member_access", "ClassMemberAccess", "ClassMemberAccessResult", Const, false, false;
    "address_of", "AddressOf", "AddressOfResult", Const, false, false;
    "unary_plus", "UnaryPlus", "UnaryPlusResult", Const, false, true;
    "unary_minus", "UnaryMinus", "UnaryMinusResult", Const, false, true;
    "bitwise_not", "BitwiseNot", "BitwiseNotResult", Const, false, true;
    "logical_not", "LogicalNot", "LogicalNotResult", Const, false, false;
    "prefix_increment", "PrefixIncrement", "PrefixIncrementResult", Mut, false, false;
    "postfix_increment", "PostfixIncrement", "PostfixIncrementResult", Mut, false, true;
    "prefix_decrement", "PrefixDecrement", "PrefixDecrementResult", Mut, false, false;
    "postfix_decrement", "PostfixDecrement", "PostfixDecrementResult", Mut, false, true;
    "multiplication", "Multiplication", "MultiplicationResult", Const, true, true;
    "division", "Division", "DivisionResult", Const, true, true;
    "remainder", "Remainder", "RemainderResult", Const, true, true;
    "addition", "Addition", "AdditionResult", Const, true, true;
    "subtraction", "Subtraction", "SubtractionResult", Const, true, true;
    "left_shift", "LeftShift", "LeftShiftResult", Const, true, true;
    "right_shift", "RightShift", "RightShiftResult", Const, true, true;
    "bitwise_and", "BitwiseAnd", "BitwiseAndResult", Const, true, true;
    "bitwise_xor", "BitwiseXor", "BitwiseXorResult", Const, true, true;
    "bitwise_or", "BitwiseOr", "BitwiseOrResult", Const, true, true;
    "logical_and", "LogicalAnd", "LogicalAndResult", Const, true, false;
    "logical_or", "LogicalOr", "LogicalOrResult", Const, true, false;
    "comma", "Comma", "CommaResult", Const, true, false;
    "pointer_to_member", "PointerToMember", "PointerToMemberResult", Const, true, false;
    "subscripting", "Subscripting", "SubscriptingResult", Const, true, false;
    "multiplication_assignment", "MultiplicationAssignment", "MultiplicationAssignmentResult", Mut, true, false;
    "division_assignment", "DivisionAssignment", "DivisionAssignmentResult", Mut, true, false;
    "remainder_assignment", "RemainderAssignment", "RemainderAssignmentResult", Mut, true, false;
    "addition_assignment", "AdditionAssignment", "AdditionAssignmentResult", Mut, true, false;
    "subtraction_assignment", "SubtractionAssignment", "SubtractionAssignmentResult", Mut, true, false;
    "left_shift_assignment", "LeftShiftAssignment", "LeftShiftAssignmentResult", Mut, true, false;
    "right_shift_assignment", "RightShiftAssignment", "RightShiftAssignmentResult", Mut, true, false;
    "bitwise_and_assignment", "BitwiseAndAssignment", "BitwiseAndAssignmentResult", Mut, true, false;
    "bitwise_xor_assignment", "BitwiseXorAssignment", "BitwiseXorAssignmentResult", Mut, true, false;
    "bitwise_or_assignment", "BitwiseOrAssignment", "BitwiseOrAssignmentResult", Mut, true, false;
);

// method = |params| [-> T] body
struct Entry {
    method: Ident,
    params: Vec<Ident>,
    types: Vec<Option<Type>>,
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
    let (params, types) = inputs
        .iter()
        .map(|input| match input {
            Pat::Ident(pat) => Ok((pat.ident.clone(), None)),
            Pat::Type(typed) => match &*typed.pat {
                Pat::Ident(pat) => Ok((pat.ident.clone(), Some((*typed.ty).clone()))),
                _ => Err(error(input)),
            },
            _ => Err(error(input)),
        })
        .collect::<syn::Result<Vec<_>>>()?
        .into_iter()
        .unzip();
    let result = match output {
        ReturnType::Default => None,
        ReturnType::Type(_, ty) => Some(*ty),
    };
    Ok(Entry {
        method,
        params,
        types,
        result,
        body: *body,
    })
}

fn block_contents(body: &Expr) -> TokenStream2 {
    match body {
        Expr::Block(block) if block.attrs.is_empty() && block.label.is_none() => {
            let stmts = &block.block.stmts;
            quote!(#(#stmts)*)
        }
        _ => quote!(#body),
    }
}

struct Operators {
    generics: Generics,
    lhs: Type,
    rhs: Option<Type>,
    entries: Vec<Entry>,
}

impl Parse for Operators {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let generics = if input.peek(Token![<]) {
            input.parse()?
        } else {
            Generics::default()
        };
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
        Ok(Operators {
            generics,
            lhs,
            rhs,
            entries,
        })
    }
}

struct Model {
    is_unsafe: bool,
}

fn is_const(ty: &Type) -> bool {
    let Type::Path(path) = ty else {
        return false;
    };
    let Some(segment) = path.path.segments.last() else {
        return false;
    };
    let syn::PathArguments::AngleBracketed(args) = &segment.arguments else {
        return false;
    };
    matches!(args.args.first(), Some(syn::GenericArgument::Type(Type::Path(inner)))
        if inner.path.segments.last().is_some_and(|segment| segment.ident == "Const"))
}

impl Model {
    fn trait_path(&self, name: &str, rhs: &Option<Type>, form: &Option<Form>) -> TokenStream2 {
        let name = if self.is_unsafe {
            format_ident!("{}Unsafe", name)
        } else {
            format_ident!("{}", name)
        };
        match (form, rhs) {
            (
                Some(Form {
                    lhs,
                    rhs: Some(rhs_ref),
                }),
                _,
            ) => {
                let bare = match rhs {
                    Some(rhs) => quote!(#rhs),
                    None => quote!(Self),
                };
                quote!(::libcc2rs::#name<#bare, #lhs, #rhs_ref>)
            }
            (Some(Form { lhs, rhs: None }), _) => quote!(::libcc2rs::#name<#lhs>),
            (None, Some(rhs)) => quote!(::libcc2rs::#name<#rhs>),
            (None, None) => quote!(::libcc2rs::#name),
        }
    }

    fn reference(&self, ty: &TokenStream2, operand: Operand) -> TokenStream2 {
        let ty = match operand {
            Operand::Const => quote!(::libcc2rs::Const<#ty>),
            Operand::Mut => quote!(#ty),
        };
        if self.is_unsafe {
            quote!(::libcc2rs::LvalueRefUnsafe<#ty>)
        } else {
            quote!(::libcc2rs::LvalueRef<#ty>)
        }
    }

    fn pointer(&self, operand: &Ident, ty: &TokenStream2, kind: Operand) -> TokenStream2 {
        match (self.is_unsafe, kind) {
            (true, Operand::Const) => quote!(let #operand = #operand.as_ptr() as *const #ty;),
            (true, Operand::Mut) => quote!(let #operand = #operand.as_ptr().cast::<#ty>();),
            (false, Operand::Const) => quote!(let #operand = #operand.const_cast();),
            (false, Operand::Mut) => quote!(let #operand = #operand.as_pointer();),
        }
    }

    fn operand(
        &self,
        name: &Ident,
        declared: Option<&Type>,
        ty: &TokenStream2,
        kind: Operand,
    ) -> (TokenStream2, TokenStream2) {
        match declared {
            Some(declared) => {
                let kind = if is_const(declared) {
                    Operand::Const
                } else {
                    Operand::Mut
                };
                (quote!(#declared), self.pointer(name, ty, kind))
            }
            None => (self.reference(ty, kind), self.pointer(name, ty, kind)),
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

#[derive(Clone)]
struct Form {
    lhs: TokenStream2,
    rhs: Option<TokenStream2>,
}

impl Form {
    fn key(form: &Option<Form>) -> String {
        match form {
            Some(Form { lhs, rhs }) => format!("{lhs} {}", rhs.clone().unwrap_or_default()),
            None => String::new(),
        }
    }

    fn of(entry: &Entry, operands: &[Option<Type>]) -> syn::Result<Option<Form>> {
        if operands.iter().all(Option::is_none) {
            return Ok(None);
        }
        let Some(lhs) = &operands[0] else {
            return Err(syn::Error::new(
                entry.method.span(),
                "expected the operand types",
            ));
        };
        let rhs = match operands.get(1) {
            Some(Some(rhs)) => Some(quote!(#rhs)),
            Some(None) => {
                return Err(syn::Error::new(
                    entry.method.span(),
                    "expected the operand types",
                ));
            }
            None => None,
        };
        Ok(Some(Form {
            lhs: quote!(#lhs),
            rhs,
        }))
    }
}

struct Expander<'a> {
    model: Model,
    operators: &'a Operators,
}

impl Expander<'_> {
    fn rhs(&self) -> TokenStream2 {
        match &self.operators.rhs {
            Some(rhs) => quote!(#rhs),
            None => quote!(Self),
        }
    }

    fn entry(&self, method: &str) -> Option<&Entry> {
        self.operators
            .entries
            .iter()
            .find(|entry| entry.method == method)
    }

    fn function(
        &self,
        entry: &Entry,
        slot: Option<&Type>,
        rhs: &TokenStream2,
    ) -> syn::Result<(Option<Form>, TokenStream2)> {
        let operands = if slot.is_some() { 3 } else { 2 };
        if entry.params.len() != operands {
            return Err(syn::Error::new(
                entry.method.span(),
                format!("expected {operands} parameters"),
            ));
        }
        let (a, b) = (&entry.params[operands - 2], &entry.params[operands - 1]);
        let form = Form::of(entry, &entry.types[operands - 2..])?;
        let fn_keyword = self.model.fn_keyword();
        let (ref_lhs, ptr_a) = self.model.operand(
            a,
            entry.types[operands - 2].as_ref(),
            &quote!(Self),
            Operand::Const,
        );
        let (ref_rhs, ptr_b) =
            self.model
                .operand(b, entry.types[operands - 1].as_ref(), rhs, Operand::Const);
        let method = &entry.method;
        let body = block_contents(&entry.body);
        let (slot_param, output) = match (slot, &entry.result) {
            (Some(ty), _) => {
                let slot = &entry.params[0];
                let slot_ty = self.model.slot(&quote!(#ty));
                (quote!(#slot: #slot_ty,), quote!())
            }
            (None, Some(ty)) => (quote!(), quote!(-> #ty)),
            (None, None) => (quote!(), quote!(-> bool)),
        };
        Ok((
            form,
            quote! {
                #fn_keyword #method(#slot_param #a: #ref_lhs, #b: #ref_rhs) #output {
                    #ptr_a
                    #ptr_b
                    #body
                }
            },
        ))
    }

    fn relation(&self, relation: &Relation) -> syn::Result<Option<(Option<Form>, TokenStream2)>> {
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
            let (form, function) = self.function(method, None, &quote!(Self))?;
            return Ok(Some((
                form,
                quote! {
                    type #result = #ty;
                    #function
                },
            )));
        };
        let Some(test) = self.entry(test) else {
            return match method {
                Some(method) => Err(syn::Error::new(method.method.span(), "missing its test")),
                None => Ok(None),
            };
        };
        let rhs = self.rhs();
        let (form, test_fn) = self.function(test, None, &rhs)?;
        let trait_path = self
            .model
            .trait_path(relation.trait_name, &self.operators.rhs, &form);
        let Some(method) = method else {
            let fn_keyword = self.model.fn_keyword();
            let method = format_ident!("{}", relation.method);
            let test = &test.method;
            let (ref_lhs, ref_rhs) = match &form {
                Some(Form {
                    lhs,
                    rhs: Some(rhs),
                }) => (lhs.clone(), rhs.clone()),
                _ => (
                    self.model.reference(&quote!(Self), Operand::Const),
                    self.model.reference(&rhs, Operand::Const),
                ),
            };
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
            return Ok(Some((
                form,
                quote! {
                    type #result = bool;
                    #fn_keyword #method(#slot: #slot_ty, #a: #ref_lhs, #b: #ref_rhs) {
                        #write
                    }
                    #test_fn
                },
            )));
        };
        let Some(ty) = &method.result else {
            return Err(syn::Error::new(method.method.span(), "expected -> Result"));
        };
        let (method_form, method_fn) = self.function(method, Some(ty), &rhs)?;
        if Form::key(&method_form) != Form::key(&form) {
            return Err(syn::Error::new(
                method.method.span(),
                "expected the operand types of its test",
            ));
        }
        Ok(Some((
            form,
            quote! {
                type #result = #ty;
                #method_fn
                #test_fn
            },
        )))
    }

    fn operator(&self, operator: &Operator) -> syn::Result<Option<(Option<Form>, TokenStream2)>> {
        let Some(entry) = self.entry(operator.method) else {
            return Ok(None);
        };
        let operands = usize::from(operator.is_binary) + usize::from(operator.is_slot) + 1;
        if entry.params.len() != operands {
            return Err(syn::Error::new(
                entry.method.span(),
                format!("expected {operands} parameters"),
            ));
        }
        if !operator.is_binary && self.operators.rhs.is_some() {
            return Err(syn::Error::new(
                entry.method.span(),
                "a unary operator has no right operand",
            ));
        }
        let Some(ty) = &entry.result else {
            return Err(syn::Error::new(entry.method.span(), "expected -> Result"));
        };
        let fn_keyword = self.model.fn_keyword();
        let first = usize::from(operator.is_slot);
        let form = Form::of(entry, &entry.types[first..])?;
        let (slot_param, output) = if operator.is_slot {
            let slot = &entry.params[0];
            let slot_ty = self.model.slot(&quote!(#ty));
            (quote!(#slot: #slot_ty,), quote!())
        } else {
            (quote!(), quote!(-> #ty))
        };
        let a = &entry.params[first];
        let (ref_a, ptr_a) =
            self.model
                .operand(a, entry.types[first].as_ref(), &quote!(Self), operator.lhs);
        let (param_b, ptr_b) = if operator.is_binary {
            let b = &entry.params[first + 1];
            let rhs = self.rhs();
            let (ref_b, ptr_b) =
                self.model
                    .operand(b, entry.types[first + 1].as_ref(), &rhs, Operand::Const);
            (quote!(, #b: #ref_b), ptr_b)
        } else {
            (quote!(), quote!())
        };
        let method = &entry.method;
        let body = block_contents(&entry.body);
        let result = format_ident!("{}", operator.result);
        Ok(Some((
            form,
            quote! {
                type #result = #ty;
                #fn_keyword #method(#slot_param #a: #ref_a #param_b) #output {
                    #ptr_a
                    #ptr_b
                    #body
                }
            },
        )))
    }

    fn expand(&self) -> syn::Result<TokenStream2> {
        for entry in &self.operators.entries {
            if !RELATIONS.iter().any(|relation| {
                entry.method == relation.method
                    || relation.test.is_some_and(|test| entry.method == test)
            }) && !OPERATORS
                .iter()
                .any(|operator| entry.method == operator.method)
            {
                return Err(syn::Error::new(entry.method.span(), "unknown operator"));
            }
        }
        let mut impls: Vec<(&'static str, Option<Form>, Vec<TokenStream2>)> = Vec::new();
        let mut add = |name: &'static str, form: Option<Form>, item: TokenStream2| {
            let key = Form::key(&form);
            match impls
                .iter_mut()
                .find(|(other, other_form, _)| *other == name && Form::key(other_form) == key)
            {
                Some((_, _, items)) => items.push(item),
                None => impls.push((name, form, vec![item])),
            }
        };
        for relation in RELATIONS {
            if let Some((form, item)) = self.relation(relation)? {
                add(relation.trait_name, form, item);
            }
        }
        for operator in OPERATORS {
            if let Some((form, item)) = self.operator(operator)? {
                add(operator.trait_name, form, item);
            }
        }
        let lhs = &self.operators.lhs;
        let (impl_generics, _, where_clause) = self.operators.generics.split_for_impl();
        let impls = impls.into_iter().map(|(name, form, items)| {
            let trait_path = self.model.trait_path(name, &self.operators.rhs, &form);
            quote! {
                impl #impl_generics #trait_path for #lhs #where_clause {
                    #(#items)*
                }
            }
        });
        Ok(quote!(#(#impls)*))
    }
}

pub fn expand(input: TokenStream, is_unsafe: bool) -> TokenStream {
    let operators = parse_macro_input!(input as Operators);
    Expander {
        model: Model { is_unsafe },
        operators: &operators,
    }
    .expand()
    .unwrap_or_else(syn::Error::into_compile_error)
    .into()
}
