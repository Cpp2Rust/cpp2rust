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
    pub unsafe fn operator_eq(this: *const Self, mut o: i32) -> bool {
        return (((*this).v) == (o));
    }
    pub unsafe fn operator_ne(this: *const Self, mut o: i32) -> bool {
        return (((*this).v) != (o));
    }
    pub unsafe fn operator_lt(this: *const Self, mut o: i32) -> bool {
        return (((*this).v) < (o));
    }
    pub unsafe fn operator_gt(this: *const Self, mut o: f64) -> bool {
        return (((*this).v as f64) > (o));
    }
    pub unsafe fn operator_le(this: *const Self, mut o: i64) -> bool {
        return (((*this).v as i64) <= (o));
    }
    pub unsafe fn operator_ge(this: *const Self, mut o: *const libc::c_char) -> bool {
        return (((*this).v) >= (((*o) as i32) - (('0' as libc::c_char) as i32)));
    }
}
impl Cpp17EqualityComparableUnsafe<i32> for S {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<i32>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const i32);
        __return.write((unsafe { S::operator_eq(&raw const (*__lhs), (*__rhs)) }));
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<i32>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const i32);
        return (unsafe { S::operator_eq(&raw const (*__lhs), (*__rhs)) });
    }
}
impl Cpp17EqualityComparableUnsafe<S> for i32 {
    type EqualResult = bool;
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
                operator_eq_0(_a, __rhs)
            }),
        );
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<i32>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const i32);
        let __rhs = (__rhs.as_ptr() as *const S);
        return (unsafe {
            let _a: i32 = (*__lhs);
            operator_eq_0(_a, __rhs)
        });
    }
}
impl WeaklyEqualityComparableWithUnsafe<i32> for S {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<i32>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const i32);
        __return.write((unsafe { S::operator_ne(&raw const (*__lhs), (*__rhs)) }));
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<i32>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const i32);
        return (unsafe { S::operator_ne(&raw const (*__lhs), (*__rhs)) });
    }
}
impl WeaklyEqualityComparableWithUnsafe<S> for i32 {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<i32>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const i32);
        let __rhs = (__rhs.as_ptr() as *const S);
        __return.write(
            (unsafe {
                let _a: i32 = (*__lhs);
                operator_ne_1(_a, __rhs)
            }),
        );
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<i32>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const i32);
        let __rhs = (__rhs.as_ptr() as *const S);
        return (unsafe {
            let _a: i32 = (*__lhs);
            operator_ne_1(_a, __rhs)
        });
    }
}
impl Cpp17EqualityComparableUnsafe<f64> for S {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<f64>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const f64);
        __return.write((unsafe { S::operator_eq(&raw const (*__lhs), ((*__rhs) as i32)) }));
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<f64>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const f64);
        return (unsafe { S::operator_eq(&raw const (*__lhs), ((*__rhs) as i32)) });
    }
}
impl Cpp17EqualityComparableUnsafe<S> for f64 {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<f64>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const f64);
        let __rhs = (__rhs.as_ptr() as *const S);
        __return.write(
            (unsafe {
                let _a: i32 = ((*__lhs) as i32);
                operator_eq_0(_a, __rhs)
            }),
        );
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<f64>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const f64);
        let __rhs = (__rhs.as_ptr() as *const S);
        return (unsafe {
            let _a: i32 = ((*__lhs) as i32);
            operator_eq_0(_a, __rhs)
        });
    }
}
impl WeaklyEqualityComparableWithUnsafe<f64> for S {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<f64>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const f64);
        __return.write((unsafe { S::operator_ne(&raw const (*__lhs), ((*__rhs) as i32)) }));
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<f64>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const f64);
        return (unsafe { S::operator_ne(&raw const (*__lhs), ((*__rhs) as i32)) });
    }
}
impl WeaklyEqualityComparableWithUnsafe<S> for f64 {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<f64>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const f64);
        let __rhs = (__rhs.as_ptr() as *const S);
        __return.write(
            (unsafe {
                let _a: i32 = ((*__lhs) as i32);
                operator_ne_1(_a, __rhs)
            }),
        );
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<f64>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const f64);
        let __rhs = (__rhs.as_ptr() as *const S);
        return (unsafe {
            let _a: i32 = ((*__lhs) as i32);
            operator_ne_1(_a, __rhs)
        });
    }
}
impl Cpp17EqualityComparableUnsafe<i64> for S {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<i64>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const i64);
        __return.write((unsafe { S::operator_eq(&raw const (*__lhs), ((*__rhs) as i32)) }));
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<i64>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const i64);
        return (unsafe { S::operator_eq(&raw const (*__lhs), ((*__rhs) as i32)) });
    }
}
impl Cpp17EqualityComparableUnsafe<S> for i64 {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<i64>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const i64);
        let __rhs = (__rhs.as_ptr() as *const S);
        __return.write(
            (unsafe {
                let _a: i32 = ((*__lhs) as i32);
                operator_eq_0(_a, __rhs)
            }),
        );
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<i64>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const i64);
        let __rhs = (__rhs.as_ptr() as *const S);
        return (unsafe {
            let _a: i32 = ((*__lhs) as i32);
            operator_eq_0(_a, __rhs)
        });
    }
}
impl WeaklyEqualityComparableWithUnsafe<i64> for S {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<i64>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const i64);
        __return.write((unsafe { S::operator_ne(&raw const (*__lhs), ((*__rhs) as i32)) }));
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<i64>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const i64);
        return (unsafe { S::operator_ne(&raw const (*__lhs), ((*__rhs) as i32)) });
    }
}
impl WeaklyEqualityComparableWithUnsafe<S> for i64 {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<i64>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const i64);
        let __rhs = (__rhs.as_ptr() as *const S);
        __return.write(
            (unsafe {
                let _a: i32 = ((*__lhs) as i32);
                operator_ne_1(_a, __rhs)
            }),
        );
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<i64>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const i64);
        let __rhs = (__rhs.as_ptr() as *const S);
        return (unsafe {
            let _a: i32 = ((*__lhs) as i32);
            operator_ne_1(_a, __rhs)
        });
    }
}
pub unsafe fn operator_eq_0(mut a: i32, b: *const S) -> bool {
    return ((a) == ((*b).v));
}
pub unsafe fn operator_ne_1(mut a: i32, b: *const S) -> bool {
    return ((a) != ((*b).v));
}
pub unsafe fn operator_lt_2(mut a: i32, b: *const S) -> bool {
    return ((a) < ((*b).v));
}
pub unsafe fn operator_gt_3(mut a: f64, b: *const S) -> bool {
    return ((a) > ((*b).v as f64));
}
pub unsafe fn operator_le_4(mut a: i64, b: *const S) -> bool {
    return ((a) <= ((*b).v as i64));
}
pub unsafe fn operator_ge_5(mut a: *const libc::c_char, b: *const S) -> bool {
    return ((((*a) as i32) - (('0' as libc::c_char) as i32)) >= ((*b).v));
}
pub unsafe fn operator_lt_6(a: *mut S, mut b: i32) -> bool {
    return ((((*a).v) + (1)) < (b));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s: S = S { v: 5 };
    let cs: *const S = &s;
    assert!((unsafe { S::operator_eq(&raw const (*cs), 5,) }));
    assert!((unsafe { S::operator_ne(&raw const (*cs), 4,) }));
    assert!((unsafe { S::operator_lt(&raw const (*cs), 6,) }));
    assert!((unsafe { S::operator_gt(&raw const (*cs), 4.5_f64,) }));
    assert!((unsafe { S::operator_le(&raw const (*cs), 5_i64,) }));
    assert!((unsafe { S::operator_ge(&raw const (*cs), c"3".as_ptr(),) }));
    assert!((unsafe { operator_eq_0(5, &s,) }));
    assert!((unsafe { operator_ne_1(4, &s,) }));
    assert!((unsafe { operator_lt_2(4, &s,) }));
    assert!((unsafe { operator_gt_3(5.5_f64, &s,) }));
    assert!((unsafe { operator_le_4(5_i64, &s,) }));
    assert!((unsafe { operator_ge_5(c"7".as_ptr(), &s,) }));
    assert!(
        (unsafe {
            let _a: *mut S = &mut s;
            operator_lt_6(_a, 7)
        })
    );
    assert!(
        !(unsafe {
            let _a: *mut S = &mut s;
            operator_lt_6(_a, 6)
        })
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
