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
    pub unsafe fn operator_eq_1(this: *const Self, mut o: i32) -> i32 {
        return if (((*this).v) == (o)) { 1 } else { 0 };
    }
    pub unsafe fn operator_eq_2(this: *const Self, mut o: i64) -> i32 {
        return if (((*this).v as i64) == (o)) { 2 } else { 0 };
    }
    pub unsafe fn operator_eq_3(this: *const Self, mut o: f64) -> i32 {
        return if (((*this).v as f64) == (o)) { 3 } else { 0 };
    }
    pub unsafe fn operator_add(this: *const Self, o: *const S) -> i32 {
        return (((*this).v) + ((*o).v));
    }
    pub unsafe fn operator_sub(this: *const Self, mut o: S) -> i32 {
        return (((*this).v) - (o.v));
    }
    pub unsafe fn operator_mul_6(this: *const Self, o: *const S) -> i32 {
        return (((*this).v) * ((*o).v));
    }
    pub unsafe fn operator_mul_7(this: *const Self, mut o: i32) -> i32 {
        return ((((*this).v) * (o)) + (1));
    }
}
impl Cpp17EqualityComparableUnsafe<i32> for S {
    type EqualResult = i32;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<i32>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const i32);
        __return.write((unsafe { S::operator_eq_1(&raw const (*__lhs), (*__rhs)) }));
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<i32>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const i32);
        return ((unsafe { S::operator_eq_1(&raw const (*__lhs), (*__rhs)) }) != 0);
    }
}
impl Cpp17EqualityComparableUnsafe<S> for i32 {
    type EqualResult = i32;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<i32>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const i32);
        let __rhs = (__rhs.as_ptr() as *const S);
        __return.write(
            (unsafe {
                let _a: i32 = (*__lhs);
                operator_eq_0(_a, (*__rhs))
            }),
        );
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<i32>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const i32);
        let __rhs = (__rhs.as_ptr() as *const S);
        return ((unsafe {
            let _a: i32 = (*__lhs);
            operator_eq_0(_a, (*__rhs))
        }) != 0);
    }
}
impl Cpp17EqualityComparableUnsafe<i64> for S {
    type EqualResult = i32;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<i64>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const i64);
        __return.write((unsafe { S::operator_eq_2(&raw const (*__lhs), (*__rhs)) }));
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<i64>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const i64);
        return ((unsafe { S::operator_eq_2(&raw const (*__lhs), (*__rhs)) }) != 0);
    }
}
impl Cpp17EqualityComparableUnsafe<S> for i64 {
    type EqualResult = i32;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<i64>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const i64);
        let __rhs = (__rhs.as_ptr() as *const S);
        __return.write(
            (unsafe {
                let _a: i64 = (*__lhs);
                operator_eq_1(_a, __rhs)
            }),
        );
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<i64>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const i64);
        let __rhs = (__rhs.as_ptr() as *const S);
        return ((unsafe {
            let _a: i64 = (*__lhs);
            operator_eq_1(_a, __rhs)
        }) != 0);
    }
}
impl Cpp17EqualityComparableUnsafe<f64> for S {
    type EqualResult = i32;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<f64>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const f64);
        __return.write((unsafe { S::operator_eq_3(&raw const (*__lhs), (*__rhs)) }));
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<f64>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const f64);
        return ((unsafe { S::operator_eq_3(&raw const (*__lhs), (*__rhs)) }) != 0);
    }
}
pub unsafe fn operator_div_2(a: *const S, b: *const S) -> i32 {
    return (((*a).v) / ((*b).v));
}
pub unsafe fn operator_div_3(mut a: S, mut b: i32) -> i32 {
    return (((a.v) / (b)) + (1));
}
pub unsafe fn operator_rem_4(mut a: S, mut b: S) -> i32 {
    return ((a.v) % (b.v));
}
pub unsafe fn operator_rem_5(a: *const S, mut b: i32) -> i32 {
    return ((((*a).v) % (b)) + (1));
}
pub unsafe fn operator_eq_0(mut a: i32, mut b: S) -> i32 {
    return if ((a) == (b.v)) { 4 } else { 0 };
}
pub unsafe fn operator_eq_1(mut a: i64, b: *const S) -> i32 {
    return if ((a) == ((*b).v as i64)) { 5 } else { 0 };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s: S = S { v: 6 };
    let mut t: S = S { v: 4 };
    assert!(((unsafe { S::operator_eq_1(&raw const s, 6,) }) == (1)));
    assert!(((unsafe { S::operator_eq_2(&raw const s, 6_i64,) }) == (2)));
    assert!(((unsafe { S::operator_eq_3(&raw const s, 6_f64,) }) == (3)));
    assert!(((unsafe { S::operator_eq_1(&raw const s, 7,) }) == (0)));
    assert!(((unsafe { S::operator_add(&raw const s, &t,) }) == (10)));
    assert!(((unsafe { S::operator_sub(&raw const s, t,) }) == (2)));
    assert!(((unsafe { S::operator_mul_6(&raw const s, &t,) }) == (24)));
    assert!(((unsafe { S::operator_mul_7(&raw const s, 2,) }) == (13)));
    assert!(
        ((unsafe {
            let _a: *const S = &s;
            operator_div_2(_a, &t)
        }) == (1))
    );
    assert!(
        ((unsafe {
            let _a: S = s;
            operator_div_3(_a, 4)
        }) == (2))
    );
    assert!(
        ((unsafe {
            let _a: S = s;
            operator_rem_4(_a, t)
        }) == (2))
    );
    assert!(
        ((unsafe {
            let _a: *const S = &s;
            operator_rem_5(_a, 4)
        }) == (3))
    );
    assert!(((unsafe { operator_eq_0(6, s,) }) == (4)));
    assert!(((unsafe { operator_eq_1(6_i64, &s,) }) == (5)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
