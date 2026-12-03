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
impl std::cmp::Ord for S {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        unsafe {
            if operator_lt_0((self as *const Self), (other as *const Self)) {
                std::cmp::Ordering::Less
            } else if operator_lt_0((other as *const Self), (self as *const Self)) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        }
    }
}
impl std::cmp::PartialOrd for S {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl std::cmp::PartialEq for S {
    fn eq(&self, other: &Self) -> bool {
        unsafe {
            WeaklyEqualityComparableWithUnsafe::equal((self as *const Self), (other as *const Self))
        }
    }
}
impl std::cmp::Eq for S {}
pub unsafe fn operator_lt_0(a: *const S, b: *const S) -> bool {
    return (((*a).v) < ((*b).v));
}
pub unsafe fn operator_gt_1(a: *const S, b: *const S) -> bool {
    return (((*a).v) > ((*b).v));
}
pub unsafe fn operator_le_2(a: *const S, b: *const S) -> bool {
    return (((*a).v) <= ((*b).v));
}
pub unsafe fn operator_ge_3(a: *const S, b: *const S) -> bool {
    return (((*a).v) >= ((*b).v));
}
pub unsafe fn operator_lt_4(a: *const S, mut b: i32) -> bool {
    return (((*a).v) < (b));
}
pub unsafe fn operator_lt_5(mut a: i32, b: *const S) -> bool {
    return ((a) < ((*b).v));
}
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
pub struct V {
    pub v: i32,
}
impl std::cmp::Ord for V {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        unsafe {
            if operator_lt_7(
                (*(self as *const Self)).clone(),
                (*(other as *const Self)).clone(),
            ) {
                std::cmp::Ordering::Less
            } else if operator_lt_7(
                (*(other as *const Self)).clone(),
                (*(self as *const Self)).clone(),
            ) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        }
    }
}
impl std::cmp::PartialOrd for V {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl std::cmp::PartialEq for V {
    fn eq(&self, other: &Self) -> bool {
        unsafe {
            operator_eq_8(
                (*(self as *const Self)).clone(),
                (*(other as *const Self)).clone(),
            )
        }
    }
}
impl std::cmp::Eq for V {}
pub unsafe fn operator_eq_8(mut a: V, mut b: V) -> bool {
    return ((a.v) == (b.v));
}
pub unsafe fn operator_ne_6(mut a: V, mut b: V) -> bool {
    return ((a.v) != (b.v));
}
pub unsafe fn operator_lt_7(mut a: V, mut b: V) -> bool {
    return ((a.v) < (b.v));
}
pub unsafe fn operator_gt_9(mut a: V, mut b: V) -> bool {
    return ((a.v) > (b.v));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x: V = V { v: 1 };
    let mut y: V = V { v: 2 };
    let mut z: V = V { v: 1 };
    assert!(
        (unsafe {
            let _a: V = x;
            operator_eq_8(_a, z)
        })
    );
    assert!(
        (unsafe {
            let _a: V = x;
            operator_ne_6(_a, y)
        })
    );
    assert!(
        (unsafe {
            let _a: V = x;
            operator_lt_7(_a, y)
        })
    );
    assert!(
        (unsafe {
            let _a: V = y;
            operator_gt_9(_a, x)
        })
    );
    assert!(
        !(unsafe {
            let _a: V = y;
            operator_lt_7(_a, x)
        })
    );
    let mut a: S = S { v: 1 };
    let mut b: S = S { v: 2 };
    let mut c: S = S { v: 1 };
    assert!(
        (unsafe {
            let _a: *const S = &a;
            WeaklyEqualityComparableWithUnsafe::equal(_a, &c)
        })
    );
    assert!(
        (unsafe {
            let _a: *const S = &a;
            WeaklyEqualityComparableWithUnsafe::not_equal(_a, &b)
        })
    );
    assert!(
        (unsafe {
            let _a: *const S = &a;
            operator_lt_0(_a, &b)
        })
    );
    assert!(
        (unsafe {
            let _a: *const S = &b;
            operator_gt_1(_a, &a)
        })
    );
    assert!(
        (unsafe {
            let _a: *const S = &a;
            operator_le_2(_a, &c)
        })
    );
    assert!(
        (unsafe {
            let _a: *const S = &a;
            operator_ge_3(_a, &c)
        })
    );
    assert!(
        !(unsafe {
            let _a: *const S = &b;
            operator_lt_0(_a, &a)
        })
    );
    assert!(
        (unsafe {
            let _a: *const S = &a;
            operator_lt_4(_a, 5)
        })
    );
    assert!((unsafe { operator_lt_5(0, &a,) }));
    return 0;
}
impl WeaklyEqualityComparableWithUnsafe for S {
    unsafe fn equal(a: *const S, b: *const S) -> bool {
        return (((*a).v) == ((*b).v));
    }
    unsafe fn not_equal(a: *const S, b: *const S) -> bool {
        return (((*a).v) != ((*b).v));
    }
}
impl WeaklyEqualityComparableWithUnsafe for V {
    unsafe fn not_equal(a: *const Self, b: *const Self) -> bool {
        operator_ne_6((*a).clone(), (*b).clone())
    }
    unsafe fn equal(a: *const Self, b: *const Self) -> bool {
        operator_eq_8((*a).clone(), (*b).clone())
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
