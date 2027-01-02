// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use cfg_expr::Expression;
use cfg_expr::expr::{Predicate, TargetPredicate};
use ra_ap_syntax::ast::{
    HasArgList, HasAttrs, HasGenericArgs, HasGenericParams, HasLoopBody, HasName, HasTypeBounds,
};
use ra_ap_syntax::{AstNode, SyntaxKind, ast, match_ast};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::ir::{
    Access, BodyFragment, Bound, BoundArg, DefaultedType, Elems, ElemsKind, FileIr, FnIr,
    GenericCallInner, MethodCallInner, Model, PlaceholderInner, RefExprInner, ReferenceMarker,
    RuleIr, RulesIR, TypeInfo, TypeIr,
};

/// Classify a type AST node as refcount pointer (`Ptr<T>`), unsafe pointer
/// (`*mut T`, `*const T`), or neither. References (`&T`, `&mut T`) are
/// classified based on their referent.
fn pointer_flags(ty: &ast::Type) -> (bool, bool) {
    let flags = match ty {
        ast::Type::PtrType(_) => (false, true),
        ast::Type::PathType(path) => {
            let is_ptr = path
                .path()
                .and_then(|p| p.segment())
                .and_then(|s| s.name_ref())
                .is_some_and(|name| name.text() == "Ptr");
            (is_ptr, false)
        }
        ast::Type::RefType(r) => r
            .ty()
            .map(|inner| pointer_flags(&inner))
            .unwrap_or_default(),
        _ => (false, false),
    };
    assert!(
        !(flags.0 && flags.1),
        "type cannot be both refcount and unsafe pointer"
    );
    flags
}

fn path_segment(ty: &ast::Type) -> Option<(String, ast::PathSegment)> {
    let ast::Type::PathType(path) = ty else {
        return None;
    };
    let segment = path.path()?.segment()?;
    Some((segment.name_ref()?.text().to_string(), segment))
}

fn reference_marker(ty: &ast::Type) -> Option<ReferenceMarker> {
    let (name, segment) = path_segment(ty)?;
    let of_const = || {
        segment
            .generic_arg_list()
            .and_then(|args| args.generic_args().next())
            .and_then(|arg| match arg {
                ast::GenericArg::TypeArg(arg) => arg.ty(),
                _ => None,
            })
            .and_then(|object| path_segment(&object))
            .is_some_and(|(object, _)| object == "Const")
    };
    match name.as_str() {
        "LvalueRef" | "LvalueRefUnsafe" if of_const() => Some(ReferenceMarker::LvalueConst),
        "LvalueRef" | "LvalueRefUnsafe" => Some(ReferenceMarker::Lvalue),
        "RvalueRef" | "RvalueRefUnsafe" if of_const() => Some(ReferenceMarker::RvalueConst),
        "RvalueRef" | "RvalueRefUnsafe" => Some(ReferenceMarker::Rvalue),
        _ => None,
    }
}

fn is_parameter_object(ty: &ast::Type) -> bool {
    path_segment(ty)
        .is_some_and(|(name, _)| name == "ParameterObject" || name == "ParameterObjectUnsafe")
}

fn defaulted_types(ty: &ast::Type, generic_names: &[String]) -> Vec<DefaultedType> {
    let Some((_, segment)) = path_segment(ty) else {
        return Vec::new();
    };
    let Some(list) = segment.generic_arg_list() else {
        return Vec::new();
    };
    let args: Vec<ast::GenericArg> = list.generic_args().collect();
    let generic_of = |arg: &ast::GenericArg| -> Option<i32> {
        let ast::GenericArg::TypeArg(arg) = arg else {
            return None;
        };
        let name = type_text(&arg.ty()?);
        if !generic_names.contains(&name) {
            return None;
        }
        name.strip_prefix('T')?.parse().ok()
    };
    let start = ty.syntax().text_range().start();
    let list_start = usize::from(list.syntax().text_range().start() - start);
    let text = ty.syntax().text().to_string();
    let prefix = text[..list_start].trim_end();
    let mut defaulted = Vec::new();
    let mut generics = Vec::new();
    for kept in (0..args.len()).rev() {
        let Some(generic) = generic_of(&args[kept]) else {
            break;
        };
        generics.push(generic);
        let remaining: Vec<String> = args[..kept]
            .iter()
            .map(|arg| arg.syntax().text().to_string())
            .collect();
        let ty = if remaining.is_empty() {
            prefix.to_string()
        } else {
            format!("{}<{}>", prefix, remaining.join(", "))
        };
        defaulted.push(DefaultedType {
            generics: generics.clone(),
            ty,
        });
    }
    defaulted
}

fn generic_args(segment: &ast::PathSegment) -> Vec<BoundArg> {
    segment
        .generic_arg_list()
        .into_iter()
        .flat_map(|args| args.generic_args())
        .map(|arg| match arg {
            ast::GenericArg::TypeArg(arg) => arg
                .ty()
                .map(|ty| bound_arg(&ty))
                .unwrap_or_else(|| BoundArg::Other(arg.syntax().text().to_string())),
            ast::GenericArg::AssocTypeArg(arg) => match (arg.name_ref(), arg.ty()) {
                (Some(name), Some(ty)) => BoundArg::Assoc {
                    name: name.text().to_string(),
                    ty: Box::new(bound_arg(&ty)),
                },
                _ => BoundArg::Other(arg.syntax().text().to_string()),
            },
            arg => BoundArg::Other(arg.syntax().text().to_string()),
        })
        .collect()
}

fn extract_bounds(self_type: &BoundArg, tbl: Option<ast::TypeBoundList>) -> Vec<Bound> {
    tbl.into_iter()
        .flat_map(|tbl| tbl.bounds())
        .filter(|b| b.lifetime().is_none())
        .map(|b| {
            let segment = match b.ty() {
                Some(ast::Type::PathType(path)) => path.path().and_then(|p| p.segment()),
                _ => None,
            };
            let Some(segment) = segment else {
                return Bound {
                    self_type: self_type.clone(),
                    trait_name: b.syntax().text().to_string(),
                    args: Vec::new(),
                };
            };
            Bound {
                self_type: self_type.clone(),
                trait_name: segment
                    .name_ref()
                    .map(|name| name.text().to_string())
                    .unwrap_or_default(),
                args: generic_args(&segment),
            }
        })
        .collect()
}

fn bound_arg(ty: &ast::Type) -> BoundArg {
    let other = || BoundArg::Other(type_text(ty));
    match ty {
        ast::Type::TupleType(tuple) => {
            BoundArg::Tuple(tuple.fields().map(|ty| bound_arg(&ty)).collect())
        }
        ast::Type::PathType(path) => {
            let Some(path) = path.path() else {
                return other();
            };
            let Some(segment) = path.segment() else {
                return other();
            };
            let Some(name) = segment.name_ref() else {
                return other();
            };
            let name = name.text().to_string();
            let Some(qualifier) = path.qualifier() else {
                if segment.generic_arg_list().is_none()
                    && let Some(n) = name.strip_prefix('T').and_then(|n| n.parse().ok())
                {
                    return BoundArg::Generic(n);
                }
                return BoundArg::Path {
                    args: generic_args(&segment),
                    name,
                };
            };
            let projection = qualifier
                .segment()
                .filter(|_| qualifier.qualifier().is_none())
                .and_then(|qualifier| match qualifier.kind()? {
                    ast::PathSegmentKind::Type {
                        type_ref: Some(self_type),
                        trait_ref: Some(trait_ref),
                    } => {
                        let trait_name =
                            trait_ref.path()?.segment()?.name_ref()?.text().to_string();
                        Some(BoundArg::Projection {
                            self_type: Box::new(bound_arg(&self_type)),
                            trait_name,
                            name: name.clone(),
                        })
                    }
                    _ => None,
                });
            projection.unwrap_or_else(other)
        }
        _ => other(),
    }
}

/// The text of a type without its lifetimes, which only matter to rustc when
/// it checks the rule.
fn type_text(ty: &ast::Type) -> String {
    let mut text = String::new();
    let mut skip_space = false;
    for token in ty
        .syntax()
        .descendants_with_tokens()
        .filter_map(|element| element.into_token())
    {
        if token.kind() == SyntaxKind::LIFETIME_IDENT {
            skip_space = true;
            continue;
        }
        if !(skip_space && token.kind() == SyntaxKind::WHITESPACE) {
            text.push_str(token.text());
        }
        skip_space = false;
    }
    text
}

fn elems(ty: &ast::Type) -> Option<Elems> {
    match ty {
        ast::Type::ArrayType(array) => Some(Elems {
            kind: ElemsKind::Array,
            ty: array.ty()?.syntax().text().to_string(),
        }),
        ast::Type::PathType(path) => {
            let segment = path.path()?.segment()?;
            let ast::GenericArg::TypeArg(arg) =
                segment.generic_arg_list()?.generic_args().next()?
            else {
                return None;
            };
            match (segment.name_ref()?.text().as_str(), arg.ty()?) {
                ("Vec", elem) => Some(Elems {
                    kind: ElemsKind::Vec,
                    ty: elem.syntax().text().to_string(),
                }),
                ("Box", ast::Type::SliceType(slice)) => Some(Elems {
                    kind: ElemsKind::Array,
                    ty: slice.ty()?.syntax().text().to_string(),
                }),
                _ => None,
            }
        }
        _ => None,
    }
}

fn is_va_args_type(ty: &ast::Type) -> bool {
    if let ast::Type::PathType(boxed) = ty
        && let Some(segment) = boxed.path().and_then(|p| p.segment())
        && segment.name_ref().is_some_and(|name| name.text() == "Box")
        && let Some(ast::GenericArg::TypeArg(arg)) = segment
            .generic_arg_list()
            .and_then(|args| args.generic_args().next())
        && let Some(ast::Type::SliceType(slice)) = arg.ty()
    {
        return matches!(slice.ty(), Some(ast::Type::PathType(path))
                if path
                    .path()
                    .and_then(|p| p.segment())
                    .and_then(|s| s.name_ref())
                    .is_some_and(|name| name.text() == "VaArg"));
    }
    false
}

fn cfg_matches_host(fn_item: &ast::Fn) -> bool {
    for attr in fn_item.attrs() {
        let Some(meta) = attr.meta() else { continue };
        let Some(path) = meta.path() else { continue };
        if path.syntax().text() != "cfg" {
            continue;
        }
        let meta_text = meta.syntax().text().to_string();
        let expr = Expression::parse(&meta_text)
            .unwrap_or_else(|e| panic!("failed to parse `{meta_text}`: {e}"));
        let matches = expr.eval(|pred| match pred {
            Predicate::Target(TargetPredicate::Os(os)) => match os.as_str() {
                "linux" => cfg!(target_os = "linux"),
                "macos" => cfg!(target_os = "macos"),
                other => panic!("unsupported target_os in cfg: {other}"),
            },
            Predicate::Target(TargetPredicate::Arch(arch)) => match arch.as_str() {
                "x86_64" => cfg!(target_arch = "x86_64"),
                "x86" => cfg!(target_arch = "x86"),
                other => panic!("unsupported target_arch in cfg: {other}"),
            },
            _ => panic!("unsupported cfg predicate in `{meta_text}`"),
        });
        if !matches {
            return false;
        }
    }
    true
}

/// The tokens of a node, apart from whitespace and comments.
fn tokens(node: &ra_ap_syntax::SyntaxNode) -> Vec<String> {
    node.descendants_with_tokens()
        .filter_map(|element| element.into_token())
        .filter(|token| !token.kind().is_trivia())
        .map(|token| token.text().to_string())
        .collect()
}

pub struct SyntacticAnalysis;

impl SyntacticAnalysis {
    pub fn run(rule_dir: &Path) -> RulesIR {
        let [refcount_ir, unsafe_ir] = Self::collect_rule_files(rule_dir).map(|opt| {
            opt.map(|f| Self::parse_rule_file(&std::fs::read_to_string(&f).unwrap(), &f))
        });

        if let [Some(refcount), Some(unsafe_)] = Self::collect_rule_files(rule_dir) {
            Self::check_duplicates(&refcount, &unsafe_);
        }

        RulesIR {
            dir: rule_dir.to_path_buf(),
            refcount_ir,
            unsafe_ir,
        }
    }

    /// The refcount model uses the rules of the unsafe model that it does not
    /// have, so it must not repeat them. Those of types derive the traits of
    /// each model.
    fn check_duplicates(refcount: &Path, unsafe_: &Path) {
        let [refcount_rules, unsafe_rules] = [refcount, unsafe_].map(|path| {
            let source = std::fs::read_to_string(path).unwrap();
            ra_ap_syntax::SourceFile::parse(&source, ra_ap_syntax::Edition::Edition2024)
                .tree()
                .syntax()
                .descendants()
                .filter_map(ast::Fn::cast)
                .filter(cfg_matches_host)
                .filter_map(|rule| Some((rule.name()?.text().to_string(), tokens(rule.syntax()))))
                .collect::<BTreeMap<_, _>>()
        });
        let duplicates: Vec<_> = refcount_rules
            .iter()
            .filter(|(name, tokens)| {
                name.starts_with('f') && unsafe_rules.get(*name) == Some(tokens)
            })
            .map(|(name, _)| name.as_str())
            .collect();
        assert!(
            duplicates.is_empty(),
            "{}: remove {}, which the refcount model takes from {}",
            refcount.display(),
            duplicates.join(", "),
            unsafe_.display()
        );
    }

    fn collect_rule_files(dir: &Path) -> [Option<PathBuf>; 2] {
        Model::ALL.map(|m| {
            let p = dir.join(m.src_filename());
            p.exists().then_some(p)
        })
    }

    fn parse_rule_file(source: &str, path: &Path) -> FileIr {
        let parse = ra_ap_syntax::SourceFile::parse(source, ra_ap_syntax::Edition::Edition2024);
        let source_file = parse.tree();
        let mut file_ir = FileIr::new();

        for fn_item in source_file.syntax().descendants().filter_map(ast::Fn::cast) {
            if !cfg_matches_host(&fn_item) {
                continue;
            }

            let Some(name) = fn_item.name() else { continue };
            let fn_name = name.text().to_string();

            if fn_name.starts_with('t') {
                file_ir.insert(
                    fn_name.clone(),
                    RuleIr::Type(TypeIrBuilder::new(&fn_item).build()),
                );
            } else if fn_name.starts_with('f') {
                file_ir.insert(
                    fn_name.clone(),
                    RuleIr::Fn(FnIrBuilder::new(&fn_item).build(path)),
                );
            }
        }

        file_ir
    }
}

struct FragmentCtx<'a> {
    builder: &'a FnIrBuilder<'a>,
    params: &'a [ParamInfo],
    generic_names: &'a [String],
    fragments: Vec<BodyFragment>,
    text_buf: String,
    pending_close_parens: usize,
}

impl<'a> FragmentCtx<'a> {
    fn new(
        builder: &'a FnIrBuilder<'a>,
        params: &'a [ParamInfo],
        generic_names: &'a [String],
    ) -> Self {
        Self {
            builder,
            params,
            generic_names,
            fragments: Vec::new(),
            text_buf: String::new(),
            pending_close_parens: 0,
        }
    }

    fn flush_text(&mut self) {
        if !self.text_buf.is_empty() {
            self.fragments.push(BodyFragment::Text {
                text: std::mem::take(&mut self.text_buf),
            });
        }
    }

    fn finish(mut self) -> Vec<BodyFragment> {
        self.flush_text();
        FnIrBuilder::trim_whitespaces(&mut self.fragments);
        self.fragments
    }

    fn visit(&mut self, child: ra_ap_syntax::SyntaxElement) {
        match child {
            ra_ap_syntax::NodeOrToken::Token(token) => self.visit_token(&token),
            ra_ap_syntax::NodeOrToken::Node(node) => {
                if let Some(param) = self.reborrowed_param(&node) {
                    self.visit(ra_ap_syntax::NodeOrToken::Node(param));
                    return;
                }
                if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
                    if self.is_ret_clone(&call) {
                        self.flush_text();
                        self.fragments.push(BodyFragment::Ret {
                            ret: std::marker::PhantomData,
                        });
                        return;
                    }
                    self.emit_method_call(&call);
                    return;
                }
                if let Some(generic_call) =
                    ast::CallExpr::cast(node.clone()).and_then(|call| self.generic_call(&call))
                {
                    self.flush_text();
                    self.fragments
                        .push(BodyFragment::GenericCall { generic_call });
                    return;
                }
                for child in node.children_with_tokens() {
                    self.visit(child);
                }
            }
        }
    }

    /// The parameter in `&mut *a0`, which is the reference `a0` itself.
    fn reborrowed_param(
        &self,
        node: &ra_ap_syntax::SyntaxNode,
    ) -> Option<ra_ap_syntax::SyntaxNode> {
        let ast::Expr::PrefixExpr(deref) = ast::RefExpr::cast(node.clone())
            .filter(|expr| expr.raw_token().is_none())?
            .expr()?
        else {
            return None;
        };
        let ast::Expr::PathExpr(path) = deref.expr()? else {
            return None;
        };
        let name = path.path()?.as_single_name_ref()?;
        self.params
            .iter()
            .any(|param| param.is_ref && param.name == name.text())
            .then(|| path.syntax().clone())
    }

    fn visit_token(&mut self, token: &ra_ap_syntax::SyntaxToken) {
        if self.pending_close_parens > 0 && token.text() == ")" {
            self.pending_close_parens -= 1;
            return;
        }
        match token.kind() {
            SyntaxKind::COMMENT => return,
            SyntaxKind::WHITESPACE if token.text().contains('\n') => {
                self.text_buf.push(' ');
                return;
            }
            _ => {}
        }
        if token.kind() == SyntaxKind::IDENT {
            if let Some(param) = self.params.iter().find(|p| p.name == token.text()) {
                if param.is_va_args {
                    self.flush_text();
                    self.fragments.push(BodyFragment::VaArgs {
                        va_args: std::marker::PhantomData,
                    });
                    return;
                }
                if param.is_ret {
                    self.flush_text();
                    self.fragments.push(BodyFragment::Ret {
                        ret: std::marker::PhantomData,
                    });
                    return;
                }
                let mut access = self
                    .builder
                    .classify_access(token, param.is_refcount_pointer);
                if param.is_ref && self.text_buf.ends_with('*') {
                    self.text_buf.pop();
                }
                let take = if param.is_refcount_pointer {
                    "move_constructed(&"
                } else {
                    "move_constructed(&mut "
                };
                if (param.is_refcount_pointer || param.is_mut_ref) && self.text_buf.ends_with(take)
                {
                    self.text_buf.truncate(self.text_buf.len() - take.len());
                    self.pending_close_parens += 1;
                    access = Access::Unknown;
                }
                let by_ref = param.is_ref && !Self::is_object(token);
                if by_ref {
                    access = if param.is_mut_ref {
                        Access::BorrowMut
                    } else {
                        Access::Borrow
                    };
                }
                self.flush_text();
                self.fragments.push(BodyFragment::Placeholder {
                    placeholder: PlaceholderInner {
                        arg: token.text()[1..].parse().unwrap_or(0),
                        access,
                        is_index_base: false,
                        by_ref,
                        conditional: Self::is_conditional(token),
                    },
                });
                return;
            }
            let text = token.text().to_string();
            if self.generic_names.contains(&text) {
                self.flush_text();
                self.fragments.push(BodyFragment::Generic {
                    generic: text[1..].parse().unwrap_or(0),
                });
                return;
            }
        }
        self.text_buf.push_str(token.text());
    }

    /// Whether the use of a parameter that is a reference is one of the object:
    /// `*a0`, `a0.f`, `a0[i]` or `a0.f()`.
    fn is_object(token: &ra_ap_syntax::SyntaxToken) -> bool {
        let Some(name) = token.parent().and_then(ast::NameRef::cast) else {
            // Inside a macro invocation.
            return true;
        };
        let Some(expr) = name.syntax().ancestors().find_map(ast::PathExpr::cast) else {
            return true;
        };
        let is_expr = |e: Option<ast::Expr>| e.is_some_and(|e| e.syntax() == expr.syntax());
        expr.syntax().parent().is_some_and(|parent| {
            match_ast! {
                match parent {
                    ast::PrefixExpr(it) => {
                        it.op_kind() == Some(ast::UnaryOp::Deref)
                            && it.syntax().parent().is_none_or(|parent| {
                                !ast::RefExpr::cast(parent)
                                    .is_some_and(|it| it.raw_token().is_none())
                            })
                    },
                    ast::MethodCallExpr(it) => is_expr(it.receiver()),
                    ast::FieldExpr(_) => true,
                    ast::IndexExpr(it) => is_expr(it.base()),
                    _ => false,
                }
            }
        })
    }

    /// Whether a token is in a loop, a closure or a branch, which may evaluate
    /// it other than once.
    fn is_conditional(token: &ra_ap_syntax::SyntaxToken) -> bool {
        fn contains(node: Option<impl AstNode>, token: &ra_ap_syntax::SyntaxToken) -> bool {
            node.is_some_and(|node| {
                node.syntax()
                    .text_range()
                    .contains_range(token.text_range())
            })
        }
        token.parent_ancestors().any(|node| {
            match_ast! {
                match node {
                    ast::ClosureExpr(_) => true,
                    ast::LoopExpr(_) => true,
                    ast::WhileExpr(_) => true,
                    ast::ForExpr(it) => contains(it.loop_body(), token),
                    ast::IfExpr(it) => !contains(it.condition(), token),
                    ast::MatchExpr(it) => !contains(it.expr(), token),
                    ast::BinExpr(it) => {
                        matches!(it.op_kind(), Some(ast::BinaryOp::LogicOp(_)))
                            && contains(it.rhs(), token)
                    },
                    _ => false,
                }
            }
        })
    }

    fn generic_of_path(&self, path: &ast::Path) -> Option<i32> {
        if path.qualifier().is_some() {
            return None;
        }
        let segment = path.segment()?;
        if segment
            .syntax()
            .descendants_with_tokens()
            .any(|element| element.kind() == SyntaxKind::AS_KW)
        {
            return None;
        }
        let name = match segment.name_ref() {
            Some(name_ref) => name_ref.text().to_string(),
            None => segment
                .syntax()
                .descendants()
                .find_map(ast::Type::cast)?
                .syntax()
                .text()
                .to_string(),
        };
        if !self.generic_names.contains(&name) {
            return None;
        }
        Some(name[1..].parse().unwrap_or(0))
    }

    fn generic_call(&self, call: &ast::CallExpr) -> Option<GenericCallInner> {
        let ast::Expr::PathExpr(path_expr) = call.expr()? else {
            return None;
        };
        let path = path_expr.path()?;
        let method = path.segment()?.name_ref()?.text().to_string();
        let generic = self.generic_of_path(&path.qualifier()?)?;
        let args = call
            .arg_list()?
            .args()
            .map(|arg| {
                let mut ctx = FragmentCtx::new(self.builder, self.params, self.generic_names);
                ctx.visit(ra_ap_syntax::NodeOrToken::Node(arg.syntax().clone()));
                ctx.finish()
            })
            .collect();
        Some(GenericCallInner {
            generic,
            method,
            args,
        })
    }

    // Every use of ret is a fresh pointer, so cloning it is ret itself.
    fn is_ret_clone(&self, call: &ast::MethodCallExpr) -> bool {
        call.name_ref().is_some_and(|name| name.text() == "clone")
            && call
                .arg_list()
                .is_some_and(|args| args.args().next().is_none())
            && call.receiver().is_some_and(|receiver| {
                self.params
                    .iter()
                    .any(|p| p.is_ret && receiver.syntax().text() == p.name.as_str())
            })
    }

    fn emit_method_call(&mut self, call: &ast::MethodCallExpr) {
        assert!(
            call.receiver().is_some(),
            "MethodCallExpr does not have a receiver"
        );
        self.flush_text();

        let receiver = {
            let mut receiver_ctx = FragmentCtx::new(self.builder, self.params, self.generic_names);
            receiver_ctx.visit(ra_ap_syntax::NodeOrToken::Node(
                call.receiver().unwrap().syntax().clone(),
            ));
            receiver_ctx.finish()
        };

        let body = {
            let mut body_ctx = FragmentCtx::new(self.builder, self.params, self.generic_names);
            for child in call.syntax().children_with_tokens().skip(1) {
                body_ctx.visit(child);
            }
            body_ctx.finish()
        };

        self.fragments.push(BodyFragment::MethodCall {
            method_call: MethodCallInner { receiver, body },
        });
    }
}

struct ParamInfo {
    name: String,
    ty: String,
    is_refcount_pointer: bool,
    is_unsafe_pointer: bool,
    is_ref: bool,
    is_mut_ref: bool,
    reference_marker: Option<ReferenceMarker>,
    is_parameter_object: bool,
    is_va_args: bool,
    is_ret: bool,
}

struct FnIrBuilder<'a> {
    fn_item: &'a ast::Fn,
}

impl<'a> FnIrBuilder<'a> {
    fn new(fn_item: &'a ast::Fn) -> Self {
        Self { fn_item }
    }

    fn params(&self) -> Vec<ParamInfo> {
        let mut params = Vec::new();
        let Some(param_list) = self.fn_item.param_list() else {
            return params;
        };
        for param in param_list.params() {
            let Some(pat) = param.pat() else { continue };
            let Some(ty) = param.ty() else { continue };

            let ast::Pat::IdentPat(ident) = &pat else {
                panic!("param is not an IdentPat");
            };

            let (is_refcount_pointer, is_unsafe_pointer) = pointer_flags(&ty);
            let name = ident
                .name()
                .map(|n| n.text().to_string())
                .unwrap_or_default();
            let is_va_args = is_va_args_type(&ty);
            assert!(
                !is_va_args || name == "va",
                "variadic argument parameter must be named `va`, found `{name}`"
            );
            let is_ret = name == "ret";
            let is_mut_ref = matches!(&ty, ast::Type::RefType(r) if r.mut_token().is_some());
            assert!(
                !matches!(ty, ast::Type::ImplTraitType(_)),
                "{}: parameter `{name}` must not be of an `impl Trait` type; take a reference to \
                 the object, or use a generic type",
                self.fn_item
                    .name()
                    .map(|n| n.text().to_string())
                    .unwrap_or_default()
            );
            assert!(
                !is_ret || is_refcount_pointer || is_unsafe_pointer || is_mut_ref,
                "`ret` must give access to the result"
            );
            params.push(ParamInfo {
                name,
                ty: type_text(&ty),
                is_refcount_pointer,
                is_unsafe_pointer,
                is_ref: matches!(ty, ast::Type::RefType(_)),
                is_mut_ref,
                reference_marker: reference_marker(&ty),
                is_parameter_object: is_parameter_object(&ty),
                is_va_args,
                is_ret,
            });
        }
        assert!(
            params.iter().skip(1).all(|p| !p.is_ret),
            "`ret` must be the first parameter"
        );
        params
    }

    fn return_type(&self) -> Option<TypeInfo> {
        let ty = self.fn_item.ret_type()?.ty()?;
        let ty_str = type_text(&ty);
        if ty_str == "()" {
            None
        } else {
            let (is_refcount_pointer, is_unsafe_pointer) = pointer_flags(&ty);
            Some(TypeInfo {
                ty: ty_str,
                is_refcount_pointer,
                is_unsafe_pointer,
                is_reference: matches!(&ty, ast::Type::RefType(_)),
                derives: Vec::new(),
                elems: None,
                generic: None,
                reference_marker: None,
                is_parameter_object: false,
                accepts_pointer: false,
            })
        }
    }

    fn generics(&self) -> (Vec<String>, Vec<Bound>) {
        let mut names = Vec::new();
        let mut bounds = Vec::new();

        if let Some(gpl) = self.fn_item.generic_param_list() {
            for param in gpl.generic_params() {
                match param {
                    ast::GenericParam::TypeParam(tp) => {
                        let name = tp.name().map(|n| n.text().to_string()).unwrap_or_default();
                        let self_type = name
                            .strip_prefix('T')
                            .and_then(|n| n.parse().ok())
                            .map_or_else(|| BoundArg::Other(name.clone()), BoundArg::Generic);
                        bounds.extend(extract_bounds(&self_type, tp.type_bound_list()));
                        names.push(name);
                    }
                    ast::GenericParam::ConstParam(cp) => {
                        names.push(cp.name().map(|n| n.text().to_string()).unwrap_or_default());
                    }
                    _ => {}
                }
            }
        }

        if let Some(wc) = self.fn_item.where_clause() {
            for pred in wc.predicates() {
                let Some(ty) = pred.ty() else { continue };
                bounds.extend(extract_bounds(&bound_arg(&ty), pred.type_bound_list()));
            }
        }

        names.sort();
        (names, bounds)
    }

    fn classify_rw_from_name_ref(&self, name_ref: &ast::NameRef, is_ptr: bool) -> Access {
        name_ref
            .syntax()
            .ancestors()
            .find_map(|node| {
                match_ast! {
                    match node {
                        ast::BinExpr(expr) => {
                            if matches!(expr.op_kind(), Some(ast::BinaryOp::Assignment { .. }))
                                && let Some(lhs) = expr.lhs()
                                && lhs.syntax().text_range().end()
                                    == name_ref.syntax().text_range().end()
                            {
                                return Some(Access::BorrowMut);
                            }
                            Some(Access::Unknown)
                        },
                        ast::RefExpr(ref_expr) => {
                            if ref_expr.mut_token().is_some() {
                                Some(Access::BorrowMut)
                            } else {
                                Some(Access::Borrow)
                            }
                        },
                        ast::MethodCallExpr(call) => {
                            if let Some(receiver) = call.receiver() &&
                                !receiver
                                    .syntax()
                                    .text_range()
                                    .contains_range(name_ref.syntax().text_range())
                                {
                                    return None;
                                }
                            // Every Ptr method takes &self.
                            Some(if is_ptr { Access::Borrow } else { Access::Unknown })
                        },
                        ast::ReturnExpr(_) => {
                            panic!("return statements are not supported in rule bodies");
                        },
                        ast::StmtList(sl) => {
                            if self.returns_mut_ref()
                                && sl.tail_expr().is_some_and(|tail|
                                    tail.syntax().text_range() == name_ref.syntax().text_range())
                            {
                                Some(Access::BorrowMut)
                            } else {
                                Some(Access::Unknown)
                            }
                        },
                        _ => None,
                    }
                }
            })
            .unwrap_or(Access::Unknown)
    }

    fn is_extern(&self) -> bool {
        self.fn_item
            .syntax()
            .ancestors()
            .any(|a| a.kind() == SyntaxKind::EXTERN_BLOCK)
    }

    fn returns_place(&self, params: &[ParamInfo]) -> bool {
        fn is_place(expr: ast::Expr, params: &[ParamInfo], projected: bool) -> bool {
            match expr {
                ast::Expr::FieldExpr(e) => {
                    e.expr().is_some_and(|base| is_place(base, params, true))
                }
                ast::Expr::IndexExpr(e) => {
                    e.base().is_some_and(|base| is_place(base, params, true))
                }
                ast::Expr::ParenExpr(e) => e
                    .expr()
                    .is_some_and(|inner| is_place(inner, params, projected)),
                ast::Expr::PrefixExpr(e) => {
                    e.op_kind() == Some(ast::UnaryOp::Deref)
                        && e.expr()
                            .is_some_and(|inner| is_place(inner, params, projected))
                }
                ast::Expr::PathExpr(e) => {
                    projected
                        && e.path()
                            .and_then(|path| path.as_single_name_ref())
                            .is_some_and(|name| params.iter().any(|p| p.name == name.text()))
                }
                _ => false,
            }
        }
        self.fn_item
            .body()
            .and_then(|body| body.stmt_list())
            .filter(|stmt_list| stmt_list.statements().next().is_none())
            .and_then(|stmt_list| stmt_list.tail_expr())
            .is_some_and(|tail| is_place(tail, params, false))
    }

    fn returns_mut_ref(&self) -> bool {
        self.fn_item
            .ret_type()
            .and_then(|rt| rt.ty())
            .is_some_and(|ty| matches!(ty, ast::Type::RefType(r) if r.mut_token().is_some()))
    }

    fn classify_access(&self, token: &ra_ap_syntax::SyntaxToken, is_ptr: bool) -> Access {
        let Some(name_ref) = token.parent().and_then(ast::NameRef::cast) else {
            // Inside a macro invocation. Phase 2 will resolve this.
            return Access::Unknown;
        };
        self.classify_rw_from_name_ref(&name_ref, is_ptr)
    }

    fn trim_whitespaces(fragments: &mut Vec<BodyFragment>) {
        if let Some(first) = fragments.first_mut().and_then(|f| f.as_text_mut()) {
            *first = first.trim_start().to_string();
            if first.is_empty() {
                fragments.remove(0);
            }
        }
        if let Some(last) = fragments.last_mut().and_then(|f| f.as_text_mut()) {
            *last = last.trim_end().to_string();
            if last.is_empty() {
                fragments.pop();
            }
        }
    }

    fn body_fragments(&self, params: &[ParamInfo], generic_names: &[String]) -> Vec<BodyFragment> {
        let Some(body) = self.fn_item.body() else {
            return Vec::new();
        };
        let stmt_list = body.stmt_list().unwrap();
        let tail = stmt_list.tail_expr();
        let ref_tail = tail.as_ref().and_then(|tail| self.ref_tail(tail, params));
        let setup = ref_tail
            .as_ref()
            .map(|(_, place)| Self::place_lets(&stmt_list, place))
            .unwrap_or_default();

        let mut ctx = FragmentCtx::new(self, params, generic_names);
        for child in stmt_list.syntax().children_with_tokens() {
            if let ra_ap_syntax::NodeOrToken::Token(ref t) = child
                && (t.kind() == SyntaxKind::L_CURLY || t.kind() == SyntaxKind::R_CURLY)
                && t.parent().as_ref() == Some(stmt_list.syntax())
            {
                continue;
            }
            if ref_tail.is_some()
                && let ra_ap_syntax::NodeOrToken::Node(ref node) = child
                && (tail.as_ref().is_some_and(|tail| tail.syntax() == node)
                    || setup.iter().any(|stmt| stmt.syntax() == node))
            {
                continue;
            }
            ctx.visit(child);
        }
        let mut fragments = ctx.finish();

        // The reference that the rule returns is a fragment of its own, after
        // the statements that compute it.
        if let Some((prefix, place)) = ref_tail {
            let mut setup_ctx = FragmentCtx::new(self, params, generic_names);
            for stmt in &setup {
                setup_ctx.visit(ra_ap_syntax::NodeOrToken::Node(stmt.syntax().clone()));
            }
            let mut inner_ctx = FragmentCtx::new(self, params, generic_names);
            inner_ctx.visit(ra_ap_syntax::NodeOrToken::Node(place));
            let mut inner = inner_ctx.finish();
            if let [BodyFragment::Placeholder { placeholder }] = inner.as_mut_slice() {
                placeholder.by_ref = false;
            }
            fragments.push(BodyFragment::RefExpr {
                ref_expr: RefExprInner {
                    prefix,
                    setup: setup_ctx.finish(),
                    inner,
                },
            });
        }
        fragments
    }

    /// The trailing `let` statements whose variables only the place that the
    /// rule returns a reference to uses, e.g., as the index of an element.
    fn place_lets(
        stmt_list: &ast::StmtList,
        place: &ra_ap_syntax::SyntaxNode,
    ) -> Vec<ast::LetStmt> {
        let mut users = vec![place.clone()];
        let mut lets = Vec::new();
        let stmts: Vec<_> = stmt_list.statements().collect();
        for stmt in stmts.iter().rev() {
            let ast::Stmt::LetStmt(let_stmt) = stmt else {
                break;
            };
            let Some(ast::Pat::IdentPat(pat)) = let_stmt.pat() else {
                break;
            };
            let Some(name) = pat.name() else { break };
            let uses_name = |node: &ra_ap_syntax::SyntaxNode| {
                node.descendants_with_tokens().any(|t| {
                    t.as_token()
                        .is_some_and(|t| t.kind() == SyntaxKind::IDENT && t.text() == name.text())
                })
            };
            if !users.iter().any(uses_name) {
                break;
            }
            users.push(let_stmt.syntax().clone());
            lets.push(let_stmt.clone());
        }
        lets.reverse();
        lets
    }

    /// The prefix and the operand of the reference that a tail expression
    /// returns: `&mut place`, or a reference parameter returned as is.
    fn ref_tail(
        &self,
        tail: &ast::Expr,
        params: &[ParamInfo],
    ) -> Option<(String, ra_ap_syntax::SyntaxNode)> {
        if let ast::Expr::RefExpr(ref_expr) = tail {
            let mut prefix = String::from("&");
            if ref_expr.raw_token().is_some() {
                prefix.push_str("raw ");
            }
            if ref_expr.mut_token().is_some() {
                prefix.push_str("mut");
            } else if ref_expr.const_token().is_some() {
                prefix.push_str("const");
            }
            return Some((
                prefix.trim_end().to_string(),
                ref_expr.expr()?.syntax().clone(),
            ));
        }
        let ast::Type::RefType(ret) = self.fn_item.ret_type()?.ty()? else {
            return None;
        };
        let ast::Expr::PathExpr(path) = tail else {
            return None;
        };
        let name = path.path()?.as_single_name_ref()?;
        params
            .iter()
            .any(|p| p.name == name.text() && p.ty.starts_with('&'))
            .then(|| {
                let prefix = if ret.mut_token().is_some() {
                    "&mut"
                } else {
                    "&"
                };
                (prefix.to_string(), tail.syntax().clone())
            })
    }

    fn build(&self, path: &Path) -> FnIr {
        let fn_name = self
            .fn_item
            .name()
            .map(|n| n.text().to_string())
            .unwrap_or_default();
        let params = self.params();
        let (generic_names, bounds) = self.generics();

        let params_map: BTreeMap<String, TypeInfo> = params
            .iter()
            .filter(|p| !p.is_va_args)
            .map(|p| {
                (
                    p.name.clone(),
                    TypeInfo {
                        ty: p.ty.clone(),
                        is_refcount_pointer: p.is_refcount_pointer,
                        is_unsafe_pointer: p.is_unsafe_pointer,
                        is_reference: false,
                        derives: Vec::new(),
                        elems: None,
                        generic: generic_names
                            .contains(&p.ty)
                            .then(|| p.ty[1..].parse().unwrap_or(0)),
                        reference_marker: p.reference_marker,
                        is_parameter_object: p.is_parameter_object,
                        accepts_pointer: false,
                    },
                )
            })
            .collect();

        let multi_statement = self.fn_item.body().and_then(|body| {
            body.stmt_list().and_then(|stmt_list| {
                let stmt_count = stmt_list.statements().count();
                if stmt_count > 1 || (stmt_count == 1 && stmt_list.tail_expr().is_some()) {
                    Some(true)
                } else {
                    None
                }
            })
        });

        let body = self.body_fragments(&params, &generic_names);

        let ir = FnIr {
            params: if params_map.is_empty() {
                None
            } else {
                Some(params_map)
            },
            return_type: self.return_type(),
            generics: generic_names,
            bounds,
            multi_statement,
            body,
            is_extern: self.is_extern().then_some(true),
            returns_place: self.returns_place(&params),
        };
        ir.validate(&format!("{}:{}", path.display(), fn_name));
        ir
    }
}

struct TypeIrBuilder<'a> {
    fn_item: &'a ast::Fn,
}

impl<'a> TypeIrBuilder<'a> {
    fn new(fn_item: &'a ast::Fn) -> Self {
        Self { fn_item }
    }

    fn build(&self) -> TypeIr {
        let ty = self
            .fn_item
            .ret_type()
            .and_then(|rt| rt.ty())
            .expect("Type rules must declare a return type");
        let (is_refcount_pointer, is_unsafe_pointer) = pointer_flags(&ty);

        let stmts = self
            .fn_item
            .body()
            .and_then(|bd| bd.stmt_list())
            .expect("Types rule must have a body");
        assert!(
            stmts.statements().count() == 0,
            "Type rules mustn't contain anything in the body besides the tail expression"
        );

        let init = stmts
            .tail_expr()
            .expect("Type rules must yield an initializer");

        let ty_text = ty.syntax().text().to_string();
        let generic = self
            .fn_item
            .generic_param_list()
            .into_iter()
            .flat_map(|gpl| gpl.generic_params())
            .filter_map(|param| match param {
                ast::GenericParam::TypeParam(tp) => tp.name(),
                _ => None,
            })
            .find(|name| name.text() == ty_text)
            .map(|name| name.text()[1..].parse().expect("generic name is T<n>"));

        let generic_names: Vec<String> = self
            .fn_item
            .generic_param_list()
            .into_iter()
            .flat_map(|gpl| gpl.generic_params())
            .filter_map(|param| match param {
                ast::GenericParam::TypeParam(tp) => tp.name(),
                ast::GenericParam::ConstParam(cp) => cp.name(),
                _ => None,
            })
            .map(|name| name.text().to_string())
            .collect();
        let builder = FnIrBuilder::new(self.fn_item);
        let mut init_ctx = FragmentCtx::new(&builder, &[], &generic_names);
        init_ctx.visit(ra_ap_syntax::NodeOrToken::Node(init.syntax().clone()));

        let (generics, bounds) = builder.generics();
        TypeIr {
            init: init_ctx.finish(),
            generics,
            bounds,
            generic,
            defaulted: defaulted_types(&ty, &generic_names),
            type_info: TypeInfo {
                ty: ty.syntax().text().to_string(),
                is_refcount_pointer,
                is_unsafe_pointer,
                is_reference: false,
                derives: Vec::new(),
                elems: elems(&ty),
                generic: None,
                reference_marker: None,
                is_parameter_object: false,
                accepts_pointer: false,
            },
        }
    }
}
