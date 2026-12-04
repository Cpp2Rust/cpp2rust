extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct S {
    pub v: i32,
}
impl S {
    pub unsafe fn operator_cmp(this: *const Self, o: *const S) -> libcc2rs::StrongOrdering {
        if (((*this).v) < ((*o).v)) {
            return libcc2rs::STRONG_ORDERING_LESS;
        }
        if (((*this).v) > ((*o).v)) {
            return libcc2rs::STRONG_ORDERING_GREATER;
        }
        return libcc2rs::STRONG_ORDERING_EQUAL;
    }
    pub unsafe fn operator_eq(this: *const Self, o: *const S) -> bool {
        return (((*this).v) == ((*o).v));
    }
}
impl Cpp17EqualityComparableUnsafe for S {
    comparison_unsafe!(
        Cpp17EqualityComparableUnsafe,
        equal,
        is_equal,
        EqualResult = bool,
        S,
        |__lhs, __rhs| { (unsafe { S::operator_eq(&raw const (*__lhs), __rhs,) }) }
    );
}
impl WeaklyEqualityComparableWithUnsafe for S {
    comparison_unsafe!(
        WeaklyEqualityComparableWithUnsafe,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        S,
        |__lhs, __rhs| { !(unsafe { S::operator_eq(&raw const (*__lhs), __rhs,) }) }
    );
}
impl LessThanComparableUnsafe for S {
    comparison_unsafe!(
        LessThanComparableUnsafe,
        less,
        is_less,
        Result = bool,
        S,
        |__lhs, __rhs| {
            libcc2rs::is_lt((unsafe { S::operator_cmp(&raw const (*__lhs), __rhs) }))
        }
    );
}
impl PartiallyOrderedWithUnsafe for S {
    comparison_unsafe!(
        PartiallyOrderedWithUnsafe,
        less,
        is_less,
        LessResult = bool,
        S,
        |__lhs, __rhs| {
            libcc2rs::is_lt((unsafe { S::operator_cmp(&raw const (*__lhs), __rhs) }))
        }
    );
    comparison_unsafe!(
        PartiallyOrderedWithUnsafe,
        greater,
        is_greater,
        GreaterResult = bool,
        S,
        |__lhs, __rhs| {
            libcc2rs::is_gt((unsafe { S::operator_cmp(&raw const (*__lhs), __rhs) }))
        }
    );
    comparison_unsafe!(
        PartiallyOrderedWithUnsafe,
        less_equal,
        is_less_equal,
        LessEqualResult = bool,
        S,
        |__lhs, __rhs| {
            libcc2rs::is_lteq((unsafe { S::operator_cmp(&raw const (*__lhs), __rhs) }))
        }
    );
    comparison_unsafe!(
        PartiallyOrderedWithUnsafe,
        greater_equal,
        is_greater_equal,
        GreaterEqualResult = bool,
        S,
        |__lhs, __rhs| {
            libcc2rs::is_gteq((unsafe { S::operator_cmp(&raw const (*__lhs), __rhs) }))
        }
    );
}
impl ThreeWayComparableUnsafe for S {
    comparison_unsafe!(
        ThreeWayComparableUnsafe,
        three_way,
        Category = libcc2rs::StrongOrdering,
        |__lhs, __rhs| { (unsafe { S::operator_cmp(&raw const (*__lhs), __rhs,) }) }
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: S = S { v: 1 };
    let mut b: S = S { v: 2 };
    assert!(libcc2rs::is_lt(
        (unsafe { S::operator_cmp(&raw const a, &b,) })
    ));
    assert!(libcc2rs::is_gt(
        (unsafe { S::operator_cmp(&raw const b, &a,) })
    ));
    assert!(libcc2rs::is_lteq(
        (unsafe { S::operator_cmp(&raw const a, &b,) })
    ));
    assert!(libcc2rs::is_gteq(
        (unsafe { S::operator_cmp(&raw const b, &a,) })
    ));
    assert!(!(unsafe { S::operator_eq(&raw const a, &b,) }));
    assert!({
        let __a = libcc2rs::PartialOrdering::from((unsafe { S::operator_cmp(&raw const a, &b) }));
        let __b = libcc2rs::PartialOrdering::from(libcc2rs::STRONG_ORDERING_LESS);
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
