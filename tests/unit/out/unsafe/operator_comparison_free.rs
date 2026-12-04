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
impl LessThanComparableUnsafe for S {
    unsafe fn less(a: *const S, b: *const S) -> bool {
        return (((*a).v) < ((*b).v));
    }
}
pub unsafe fn operator_lt_0(a: *const S, mut b: i32) -> bool {
    return (((*a).v) < (b));
}
pub unsafe fn operator_lt_1(mut a: i32, b: *const S) -> bool {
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
impl LessThanComparableUnsafe for V {
    unsafe fn less(a: *const Self, b: *const Self) -> bool {
        operator_lt_3((*a).clone(), (*b).clone())
    }
}
pub unsafe fn operator_eq_4(mut a: V, mut b: V) -> bool {
    return ((a.v) == (b.v));
}
pub unsafe fn operator_ne_2(mut a: V, mut b: V) -> bool {
    return ((a.v) != (b.v));
}
pub unsafe fn operator_lt_3(mut a: V, mut b: V) -> bool {
    return ((a.v) < (b.v));
}
pub unsafe fn operator_gt_5(mut a: V, mut b: V) -> bool {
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
            operator_eq_4(_a, z)
        })
    );
    assert!(
        (unsafe {
            let _a: V = x;
            operator_ne_2(_a, y)
        })
    );
    assert!(
        (unsafe {
            let _a: V = x;
            operator_lt_3(_a, y)
        })
    );
    assert!(
        (unsafe {
            let _a: V = y;
            operator_gt_5(_a, x)
        })
    );
    assert!(
        !(unsafe {
            let _a: V = y;
            operator_lt_3(_a, x)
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
            LessThanComparableUnsafe::less(_a, &b)
        })
    );
    assert!(
        (unsafe {
            let _a: *const S = &b;
            PartiallyOrderedWithUnsafe::greater(_a, &a)
        })
    );
    assert!(
        (unsafe {
            let _a: *const S = &a;
            PartiallyOrderedWithUnsafe::less_equal(_a, &c)
        })
    );
    assert!(
        (unsafe {
            let _a: *const S = &a;
            PartiallyOrderedWithUnsafe::greater_equal(_a, &c)
        })
    );
    assert!(
        !(unsafe {
            let _a: *const S = &b;
            LessThanComparableUnsafe::less(_a, &a)
        })
    );
    assert!(
        (unsafe {
            let _a: *const S = &a;
            operator_lt_0(_a, 5)
        })
    );
    assert!((unsafe { operator_lt_1(0, &a,) }));
    return 0;
}
impl PartiallyOrderedWithUnsafe for S {
    unsafe fn less(lhs: *const Self, rhs: *const Self) -> bool {
        <Self as LessThanComparableUnsafe>::less(lhs, rhs)
    }
    unsafe fn greater(a: *const S, b: *const S) -> bool {
        return (((*a).v) > ((*b).v));
    }
    unsafe fn less_equal(a: *const S, b: *const S) -> bool {
        return (((*a).v) <= ((*b).v));
    }
    unsafe fn greater_equal(a: *const S, b: *const S) -> bool {
        return (((*a).v) >= ((*b).v));
    }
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
        operator_ne_2((*a).clone(), (*b).clone())
    }
    unsafe fn equal(a: *const Self, b: *const Self) -> bool {
        operator_eq_4((*a).clone(), (*b).clone())
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
