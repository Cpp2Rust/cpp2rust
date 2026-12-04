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
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        __return.write((unsafe { S::operator_eq(&raw const (*__lhs), __rhs) }));
    }
    unsafe fn is_equal(__lhs: LvalueRefUnsafe<Const<S>>, __rhs: LvalueRefUnsafe<Const<S>>) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        return (unsafe { S::operator_eq(&raw const (*__lhs), __rhs) });
    }
}
impl WeaklyEqualityComparableWithUnsafe for S {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        __return.write((unsafe { S::operator_ne(&raw const (*__lhs), __rhs) }));
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        return (unsafe { S::operator_ne(&raw const (*__lhs), __rhs) });
    }
}
impl LessThanComparableUnsafe for S {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        __return.write((unsafe { S::operator_lt_3(&raw const (*__lhs), __rhs) }));
    }
    unsafe fn is_less(__lhs: LvalueRefUnsafe<Const<S>>, __rhs: LvalueRefUnsafe<Const<S>>) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        return (unsafe { S::operator_lt_3(&raw const (*__lhs), __rhs) });
    }
}
impl PartiallyOrderedWithUnsafe for S {
    type LessResult = bool;
    unsafe fn less(
        __return: *mut Self::LessResult,
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        __return.write((unsafe { S::operator_lt_3(&raw const (*__lhs), __rhs) }));
    }
    unsafe fn is_less(__lhs: LvalueRefUnsafe<Const<S>>, __rhs: LvalueRefUnsafe<Const<S>>) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        return (unsafe { S::operator_lt_3(&raw const (*__lhs), __rhs) });
    }
    type GreaterResult = bool;
    unsafe fn greater(
        __return: *mut Self::GreaterResult,
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        __return.write((unsafe { S::operator_gt(&raw const (*__lhs), __rhs) }));
    }
    unsafe fn is_greater(
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        return (unsafe { S::operator_gt(&raw const (*__lhs), __rhs) });
    }
    type LessEqualResult = bool;
    unsafe fn less_equal(
        __return: *mut Self::LessEqualResult,
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        __return.write((unsafe { S::operator_le(&raw const (*__lhs), __rhs) }));
    }
    unsafe fn is_less_equal(
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        return (unsafe { S::operator_le(&raw const (*__lhs), __rhs) });
    }
    type GreaterEqualResult = bool;
    unsafe fn greater_equal(
        __return: *mut Self::GreaterEqualResult,
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        __return.write((unsafe { S::operator_ge(&raw const (*__lhs), __rhs) }));
    }
    unsafe fn is_greater_equal(
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        return (unsafe { S::operator_ge(&raw const (*__lhs), __rhs) });
    }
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
