// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

//! Checks that the type of each parameter of a rule says what the rule does
//! with the C++ object, as documented in docs/src/rules/writing-rules.md: the
//! converter relies on it to pass the object, a reference or a pointer to it.

use rustc_hir::{Expr, ExprKind, HirId, Mutability, Node, UnOp};
use rustc_middle::ty::adjustment::{Adjust, AutoBorrow};
use rustc_middle::ty::{ClauseKind, Ty, TyCtxt, TyKind, TypeckResults};
use rustc_span::def_id::DefId;
use serde::Deserialize;
use std::collections::HashMap;
use std::path::Path;

/// How C++ passes an argument to a parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Passing {
    Value,
    LvalueRef,
    ConstLvalueRef,
    RvalueRef,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Param {
    pub passing: Passing,
    /// The type rules of the class or the member type that the parameter is of,
    /// without the reference.
    #[serde(default)]
    pub types: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Signature {
    pub params: Vec<Param>,
    pub returns_ref: bool,
}

/// The C++ signatures of the rules of a directory, from cpp-rule-indexer.
pub struct Signatures(HashMap<String, Signature>);

impl Signatures {
    pub fn read(index: &Path) -> Self {
        #[derive(Deserialize)]
        struct Index {
            signatures: HashMap<String, Signature>,
        }
        let json = std::fs::read_to_string(index)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", index.display()));
        let index: Index = serde_json::from_str(&json)
            .unwrap_or_else(|e| panic!("failed to parse {}: {e}", index.display()));
        Self(index.signatures)
    }

    pub fn get(&self, rule: &str) -> Option<&Signature> {
        self.0.get(rule)
    }
}

/// What a rule does with a parameter.
#[derive(Debug, Default, Clone, Copy)]
pub struct Uses {
    pub reads: bool,
    pub modifies: bool,
    /// Moves the object.
    pub consumes: bool,
    /// Keeps the address of the object, or passes it to a function that needs
    /// it.
    pub address: bool,
    /// Returns a pointer to the object.
    pub returned: bool,
    /// Passes the parameter to a function that takes any `ObjectAccess`, i.e.,
    /// either a reference or a pointer.
    pub access: bool,
}

impl Uses {
    /// Whether the rule does nothing else with the parameter than such calls,
    /// apart from returning it.
    pub fn only_access(&self) -> bool {
        self.access && !(self.reads || self.modifies || self.consumes || self.address)
    }
}

fn is_libcc2rs_item(tcx: TyCtxt<'_>, def_id: DefId, names: &[&str]) -> bool {
    tcx.crate_name(def_id.krate).as_str() == "libcc2rs"
        && names.contains(&tcx.item_name(def_id).as_str())
}

pub struct UseFinder<'tcx> {
    tcx: TyCtxt<'tcx>,
    def_id: DefId,
    typeck: &'tcx TypeckResults<'tcx>,
    body: HirId,
    params: Vec<(HirId, Uses)>,
}

impl<'tcx> UseFinder<'tcx> {
    /// The uses of each parameter.
    pub fn find(tcx: TyCtxt<'tcx>, def_id: DefId, body: &'tcx rustc_hir::Body<'tcx>) -> Vec<Uses> {
        use rustc_hir::intravisit::Visitor;
        let mut finder = Self {
            tcx,
            def_id,
            typeck: tcx.typeck_body(body.id()),
            body: body.value.hir_id,
            params: body
                .params
                .iter()
                .map(|param| (param.pat.hir_id, Uses::default()))
                .collect(),
        };
        finder.visit_expr(body.value);
        finder.params.into_iter().map(|(_, uses)| uses).collect()
    }

    fn parent(&self, expr: &Expr<'tcx>) -> Option<&'tcx Expr<'tcx>> {
        match self.tcx.parent_hir_node(expr.hir_id) {
            Node::Expr(parent) => match parent.kind {
                ExprKind::DropTemps(_) => self.parent(parent),
                _ => Some(parent),
            },
            _ => None,
        }
    }

    /// Whether the value of the expression is that of the rule.
    fn is_result(&self, expr: &Expr<'tcx>) -> bool {
        match self.tcx.parent_hir_node(expr.hir_id) {
            Node::Block(block) => {
                block.expr.is_some_and(|tail| tail.hir_id == expr.hir_id)
                    && matches!(self.tcx.parent_hir_node(block.hir_id),
                                Node::Expr(body) if body.hir_id == self.body)
            }
            _ => false,
        }
    }

    /// Whether the call passes the argument to a parameter of a generic type
    /// that implements ObjectAccess.
    fn takes_access(&self, call: &Expr<'tcx>, arg: &Expr<'tcx>) -> bool {
        let ExprKind::Call(callee, args) = call.kind else {
            return false;
        };
        let TyKind::FnDef(callee, _) = *self.typeck.expr_ty(callee).kind() else {
            return false;
        };
        let Some(index) = args.iter().position(|a| a.hir_id == arg.hir_id) else {
            return false;
        };
        let param = self.tcx.fn_sig(callee).skip_binder().inputs().skip_binder()[index];
        matches!(param.kind(), TyKind::Param(_))
            && self
                .tcx
                .explicit_clauses_of(callee)
                .clauses
                .iter()
                .any(|(clause, _)| {
                    matches!(clause.kind().skip_binder(), ClauseKind::Trait(bound)
                             if bound.self_ty() == param
                                && is_libcc2rs_item(self.tcx,
                                    bound.def_id(), &["ObjectAccess", "ObjectAccessUnsafe"]))
                })
    }

    /// Whether values of the type point to an object: `Ptr`, a raw pointer, or
    /// a reference marker.
    pub fn is_pointer(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) -> bool {
        match ty.kind() {
            TyKind::RawPtr(..) => true,
            TyKind::Adt(adt, _) => is_libcc2rs_item(
                tcx,
                adt.did(),
                &[
                    "Ptr",
                    "ConstPtr",
                    "LvalueRef",
                    "LvalueRefUnsafe",
                    "RvalueRef",
                    "RvalueRefUnsafe",
                ],
            ),
            _ => false,
        }
    }

    fn mutable_borrow(&self, expr: &Expr<'tcx>) -> Option<bool> {
        self.typeck
            .expr_adjustments(expr)
            .iter()
            .rev()
            .find_map(|adjustment| match adjustment.kind {
                Adjust::Borrow(AutoBorrow::Ref(mutability)) => {
                    Some(Mutability::from(mutability).is_mut())
                }
                Adjust::Borrow(AutoBorrow::RawPtr(mutability)) => Some(mutability.is_mut()),
                _ => None,
            })
    }

    /// The use of a place that is the object, or a part of it.
    fn use_of_place(&self, place: &'tcx Expr<'tcx>, uses: &mut Uses) {
        if self.typeck.expr_ty(place).is_ref() && self.is_result(place) {
            uses.returned = true;
            return;
        }
        if let Some(mutable) = self.mutable_borrow(place) {
            if mutable {
                uses.modifies = true;
            } else {
                uses.reads = true;
            }
            return;
        }
        let parent = self.parent(place);
        match parent.map(|parent| (parent, &parent.kind)) {
            Some((parent, ExprKind::Field(..))) => self.use_of_place(parent, uses),
            Some((parent, ExprKind::Unary(UnOp::Deref, _))) => self.use_of_place(parent, uses),
            Some((parent, ExprKind::Index(base, ..))) if base.hir_id == place.hir_id => {
                self.use_of_place(parent, uses)
            }
            Some((_, ExprKind::Assign(lhs, ..) | ExprKind::AssignOp(_, lhs, _)))
                if lhs.hir_id == place.hir_id =>
            {
                uses.modifies = true
            }
            Some((parent, ExprKind::AddrOf(rustc_hir::BorrowKind::Raw, ..)))
                if Self::is_pointer(self.tcx, self.typeck.expr_ty(parent)) =>
            {
                self.use_of_pointer(parent, uses)
            }
            // `&mut *a0` is `a0`.
            Some((parent, ExprKind::AddrOf(..)))
                if matches!(place.kind, ExprKind::Unary(UnOp::Deref, _))
                    && self
                        .parent(parent)
                        .is_some_and(|call| self.takes_access(call, parent)) =>
            {
                uses.access = true
            }
            Some((_, ExprKind::AddrOf(_, Mutability::Mut, _))) => uses.modifies = true,
            Some((_, ExprKind::AddrOf(..) | ExprKind::Match(..))) => uses.reads = true,
            Some((parent, _)) if self.takes_access(parent, place) => uses.access = true,
            _ => match self.typeck.expr_ty(place).kind() {
                TyKind::Ref(_, _, Mutability::Mut) => uses.modifies = true,
                _ if self.is_copy(place) => uses.reads = true,
                _ => uses.consumes = true,
            },
        }
    }

    /// The use of a pointer to the object, or to a part of it.
    fn use_of_pointer(&self, pointer: &'tcx Expr<'tcx>, uses: &mut Uses) {
        let Some(parent) = self.parent(pointer) else {
            if self.is_result(pointer) {
                uses.returned = true;
            } else {
                uses.address = true;
            }
            return;
        };
        match parent.kind {
            ExprKind::MethodCall(method, receiver, ..) if receiver.hir_id == pointer.hir_id => {
                let name = method.ident.name.as_str();
                if name.starts_with("with_mut") || name.starts_with("write") {
                    uses.modifies = true;
                } else if name.starts_with("with") || name.starts_with("read") {
                    uses.reads = true;
                } else if Self::is_pointer(self.tcx, self.typeck.expr_ty(parent)) {
                    self.use_of_pointer(parent, uses);
                } else {
                    uses.address = true;
                }
            }
            ExprKind::Unary(UnOp::Deref, _) => self.use_of_place(parent, uses),
            _ if self.takes_access(parent, pointer) => uses.access = true,
            _ => uses.address = true,
        }
    }

    fn is_copy(&self, expr: &Expr<'tcx>) -> bool {
        crate::semantic::is_copy(
            self.tcx,
            self.tcx.param_env(self.def_id),
            self.typeck.expr_ty(expr),
        )
    }
}

impl<'tcx> rustc_hir::intravisit::Visitor<'tcx> for UseFinder<'tcx> {
    type NestedFilter = rustc_middle::hir::nested_filter::OnlyBodies;

    fn maybe_tcx(&mut self) -> TyCtxt<'tcx> {
        self.tcx
    }

    fn visit_expr(&mut self, expr: &'tcx Expr<'tcx>) {
        if let ExprKind::Path(rustc_hir::QPath::Resolved(_, path)) = expr.kind
            && let rustc_hir::def::Res::Local(local) = path.res
            && let Some(index) = self.params.iter().position(|(id, _)| *id == local)
        {
            let mut uses = self.params[index].1;
            if Self::is_pointer(self.tcx, self.typeck.expr_ty(expr)) {
                self.use_of_pointer(expr, &mut uses);
            } else {
                self.use_of_place(expr, &mut uses);
            }
            self.params[index].1 = uses;
        }
        rustc_hir::intravisit::walk_expr(self, expr);
    }
}

/// How the Rust side takes a parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Taken {
    Ref,
    RefMut,
    Pointer,
    /// A value that is copied, e.g., a scalar.
    Copy,
    Object,
}

/// What is wrong with how a rule takes a parameter, if anything.
pub fn check_param(
    is_unsafe: bool,
    passing: Passing,
    returns_ref: bool,
    taken: Taken,
    uses: Uses,
) -> Option<&'static str> {
    let modifies = uses.modifies || uses.access;
    if passing == Passing::Value {
        return matches!(taken, Taken::Ref | Taken::RefMut)
            .then_some("C++ passes it by value, so the rule must not take a reference to it");
    }
    match taken {
        // In the unsafe model, a mutable pointer to what a const object owns,
        // e.g., that of std::unique_ptr::get, can only be made through `&mut`.
        Taken::RefMut if passing == Passing::ConstLvalueRef && (!is_unsafe || !modifies) => {
            Some("it is a reference to const, so the rule must take it by `&`")
        }
        Taken::RefMut if !modifies && !uses.address && !uses.returned => {
            Some("it is only read, so the rule must take it by `&`")
        }
        Taken::Pointer if uses.address || (uses.returned && !returns_ref) => None,
        Taken::Pointer if uses.returned => {
            Some("its address is only returned, so the rule must take a reference and return it")
        }
        Taken::Pointer if modifies => {
            Some("its address is not needed, so the rule must take it by `&mut`")
        }
        Taken::Pointer => Some("its address is not needed, so the rule must take it by `&`"),
        Taken::Object if !uses.consumes => Some("it is not moved, so the rule must take it by `&`"),
        _ => None,
    }
}
