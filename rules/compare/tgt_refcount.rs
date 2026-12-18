// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn f1() -> LvalueRef<Const<StrongOrdering>> {
    libcc2rs::strong_ordering_less().bind_lvalue_const()
}

fn f2() -> LvalueRef<Const<StrongOrdering>> {
    libcc2rs::strong_ordering_equal().bind_lvalue_const()
}

fn f3() -> LvalueRef<Const<StrongOrdering>> {
    libcc2rs::strong_ordering_equivalent().bind_lvalue_const()
}

fn f4() -> LvalueRef<Const<StrongOrdering>> {
    libcc2rs::strong_ordering_greater().bind_lvalue_const()
}

fn f11() -> LvalueRef<Const<WeakOrdering>> {
    libcc2rs::weak_ordering_less().bind_lvalue_const()
}

fn f12() -> LvalueRef<Const<WeakOrdering>> {
    libcc2rs::weak_ordering_equivalent().bind_lvalue_const()
}

fn f13() -> LvalueRef<Const<WeakOrdering>> {
    libcc2rs::weak_ordering_greater().bind_lvalue_const()
}

fn f14() -> LvalueRef<Const<PartialOrdering>> {
    libcc2rs::partial_ordering_less().bind_lvalue_const()
}

fn f15() -> LvalueRef<Const<PartialOrdering>> {
    libcc2rs::partial_ordering_equivalent().bind_lvalue_const()
}

fn f16() -> LvalueRef<Const<PartialOrdering>> {
    libcc2rs::partial_ordering_greater().bind_lvalue_const()
}

fn f17() -> LvalueRef<Const<PartialOrdering>> {
    libcc2rs::partial_ordering_unordered().bind_lvalue_const()
}
