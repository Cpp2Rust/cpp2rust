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
)]
pub struct S {
    pub a: i32,
    pub b: i32,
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
            WeaklyEqualityComparableWithUnsafe::equal(&*(_x), &s2)
        })
    );
    assert!(
        (unsafe {
            let _x: *const S = &s1;
            operator_ne_0(_x, &s3)
        })
    );
    assert!(
        !(unsafe {
            let _x: *const S = &s1;
            WeaklyEqualityComparableWithUnsafe::equal(&*(_x), &s3)
        })
    );
    assert!(
        (unsafe {
            let _x: *const S = &s1;
            operator_lt_1(_x, &s3)
        })
    );
    assert!(
        !(unsafe {
            let _x: *const S = &s3;
            operator_lt_1(_x, &s1)
        })
    );
    assert!(((unsafe { compare_2(&s1, &s3,) }) == (-1_i32)));
    assert!(((unsafe { compare_2(&s3, &s1,) }) == (1)));
    assert!(((unsafe { compare_2(&s1, &s2,) }) == (0)));
    return 0;
}
impl WeaklyEqualityComparableWithUnsafe for S {
    unsafe fn equal(&self, __rhs: *const Self) -> bool {
        let x: *const S = self as *const S;
        let y: *const S = (&*__rhs) as *const S;
        return (((*x).a) == ((*y).a)) && (((*x).b) == ((*y).b));
    }
}
pub unsafe fn operator_ne_0(x: *const S, y: *const S) -> bool {
    return !(unsafe {
        let _x: *const S = x;
        WeaklyEqualityComparableWithUnsafe::equal(&*(_x), y)
    });
}
pub unsafe fn operator_lt_1(x: *const S, y: *const S) -> bool {
    return (((*x).a) < ((*y).a)) || ((((*x).a) == ((*y).a)) && (((*x).b) < ((*y).b)));
}
pub unsafe fn compare_2(x: *const S, y: *const S) -> i32 {
    if (unsafe {
        let _x: *const S = x;
        operator_lt_1(_x, y)
    }) {
        return -1_i32;
    }
    if (unsafe {
        let _x: *const S = y;
        operator_lt_1(_x, x)
    }) {
        return 1;
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
