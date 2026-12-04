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
    pub unsafe fn operator_cmp(this: *const Self, o: *const S) -> libcc2rs::StrongOrdering {
        if (((*this).v) < ((*o).v)) {
            return libcc2rs::STRONG_ORDERING_LESS;
        }
        if (((*this).v) > ((*o).v)) {
            return libcc2rs::STRONG_ORDERING_GREATER;
        }
        return libcc2rs::STRONG_ORDERING_EQUAL;
    }
    pub unsafe fn operator_eq(this: *const Self, o: *const S) -> bool {
        return (((*this).v) == ((*o).v));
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
        __return.write(!(unsafe { S::operator_eq(&raw const (*__lhs), __rhs) }));
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        return !(unsafe { S::operator_eq(&raw const (*__lhs), __rhs) });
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
        __return.write(libcc2rs::is_lt(
            (unsafe { S::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_less(__lhs: LvalueRefUnsafe<Const<S>>, __rhs: LvalueRefUnsafe<Const<S>>) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        return libcc2rs::is_lt((unsafe { S::operator_cmp(&raw const (*__lhs), __rhs) }));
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
        __return.write(libcc2rs::is_lt(
            (unsafe { S::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_less(__lhs: LvalueRefUnsafe<Const<S>>, __rhs: LvalueRefUnsafe<Const<S>>) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        return libcc2rs::is_lt((unsafe { S::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
    type GreaterResult = bool;
    unsafe fn greater(
        __return: *mut Self::GreaterResult,
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        __return.write(libcc2rs::is_gt(
            (unsafe { S::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_greater(
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        return libcc2rs::is_gt((unsafe { S::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
    type LessEqualResult = bool;
    unsafe fn less_equal(
        __return: *mut Self::LessEqualResult,
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        __return.write(libcc2rs::is_lteq(
            (unsafe { S::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_less_equal(
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        return libcc2rs::is_lteq((unsafe { S::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
    type GreaterEqualResult = bool;
    unsafe fn greater_equal(
        __return: *mut Self::GreaterEqualResult,
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        __return.write(libcc2rs::is_gteq(
            (unsafe { S::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_greater_equal(
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        return libcc2rs::is_gteq((unsafe { S::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
}
impl ThreeWayComparableUnsafe for S {
    type Category = libcc2rs::StrongOrdering;
    unsafe fn three_way(
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) -> Self::Category {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        return (unsafe { S::operator_cmp(&raw const (*__lhs), __rhs) });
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
    assert!(libcc2rs::is_lt(
        (unsafe { S::operator_cmp(&raw const a, &b,) })
    ));
    assert!(libcc2rs::is_gt(
        (unsafe { S::operator_cmp(&raw const b, &a,) })
    ));
    assert!(libcc2rs::is_lteq(
        (unsafe { S::operator_cmp(&raw const a, &b,) })
    ));
    assert!(libcc2rs::is_gteq(
        (unsafe { S::operator_cmp(&raw const b, &a,) })
    ));
    assert!(!(unsafe { S::operator_eq(&raw const a, &b,) }));
    assert!({
        let __a = libcc2rs::PartialOrdering::from((unsafe { S::operator_cmp(&raw const a, &b) }));
        let __b = libcc2rs::PartialOrdering::from(libcc2rs::STRONG_ORDERING_LESS);
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
