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
    pub a: i32,
    pub b: i32,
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
        __return.write(
            (unsafe {
                let _x: *const S = __lhs;
                operator_eq_0(_x, __rhs)
            }),
        );
    }
    unsafe fn is_equal(__lhs: LvalueRefUnsafe<Const<S>>, __rhs: LvalueRefUnsafe<Const<S>>) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        return (unsafe {
            let _x: *const S = __lhs;
            operator_eq_0(_x, __rhs)
        });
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
        __return.write(
            (unsafe {
                let _x: *const S = __lhs;
                operator_ne_1(_x, __rhs)
            }),
        );
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        return (unsafe {
            let _x: *const S = __lhs;
            operator_ne_1(_x, __rhs)
        });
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
        __return.write(
            (unsafe {
                let _x: *const S = __lhs;
                operator_lt_2(_x, __rhs)
            }),
        );
    }
    unsafe fn is_less(__lhs: LvalueRefUnsafe<Const<S>>, __rhs: LvalueRefUnsafe<Const<S>>) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        return (unsafe {
            let _x: *const S = __lhs;
            operator_lt_2(_x, __rhs)
        });
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s1: S = S { a: 1, b: 2 };
    let mut s2: S = S { a: 1, b: 2 };
    let mut s3: S = S { a: 1, b: 3 };
    assert!(
        (unsafe {
            let _x: *const S = &s1;
            operator_eq_0(_x, &s2)
        })
    );
    assert!(
        (unsafe {
            let _x: *const S = &s1;
            operator_ne_1(_x, &s3)
        })
    );
    assert!(
        !(unsafe {
            let _x: *const S = &s1;
            operator_eq_0(_x, &s3)
        })
    );
    assert!(
        (unsafe {
            let _x: *const S = &s1;
            operator_lt_2(_x, &s3)
        })
    );
    assert!(
        !(unsafe {
            let _x: *const S = &s3;
            operator_lt_2(_x, &s1)
        })
    );
    assert!(((unsafe { compare_3(&s1, &s3,) }) == (-1_i32)));
    assert!(((unsafe { compare_3(&s3, &s1,) }) == (1)));
    assert!(((unsafe { compare_3(&s1, &s2,) }) == (0)));
    return 0;
}
pub unsafe fn operator_eq_0(x: *const S, y: *const S) -> bool {
    return (((*x).a) == ((*y).a)) && (((*x).b) == ((*y).b));
}
pub unsafe fn operator_ne_1(x: *const S, y: *const S) -> bool {
    return !(unsafe {
        let _x: *const S = x;
        operator_eq_0(_x, y)
    });
}
pub unsafe fn operator_lt_2(x: *const S, y: *const S) -> bool {
    return (((*x).a) < ((*y).a)) || ((((*x).a) == ((*y).a)) && (((*x).b) < ((*y).b)));
}
pub unsafe fn compare_3(x: *const S, y: *const S) -> i32 {
    if (unsafe {
        let _x: *const S = x;
        operator_lt_2(_x, y)
    }) {
        return -1_i32;
    }
    if (unsafe {
        let _x: *const S = y;
        operator_lt_2(_x, x)
    }) {
        return 1;
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
