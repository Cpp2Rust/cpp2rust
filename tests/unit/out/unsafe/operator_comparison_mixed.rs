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
    comparison_unsafe!(
        Cpp17EqualityComparableUnsafe<i32>,
        equal,
        is_equal,
        EqualResult = bool,
        i32,
        |__lhs, __rhs| { (unsafe { S::operator_eq(&raw const (*__lhs), (*__rhs),) }) }
    );
}
impl Cpp17EqualityComparableUnsafe<S> for i32 {
    comparison_unsafe!(
        Cpp17EqualityComparableUnsafe<S>,
        equal,
        is_equal,
        EqualResult = bool,
        S,
        |__lhs, __rhs| {
            (unsafe {
                let _a: i32 = (*__lhs);
                operator_eq_0(_a, __rhs)
            })
        }
    );
}
impl NotEqualComparableUnsafe<i32> for S {
    comparison_unsafe!(
        NotEqualComparableUnsafe<i32>,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        i32,
        |__lhs, __rhs| { (unsafe { S::operator_ne(&raw const (*__lhs), (*__rhs),) }) }
    );
}
impl NotEqualComparableUnsafe<S> for i32 {
    comparison_unsafe!(
        NotEqualComparableUnsafe<S>,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        S,
        |__lhs, __rhs| {
            (unsafe {
                let _a: i32 = (*__lhs);
                operator_ne_1(_a, __rhs)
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
        |__lhs, __rhs| { (unsafe { S::operator_lt(&raw const (*__lhs), (*__rhs),) }) }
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
                operator_lt_2(_a, __rhs)
            })
        }
    );
}
impl GreaterThanComparableUnsafe<i32> for S {
    comparison_unsafe!(
        GreaterThanComparableUnsafe<i32>,
        greater,
        is_greater,
        GreaterResult = bool,
        i32,
        |__lhs, __rhs| { (unsafe { S::operator_gt(&raw const (*__lhs), ((*__rhs) as f64),) }) }
    );
}
impl GreaterThanComparableUnsafe<S> for i32 {
    comparison_unsafe!(
        GreaterThanComparableUnsafe<S>,
        greater,
        is_greater,
        GreaterResult = bool,
        S,
        |__lhs, __rhs| {
            (unsafe {
                let _a: f64 = ((*__lhs) as f64);
                operator_gt_3(_a, __rhs)
            })
        }
    );
}
impl LessEqualComparableUnsafe<i32> for S {
    comparison_unsafe!(
        LessEqualComparableUnsafe<i32>,
        less_equal,
        is_less_equal,
        LessEqualResult = bool,
        i32,
        |__lhs, __rhs| { (unsafe { S::operator_le(&raw const (*__lhs), ((*__rhs) as i64),) }) }
    );
}
impl LessEqualComparableUnsafe<S> for i32 {
    comparison_unsafe!(
        LessEqualComparableUnsafe<S>,
        less_equal,
        is_less_equal,
        LessEqualResult = bool,
        S,
        |__lhs, __rhs| {
            (unsafe {
                let _a: i64 = ((*__lhs) as i64);
                operator_le_4(_a, __rhs)
            })
        }
    );
}
impl Cpp17EqualityComparableUnsafe<f64> for S {
    comparison_unsafe!(
        Cpp17EqualityComparableUnsafe<f64>,
        equal,
        is_equal,
        EqualResult = bool,
        f64,
        |__lhs, __rhs| { (unsafe { S::operator_eq(&raw const (*__lhs), ((*__rhs) as i32),) }) }
    );
}
impl Cpp17EqualityComparableUnsafe<S> for f64 {
    comparison_unsafe!(
        Cpp17EqualityComparableUnsafe<S>,
        equal,
        is_equal,
        EqualResult = bool,
        S,
        |__lhs, __rhs| {
            (unsafe {
                let _a: i32 = ((*__lhs) as i32);
                operator_eq_0(_a, __rhs)
            })
        }
    );
}
impl NotEqualComparableUnsafe<f64> for S {
    comparison_unsafe!(
        NotEqualComparableUnsafe<f64>,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        f64,
        |__lhs, __rhs| { (unsafe { S::operator_ne(&raw const (*__lhs), ((*__rhs) as i32),) }) }
    );
}
impl NotEqualComparableUnsafe<S> for f64 {
    comparison_unsafe!(
        NotEqualComparableUnsafe<S>,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        S,
        |__lhs, __rhs| {
            (unsafe {
                let _a: i32 = ((*__lhs) as i32);
                operator_ne_1(_a, __rhs)
            })
        }
    );
}
impl LessThanComparableUnsafe<f64> for S {
    comparison_unsafe!(
        LessThanComparableUnsafe<f64>,
        less,
        is_less,
        Result = bool,
        f64,
        |__lhs, __rhs| { (unsafe { S::operator_lt(&raw const (*__lhs), ((*__rhs) as i32),) }) }
    );
}
impl LessThanComparableUnsafe<S> for f64 {
    comparison_unsafe!(
        LessThanComparableUnsafe<S>,
        less,
        is_less,
        Result = bool,
        S,
        |__lhs, __rhs| {
            (unsafe {
                let _a: i32 = ((*__lhs) as i32);
                operator_lt_2(_a, __rhs)
            })
        }
    );
}
impl GreaterThanComparableUnsafe<f64> for S {
    comparison_unsafe!(
        GreaterThanComparableUnsafe<f64>,
        greater,
        is_greater,
        GreaterResult = bool,
        f64,
        |__lhs, __rhs| { (unsafe { S::operator_gt(&raw const (*__lhs), (*__rhs),) }) }
    );
}
impl GreaterThanComparableUnsafe<S> for f64 {
    comparison_unsafe!(
        GreaterThanComparableUnsafe<S>,
        greater,
        is_greater,
        GreaterResult = bool,
        S,
        |__lhs, __rhs| {
            (unsafe {
                let _a: f64 = (*__lhs);
                operator_gt_3(_a, __rhs)
            })
        }
    );
}
impl LessEqualComparableUnsafe<f64> for S {
    comparison_unsafe!(
        LessEqualComparableUnsafe<f64>,
        less_equal,
        is_less_equal,
        LessEqualResult = bool,
        f64,
        |__lhs, __rhs| { (unsafe { S::operator_le(&raw const (*__lhs), ((*__rhs) as i64),) }) }
    );
}
impl LessEqualComparableUnsafe<S> for f64 {
    comparison_unsafe!(
        LessEqualComparableUnsafe<S>,
        less_equal,
        is_less_equal,
        LessEqualResult = bool,
        S,
        |__lhs, __rhs| {
            (unsafe {
                let _a: i64 = ((*__lhs) as i64);
                operator_le_4(_a, __rhs)
            })
        }
    );
}
impl Cpp17EqualityComparableUnsafe<i64> for S {
    comparison_unsafe!(
        Cpp17EqualityComparableUnsafe<i64>,
        equal,
        is_equal,
        EqualResult = bool,
        i64,
        |__lhs, __rhs| { (unsafe { S::operator_eq(&raw const (*__lhs), ((*__rhs) as i32),) }) }
    );
}
impl Cpp17EqualityComparableUnsafe<S> for i64 {
    comparison_unsafe!(
        Cpp17EqualityComparableUnsafe<S>,
        equal,
        is_equal,
        EqualResult = bool,
        S,
        |__lhs, __rhs| {
            (unsafe {
                let _a: i32 = ((*__lhs) as i32);
                operator_eq_0(_a, __rhs)
            })
        }
    );
}
impl NotEqualComparableUnsafe<i64> for S {
    comparison_unsafe!(
        NotEqualComparableUnsafe<i64>,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        i64,
        |__lhs, __rhs| { (unsafe { S::operator_ne(&raw const (*__lhs), ((*__rhs) as i32),) }) }
    );
}
impl NotEqualComparableUnsafe<S> for i64 {
    comparison_unsafe!(
        NotEqualComparableUnsafe<S>,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        S,
        |__lhs, __rhs| {
            (unsafe {
                let _a: i32 = ((*__lhs) as i32);
                operator_ne_1(_a, __rhs)
            })
        }
    );
}
impl LessThanComparableUnsafe<i64> for S {
    comparison_unsafe!(
        LessThanComparableUnsafe<i64>,
        less,
        is_less,
        Result = bool,
        i64,
        |__lhs, __rhs| { (unsafe { S::operator_lt(&raw const (*__lhs), ((*__rhs) as i32),) }) }
    );
}
impl LessThanComparableUnsafe<S> for i64 {
    comparison_unsafe!(
        LessThanComparableUnsafe<S>,
        less,
        is_less,
        Result = bool,
        S,
        |__lhs, __rhs| {
            (unsafe {
                let _a: i32 = ((*__lhs) as i32);
                operator_lt_2(_a, __rhs)
            })
        }
    );
}
impl GreaterThanComparableUnsafe<i64> for S {
    comparison_unsafe!(
        GreaterThanComparableUnsafe<i64>,
        greater,
        is_greater,
        GreaterResult = bool,
        i64,
        |__lhs, __rhs| { (unsafe { S::operator_gt(&raw const (*__lhs), ((*__rhs) as f64),) }) }
    );
}
impl GreaterThanComparableUnsafe<S> for i64 {
    comparison_unsafe!(
        GreaterThanComparableUnsafe<S>,
        greater,
        is_greater,
        GreaterResult = bool,
        S,
        |__lhs, __rhs| {
            (unsafe {
                let _a: f64 = ((*__lhs) as f64);
                operator_gt_3(_a, __rhs)
            })
        }
    );
}
impl LessEqualComparableUnsafe<i64> for S {
    comparison_unsafe!(
        LessEqualComparableUnsafe<i64>,
        less_equal,
        is_less_equal,
        LessEqualResult = bool,
        i64,
        |__lhs, __rhs| { (unsafe { S::operator_le(&raw const (*__lhs), (*__rhs),) }) }
    );
}
impl LessEqualComparableUnsafe<S> for i64 {
    comparison_unsafe!(
        LessEqualComparableUnsafe<S>,
        less_equal,
        is_less_equal,
        LessEqualResult = bool,
        S,
        |__lhs, __rhs| {
            (unsafe {
                let _a: i64 = (*__lhs);
                operator_le_4(_a, __rhs)
            })
        }
    );
}
impl GreaterEqualComparableUnsafe<*const libc::c_char> for S {
    comparison_unsafe!(
        GreaterEqualComparableUnsafe<*const libc::c_char>,
        greater_equal,
        is_greater_equal,
        GreaterEqualResult = bool,
        *const libc::c_char,
        |__lhs, __rhs| { (unsafe { S::operator_ge(&raw const (*__lhs), (*__rhs),) }) }
    );
}
impl GreaterEqualComparableUnsafe<S> for *const libc::c_char {
    comparison_unsafe!(
        GreaterEqualComparableUnsafe<S>,
        greater_equal,
        is_greater_equal,
        GreaterEqualResult = bool,
        S,
        |__lhs, __rhs| {
            (unsafe {
                let _a: *const libc::c_char = (*__lhs);
                operator_ge_5(_a, __rhs)
            })
        }
    );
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
