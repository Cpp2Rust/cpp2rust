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
impl Cpp17EqualityComparableUnsafe for S {
    comparison_unsafe!(
        Cpp17EqualityComparableUnsafe,
        equal,
        is_equal,
        EqualResult = bool,
        S,
        |__lhs, __rhs| {
            (unsafe {
                let _a: *const S = __lhs;
                operator_eq_0(_a, __rhs)
            })
        }
    );
}
impl NotEqualComparableUnsafe for S {
    comparison_unsafe!(
        NotEqualComparableUnsafe,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        S,
        |__lhs, __rhs| {
            (unsafe {
                let _a: *const S = __lhs;
                operator_ne_1(_a, __rhs)
            })
        }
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
            (unsafe {
                let _a: *const S = __lhs;
                operator_lt_2(_a, __rhs)
            })
        }
    );
}
impl GreaterThanComparableUnsafe for S {
    comparison_unsafe!(
        GreaterThanComparableUnsafe,
        greater,
        is_greater,
        GreaterResult = bool,
        S,
        |__lhs, __rhs| {
            (unsafe {
                let _a: *const S = __lhs;
                operator_gt_3(_a, __rhs)
            })
        }
    );
}
impl LessEqualComparableUnsafe for S {
    comparison_unsafe!(
        LessEqualComparableUnsafe,
        less_equal,
        is_less_equal,
        LessEqualResult = bool,
        S,
        |__lhs, __rhs| {
            (unsafe {
                let _a: *const S = __lhs;
                operator_le_4(_a, __rhs)
            })
        }
    );
}
impl GreaterEqualComparableUnsafe for S {
    comparison_unsafe!(
        GreaterEqualComparableUnsafe,
        greater_equal,
        is_greater_equal,
        GreaterEqualResult = bool,
        S,
        |__lhs, __rhs| {
            (unsafe {
                let _a: *const S = __lhs;
                operator_ge_5(_a, __rhs)
            })
        }
    );
}
impl LessThanComparableUnsafe<i32> for S {
    comparison_unsafe!(
        LessThanComparableUnsafe<i32>,
        less,
        is_less,
        Result = bool,
        i32,
        |__lhs, __rhs| {
            (unsafe {
                let _a: *const S = __lhs;
                operator_lt_6(_a, (*__rhs))
            })
        }
    );
}
impl LessThanComparableUnsafe<S> for i32 {
    comparison_unsafe!(
        LessThanComparableUnsafe<S>,
        less,
        is_less,
        Result = bool,
        S,
        |__lhs, __rhs| {
            (unsafe {
                let _a: i32 = (*__lhs);
                operator_lt_7(_a, __rhs)
            })
        }
    );
}
pub unsafe fn operator_eq_0(a: *const S, b: *const S) -> bool {
    return (((*a).v) == ((*b).v));
}
pub unsafe fn operator_ne_1(a: *const S, b: *const S) -> bool {
    return (((*a).v) != ((*b).v));
}
pub unsafe fn operator_lt_2(a: *const S, b: *const S) -> bool {
    return (((*a).v) < ((*b).v));
}
pub unsafe fn operator_gt_3(a: *const S, b: *const S) -> bool {
    return (((*a).v) > ((*b).v));
}
pub unsafe fn operator_le_4(a: *const S, b: *const S) -> bool {
    return (((*a).v) <= ((*b).v));
}
pub unsafe fn operator_ge_5(a: *const S, b: *const S) -> bool {
    return (((*a).v) >= ((*b).v));
}
pub unsafe fn operator_lt_6(a: *const S, mut b: i32) -> bool {
    return (((*a).v) < (b));
}
pub unsafe fn operator_lt_7(mut a: i32, b: *const S) -> bool {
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
impl Cpp17EqualityComparableUnsafe for V {
    comparison_unsafe!(
        Cpp17EqualityComparableUnsafe,
        equal,
        is_equal,
        EqualResult = bool,
        V,
        |__lhs, __rhs| {
            (unsafe {
                let _a: V = (*__lhs);
                operator_eq_8(_a, (*__rhs))
            })
        }
    );
}
impl NotEqualComparableUnsafe for V {
    comparison_unsafe!(
        NotEqualComparableUnsafe,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        V,
        |__lhs, __rhs| {
            (unsafe {
                let _a: V = (*__lhs);
                operator_ne_9(_a, (*__rhs))
            })
        }
    );
}
impl LessThanComparableUnsafe for V {
    comparison_unsafe!(
        LessThanComparableUnsafe,
        less,
        is_less,
        Result = bool,
        V,
        |__lhs, __rhs| {
            (unsafe {
                let _a: V = (*__lhs);
                operator_lt_10(_a, (*__rhs))
            })
        }
    );
}
impl GreaterThanComparableUnsafe for V {
    comparison_unsafe!(
        GreaterThanComparableUnsafe,
        greater,
        is_greater,
        GreaterResult = bool,
        V,
        |__lhs, __rhs| {
            (unsafe {
                let _a: V = (*__lhs);
                operator_gt_11(_a, (*__rhs))
            })
        }
    );
}
pub unsafe fn operator_eq_8(mut a: V, mut b: V) -> bool {
    return ((a.v) == (b.v));
}
pub unsafe fn operator_ne_9(mut a: V, mut b: V) -> bool {
    return ((a.v) != (b.v));
}
pub unsafe fn operator_lt_10(mut a: V, mut b: V) -> bool {
    return ((a.v) < (b.v));
}
pub unsafe fn operator_gt_11(mut a: V, mut b: V) -> bool {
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
            operator_ne_9(_a, y)
        })
    );
    assert!(
        (unsafe {
            let _a: V = x;
            operator_lt_10(_a, y)
        })
    );
    assert!(
        (unsafe {
            let _a: V = y;
            operator_gt_11(_a, x)
        })
    );
    assert!(
        !(unsafe {
            let _a: V = y;
            operator_lt_10(_a, x)
        })
    );
    let mut a: S = S { v: 1 };
    let mut b: S = S { v: 2 };
    let mut c: S = S { v: 1 };
    assert!(
        (unsafe {
            let _a: *const S = &a;
            operator_eq_0(_a, &c)
        })
    );
    assert!(
        (unsafe {
            let _a: *const S = &a;
            operator_ne_1(_a, &b)
        })
    );
    assert!(
        (unsafe {
            let _a: *const S = &a;
            operator_lt_2(_a, &b)
        })
    );
    assert!(
        (unsafe {
            let _a: *const S = &b;
            operator_gt_3(_a, &a)
        })
    );
    assert!(
        (unsafe {
            let _a: *const S = &a;
            operator_le_4(_a, &c)
        })
    );
    assert!(
        (unsafe {
            let _a: *const S = &a;
            operator_ge_5(_a, &c)
        })
    );
    assert!(
        !(unsafe {
            let _a: *const S = &b;
            operator_lt_2(_a, &a)
        })
    );
    assert!(
        (unsafe {
            let _a: *const S = &a;
            operator_lt_6(_a, 5)
        })
    );
    assert!((unsafe { operator_lt_7(0, &a,) }));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
