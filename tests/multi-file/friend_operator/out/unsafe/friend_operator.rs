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
            WeaklyEqualityComparableWithUnsafe::equal(_x, &s2)
        })
    );
    assert!(
        (unsafe {
            let _x: *const S = &s1;
            WeaklyEqualityComparableWithUnsafe::not_equal(_x, &s3)
        })
    );
    assert!(
        !(unsafe {
            let _x: *const S = &s1;
            WeaklyEqualityComparableWithUnsafe::equal(_x, &s3)
        })
    );
    assert!(
        (unsafe {
            let _x: *const S = &s1;
            LessThanComparableUnsafe::less(_x, &s3)
        })
    );
    assert!(
        !(unsafe {
            let _x: *const S = &s3;
            LessThanComparableUnsafe::less(_x, &s1)
        })
    );
    assert!(((unsafe { compare_0(&s1, &s3,) }) == (-1_i32)));
    assert!(((unsafe { compare_0(&s3, &s1,) }) == (1)));
    assert!(((unsafe { compare_0(&s1, &s2,) }) == (0)));
    return 0;
}
impl LessThanComparableUnsafe for S {
    unsafe fn less(x: *const S, y: *const S) -> bool {
        return (((*x).a) < ((*y).a)) || ((((*x).a) == ((*y).a)) && (((*x).b) < ((*y).b)));
    }
}
pub unsafe fn compare_0(x: *const S, y: *const S) -> i32 {
    if (unsafe {
        let _x: *const S = x;
        LessThanComparableUnsafe::less(_x, y)
    }) {
        return -1_i32;
    }
    if (unsafe {
        let _x: *const S = y;
        LessThanComparableUnsafe::less(_x, x)
    }) {
        return 1;
    }
    return 0;
}
impl WeaklyEqualityComparableWithUnsafe for S {
    unsafe fn equal(x: *const S, y: *const S) -> bool {
        return (((*x).a) == ((*y).a)) && (((*x).b) == ((*y).b));
    }
    unsafe fn not_equal(x: *const S, y: *const S) -> bool {
        return !(unsafe {
            let _x: *const S = x;
            WeaklyEqualityComparableWithUnsafe::equal(_x, y)
        });
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
