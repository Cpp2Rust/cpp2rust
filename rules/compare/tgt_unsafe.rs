// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::unsafe_model::*;

fn t1() -> libcc2rs::StrongOrdering {
    Default::default()
}

fn t2() -> libcc2rs::WeakOrdering {
    Default::default()
}

fn t3() -> libcc2rs::PartialOrdering {
    Default::default()
}

fn f1() -> LvalueRef<Const<libcc2rs::StrongOrdering>> {
    (&raw const libcc2rs::STRONG_ORDERING_LESS).bind_lvalue_const()
}

fn f2() -> LvalueRef<Const<libcc2rs::StrongOrdering>> {
    (&raw const libcc2rs::STRONG_ORDERING_EQUAL).bind_lvalue_const()
}

fn f3() -> LvalueRef<Const<libcc2rs::StrongOrdering>> {
    (&raw const libcc2rs::STRONG_ORDERING_EQUIVALENT).bind_lvalue_const()
}

fn f4() -> LvalueRef<Const<libcc2rs::StrongOrdering>> {
    (&raw const libcc2rs::STRONG_ORDERING_GREATER).bind_lvalue_const()
}

fn f5(a0: libcc2rs::StrongOrdering, a1: libcc2rs::StrongOrdering) -> bool {
    let __a = libcc2rs::PartialOrdering::from(a0);
    let __b = libcc2rs::PartialOrdering::from(a1);
    libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
        && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
        && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
}

fn f6(a0: libcc2rs::StrongOrdering, a1: i32) -> bool {
    libcc2rs::is_eq(a0)
}

fn f7(a0: libcc2rs::StrongOrdering, a1: i32) -> bool {
    libcc2rs::is_lt(a0)
}

fn f8(a0: libcc2rs::StrongOrdering, a1: i32) -> bool {
    libcc2rs::is_gt(a0)
}

fn f9(a0: libcc2rs::StrongOrdering, a1: i32) -> bool {
    libcc2rs::is_lteq(a0)
}

fn f10(a0: libcc2rs::StrongOrdering, a1: i32) -> bool {
    libcc2rs::is_gteq(a0)
}

fn f11() -> LvalueRef<Const<libcc2rs::WeakOrdering>> {
    (&raw const libcc2rs::WEAK_ORDERING_LESS).bind_lvalue_const()
}

fn f12() -> LvalueRef<Const<libcc2rs::WeakOrdering>> {
    (&raw const libcc2rs::WEAK_ORDERING_EQUIVALENT).bind_lvalue_const()
}

fn f13() -> LvalueRef<Const<libcc2rs::WeakOrdering>> {
    (&raw const libcc2rs::WEAK_ORDERING_GREATER).bind_lvalue_const()
}

fn f14() -> LvalueRef<Const<libcc2rs::PartialOrdering>> {
    (&raw const libcc2rs::PARTIAL_ORDERING_LESS).bind_lvalue_const()
}

fn f15() -> LvalueRef<Const<libcc2rs::PartialOrdering>> {
    (&raw const libcc2rs::PARTIAL_ORDERING_EQUIVALENT).bind_lvalue_const()
}

fn f16() -> LvalueRef<Const<libcc2rs::PartialOrdering>> {
    (&raw const libcc2rs::PARTIAL_ORDERING_GREATER).bind_lvalue_const()
}

fn f17() -> LvalueRef<Const<libcc2rs::PartialOrdering>> {
    (&raw const libcc2rs::PARTIAL_ORDERING_UNORDERED).bind_lvalue_const()
}

fn f18(a0: libcc2rs::WeakOrdering, a1: libcc2rs::WeakOrdering) -> bool {
    let __a = libcc2rs::PartialOrdering::from(a0);
    let __b = libcc2rs::PartialOrdering::from(a1);
    libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
        && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
        && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
}

fn f19(a0: libcc2rs::PartialOrdering, a1: libcc2rs::PartialOrdering) -> bool {
    let __a = libcc2rs::PartialOrdering::from(a0);
    let __b = libcc2rs::PartialOrdering::from(a1);
    libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
        && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
        && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
}

fn f20(a0: libcc2rs::WeakOrdering, a1: i32) -> bool {
    libcc2rs::is_eq(a0)
}

fn f21(a0: libcc2rs::WeakOrdering, a1: i32) -> bool {
    libcc2rs::is_lt(a0)
}

fn f22(a0: libcc2rs::WeakOrdering, a1: i32) -> bool {
    libcc2rs::is_gt(a0)
}

fn f23(a0: libcc2rs::WeakOrdering, a1: i32) -> bool {
    libcc2rs::is_lteq(a0)
}

fn f24(a0: libcc2rs::WeakOrdering, a1: i32) -> bool {
    libcc2rs::is_gteq(a0)
}

fn f25(a0: libcc2rs::PartialOrdering, a1: i32) -> bool {
    libcc2rs::is_eq(a0)
}

fn f26(a0: libcc2rs::PartialOrdering, a1: i32) -> bool {
    libcc2rs::is_lt(a0)
}

fn f27(a0: libcc2rs::PartialOrdering, a1: i32) -> bool {
    libcc2rs::is_gt(a0)
}

fn f28(a0: libcc2rs::PartialOrdering, a1: i32) -> bool {
    libcc2rs::is_lteq(a0)
}

fn f29(a0: libcc2rs::PartialOrdering, a1: i32) -> bool {
    libcc2rs::is_gteq(a0)
}

fn f30(a0: libcc2rs::StrongOrdering) -> libcc2rs::WeakOrdering {
    libcc2rs::WeakOrdering::from(a0)
}

fn f31(a0: libcc2rs::StrongOrdering) -> libcc2rs::PartialOrdering {
    libcc2rs::PartialOrdering::from(a0)
}

fn f32(a0: libcc2rs::WeakOrdering) -> libcc2rs::PartialOrdering {
    libcc2rs::PartialOrdering::from(a0)
}

fn f33(a0: libcc2rs::PartialOrdering) -> bool {
    libcc2rs::is_eq(a0)
}

fn f34(a0: libcc2rs::PartialOrdering) -> bool {
    libcc2rs::is_neq(a0)
}

fn f35(a0: libcc2rs::PartialOrdering) -> bool {
    libcc2rs::is_lt(a0)
}

fn f36(a0: libcc2rs::PartialOrdering) -> bool {
    libcc2rs::is_lteq(a0)
}

fn f37(a0: libcc2rs::PartialOrdering) -> bool {
    libcc2rs::is_gt(a0)
}

fn f38(a0: libcc2rs::PartialOrdering) -> bool {
    libcc2rs::is_gteq(a0)
}
