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
    pub unsafe fn operator_eq(this: *const Self, o: *const S) -> bool {
        return (((*this).v) == ((*o).v));
    }
    pub unsafe fn operator_ne(this: *const Self, o: *const S) -> bool {
        return (((*this).v) != ((*o).v));
    }
    pub unsafe fn operator_lt_3(this: *const Self, o: *const S) -> bool {
        return (((*this).v) < ((*o).v));
    }
    pub unsafe fn operator_gt(this: *const Self, o: *const S) -> bool {
        return (((*this).v) > ((*o).v));
    }
    pub unsafe fn operator_le(this: *const Self, o: *const S) -> bool {
        return (((*this).v) <= ((*o).v));
    }
    pub unsafe fn operator_ge(this: *const Self, o: *const S) -> bool {
        return (((*this).v) >= ((*o).v));
    }
    pub unsafe fn operator_lt_7(this: *const Self, mut o: i32) -> bool {
        return (((*this).v) < (o));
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
impl NotEqualComparableUnsafe for S {
    comparison_unsafe!(
        NotEqualComparableUnsafe,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        S,
        |__lhs, __rhs| { (unsafe { S::operator_ne(&raw const (*__lhs), __rhs,) }) }
    );
}
impl LessThanComparableUnsafe for S {
    comparison_unsafe!(
        LessThanComparableUnsafe,
        less,
        is_less,
        Result = bool,
        S,
        |__lhs, __rhs| { (unsafe { S::operator_lt_3(&raw const (*__lhs), __rhs,) }) }
    );
}
impl GreaterThanComparableUnsafe for S {
    comparison_unsafe!(
        GreaterThanComparableUnsafe,
        greater,
        is_greater,
        GreaterResult = bool,
        S,
        |__lhs, __rhs| { (unsafe { S::operator_gt(&raw const (*__lhs), __rhs,) }) }
    );
}
impl LessEqualComparableUnsafe for S {
    comparison_unsafe!(
        LessEqualComparableUnsafe,
        less_equal,
        is_less_equal,
        LessEqualResult = bool,
        S,
        |__lhs, __rhs| { (unsafe { S::operator_le(&raw const (*__lhs), __rhs,) }) }
    );
}
impl GreaterEqualComparableUnsafe for S {
    comparison_unsafe!(
        GreaterEqualComparableUnsafe,
        greater_equal,
        is_greater_equal,
        GreaterEqualResult = bool,
        S,
        |__lhs, __rhs| { (unsafe { S::operator_ge(&raw const (*__lhs), __rhs,) }) }
    );
}
impl LessThanComparableUnsafe<i32> for S {
    comparison_unsafe!(
        LessThanComparableUnsafe<i32>,
        less,
        is_less,
        Result = bool,
        i32,
        |__lhs, __rhs| { (unsafe { S::operator_lt_7(&raw const (*__lhs), (*__rhs),) }) }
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
    let mut c: S = S { v: 1 };
    assert!((unsafe { S::operator_eq(&raw const a, &c,) }));
    assert!((unsafe { S::operator_ne(&raw const a, &b,) }));
    assert!((unsafe { S::operator_lt_3(&raw const a, &b,) }));
    assert!((unsafe { S::operator_gt(&raw const b, &a,) }));
    assert!((unsafe { S::operator_le(&raw const a, &c,) }));
    assert!((unsafe { S::operator_ge(&raw const a, &c,) }));
    assert!(!(unsafe { S::operator_lt_3(&raw const b, &a,) }));
    assert!((unsafe { S::operator_lt_7(&raw const a, 5,) }));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
