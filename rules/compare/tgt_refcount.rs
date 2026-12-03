// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn f1() -> Ptr<StrongOrdering> {
    libcc2rs::strong_ordering_less()
}

fn f2() -> Ptr<StrongOrdering> {
    libcc2rs::strong_ordering_equal()
}

fn f3() -> Ptr<StrongOrdering> {
    libcc2rs::strong_ordering_equivalent()
}

fn f4() -> Ptr<StrongOrdering> {
    libcc2rs::strong_ordering_greater()
}

fn f11() -> Ptr<WeakOrdering> {
    libcc2rs::weak_ordering_less()
}

fn f12() -> Ptr<WeakOrdering> {
    libcc2rs::weak_ordering_equivalent()
}

fn f13() -> Ptr<WeakOrdering> {
    libcc2rs::weak_ordering_greater()
}

fn f14() -> Ptr<PartialOrdering> {
    libcc2rs::partial_ordering_less()
}

fn f15() -> Ptr<PartialOrdering> {
    libcc2rs::partial_ordering_equivalent()
}

fn f16() -> Ptr<PartialOrdering> {
    libcc2rs::partial_ordering_greater()
}

fn f17() -> Ptr<PartialOrdering> {
    libcc2rs::partial_ordering_unordered()
}
