// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::cell::RefCell;
use std::cmp::Ordering;
use std::rc::Rc;

use crate::{
    ArgRepr, AsPointer, ByteRepr, Const, FnPtrArg, LvalueRef, Value, ZeroInitialization,
    record_from_repr,
};

// The comparison categories of [cmp.categories]. Each holds -1, 0 or 1 for
// less, equal or equivalent, and greater; a partial_ordering also holds 2 for
// unordered.
macro_rules! comparison_category {
    ($name:ident) => {
        #[derive(Clone, Copy, Debug, Default)]
        pub struct $name(i8);

        impl ByteRepr for $name {}

        impl FnPtrArg for $name {
            #[inline]
            fn to_repr(self) -> ArgRepr {
                ArgRepr::Record(Box::new(self))
            }
            fn from_repr(r: ArgRepr) -> Self {
                record_from_repr(r)
            }
        }

        impl ZeroInitialization for $name {
            #[inline]
            fn zero_init() -> Self {
                Self(0)
            }
        }

        impl crate::ZeroInitializationUnsafe for $name {
            #[inline]
            unsafe fn zero_init() -> Self {
                Self(0)
            }
        }
    };
}

comparison_category!(StrongOrdering);
comparison_category!(WeakOrdering);
comparison_category!(PartialOrdering);

crate::constructor::impl_trivial_copy_move!(StrongOrdering, WeakOrdering, PartialOrdering,);

impl From<StrongOrdering> for WeakOrdering {
    fn from(order: StrongOrdering) -> Self {
        Self(order.0)
    }
}

impl From<StrongOrdering> for PartialOrdering {
    fn from(order: StrongOrdering) -> Self {
        Self(order.0)
    }
}

impl From<WeakOrdering> for PartialOrdering {
    fn from(order: WeakOrdering) -> Self {
        Self(order.0)
    }
}

// The result of the built-in <=> on integers, enumerations and pointers.
impl From<Ordering> for StrongOrdering {
    fn from(order: Ordering) -> Self {
        Self(order as i8)
    }
}

// The result of the built-in <=> on floating-point values.
impl From<Option<Ordering>> for PartialOrdering {
    fn from(order: Option<Ordering>) -> Self {
        Self(order.map_or(2, |order| order as i8))
    }
}

// [compare.syn]: the named comparison functions.
pub fn is_eq(order: impl Into<PartialOrdering>) -> bool {
    order.into().0 == 0
}

pub fn is_neq(order: impl Into<PartialOrdering>) -> bool {
    order.into().0 != 0
}

pub fn is_lt(order: impl Into<PartialOrdering>) -> bool {
    order.into().0 == -1
}

pub fn is_lteq(order: impl Into<PartialOrdering>) -> bool {
    matches!(order.into().0, -1 | 0)
}

pub fn is_gt(order: impl Into<PartialOrdering>) -> bool {
    order.into().0 == 1
}

pub fn is_gteq(order: impl Into<PartialOrdering>) -> bool {
    matches!(order.into().0, 0 | 1)
}

pub static STRONG_ORDERING_LESS: StrongOrdering = StrongOrdering(-1);
pub static STRONG_ORDERING_EQUAL: StrongOrdering = StrongOrdering(0);
pub static STRONG_ORDERING_EQUIVALENT: StrongOrdering = StrongOrdering(0);
pub static STRONG_ORDERING_GREATER: StrongOrdering = StrongOrdering(1);

pub static WEAK_ORDERING_LESS: WeakOrdering = WeakOrdering(-1);
pub static WEAK_ORDERING_EQUIVALENT: WeakOrdering = WeakOrdering(0);
pub static WEAK_ORDERING_GREATER: WeakOrdering = WeakOrdering(1);

pub static PARTIAL_ORDERING_LESS: PartialOrdering = PartialOrdering(-1);
pub static PARTIAL_ORDERING_EQUIVALENT: PartialOrdering = PartialOrdering(0);
pub static PARTIAL_ORDERING_GREATER: PartialOrdering = PartialOrdering(1);
pub static PARTIAL_ORDERING_UNORDERED: PartialOrdering = PartialOrdering(2);

thread_local! {
    static STRONG_ORDERING_LESS_VALUE: Value<StrongOrdering> = Rc::new(RefCell::new(StrongOrdering(-1)));
    static STRONG_ORDERING_EQUAL_VALUE: Value<StrongOrdering> = Rc::new(RefCell::new(StrongOrdering(0)));
    static STRONG_ORDERING_EQUIVALENT_VALUE: Value<StrongOrdering> = Rc::new(RefCell::new(StrongOrdering(0)));
    static STRONG_ORDERING_GREATER_VALUE: Value<StrongOrdering> = Rc::new(RefCell::new(StrongOrdering(1)));
    static WEAK_ORDERING_LESS_VALUE: Value<WeakOrdering> = Rc::new(RefCell::new(WeakOrdering(-1)));
    static WEAK_ORDERING_EQUIVALENT_VALUE: Value<WeakOrdering> = Rc::new(RefCell::new(WeakOrdering(0)));
    static WEAK_ORDERING_GREATER_VALUE: Value<WeakOrdering> = Rc::new(RefCell::new(WeakOrdering(1)));
    static PARTIAL_ORDERING_LESS_VALUE: Value<PartialOrdering> = Rc::new(RefCell::new(PartialOrdering(-1)));
    static PARTIAL_ORDERING_EQUIVALENT_VALUE: Value<PartialOrdering> = Rc::new(RefCell::new(PartialOrdering(0)));
    static PARTIAL_ORDERING_GREATER_VALUE: Value<PartialOrdering> = Rc::new(RefCell::new(PartialOrdering(1)));
    static PARTIAL_ORDERING_UNORDERED_VALUE: Value<PartialOrdering> = Rc::new(RefCell::new(PartialOrdering(2)));
}

pub fn strong_ordering_less() -> LvalueRef<Const<StrongOrdering>> {
    LvalueRef::bind(STRONG_ORDERING_LESS_VALUE.with(AsPointer::as_pointer))
}

pub fn strong_ordering_equal() -> LvalueRef<Const<StrongOrdering>> {
    LvalueRef::bind(STRONG_ORDERING_EQUAL_VALUE.with(AsPointer::as_pointer))
}

pub fn strong_ordering_equivalent() -> LvalueRef<Const<StrongOrdering>> {
    LvalueRef::bind(STRONG_ORDERING_EQUIVALENT_VALUE.with(AsPointer::as_pointer))
}

pub fn strong_ordering_greater() -> LvalueRef<Const<StrongOrdering>> {
    LvalueRef::bind(STRONG_ORDERING_GREATER_VALUE.with(AsPointer::as_pointer))
}

pub fn weak_ordering_less() -> LvalueRef<Const<WeakOrdering>> {
    LvalueRef::bind(WEAK_ORDERING_LESS_VALUE.with(AsPointer::as_pointer))
}

pub fn weak_ordering_equivalent() -> LvalueRef<Const<WeakOrdering>> {
    LvalueRef::bind(WEAK_ORDERING_EQUIVALENT_VALUE.with(AsPointer::as_pointer))
}

pub fn weak_ordering_greater() -> LvalueRef<Const<WeakOrdering>> {
    LvalueRef::bind(WEAK_ORDERING_GREATER_VALUE.with(AsPointer::as_pointer))
}

pub fn partial_ordering_less() -> LvalueRef<Const<PartialOrdering>> {
    LvalueRef::bind(PARTIAL_ORDERING_LESS_VALUE.with(AsPointer::as_pointer))
}

pub fn partial_ordering_equivalent() -> LvalueRef<Const<PartialOrdering>> {
    LvalueRef::bind(PARTIAL_ORDERING_EQUIVALENT_VALUE.with(AsPointer::as_pointer))
}

pub fn partial_ordering_greater() -> LvalueRef<Const<PartialOrdering>> {
    LvalueRef::bind(PARTIAL_ORDERING_GREATER_VALUE.with(AsPointer::as_pointer))
}

pub fn partial_ordering_unordered() -> LvalueRef<Const<PartialOrdering>> {
    LvalueRef::bind(PARTIAL_ORDERING_UNORDERED_VALUE.with(AsPointer::as_pointer))
}
