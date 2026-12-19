// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn f1() -> LvalueRef<Const<StrongOrdering>> {
    libcc2rs::strong_ordering_less()
}

fn f2() -> LvalueRef<Const<StrongOrdering>> {
    libcc2rs::strong_ordering_equal()
}

fn f3() -> LvalueRef<Const<StrongOrdering>> {
    libcc2rs::strong_ordering_equivalent()
}

fn f4() -> LvalueRef<Const<StrongOrdering>> {
    libcc2rs::strong_ordering_greater()
}

fn f11() -> LvalueRef<Const<WeakOrdering>> {
    libcc2rs::weak_ordering_less()
}

fn f12() -> LvalueRef<Const<WeakOrdering>> {
    libcc2rs::weak_ordering_equivalent()
}

fn f13() -> LvalueRef<Const<WeakOrdering>> {
    libcc2rs::weak_ordering_greater()
}

fn f14() -> LvalueRef<Const<PartialOrdering>> {
    libcc2rs::partial_ordering_less()
}

fn f15() -> LvalueRef<Const<PartialOrdering>> {
    libcc2rs::partial_ordering_equivalent()
}

fn f16() -> LvalueRef<Const<PartialOrdering>> {
    libcc2rs::partial_ordering_greater()
}

fn f17() -> LvalueRef<Const<PartialOrdering>> {
    libcc2rs::partial_ordering_unordered()
}
