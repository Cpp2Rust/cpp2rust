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
pub struct Static {}
impl Static {
    pub unsafe fn operator_call(mut a: i32, mut b: i32) -> i32 {
        return ((a) * (b));
    }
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
#[conversion_function(to_i32, LvalueRefUnsafe<Const<S >>, i32 )]
#[conversion_function(to_bool, LvalueRefUnsafe<Const<S >>, bool , explicit)]
pub struct S {
    pub v: i32,
}
impl S {
    pub unsafe fn operator_call_1(this: *const Self) -> i32 {
        return (*this).v;
    }
    pub unsafe fn operator_call_2(this: *const Self, mut a: i32) -> i32 {
        return (((*this).v) + (a));
    }
    pub unsafe fn operator_call_3(this: *const Self, mut a: i32, mut b: i32) -> i32 {
        return ((((*this).v) + (a)) + (b));
    }
    pub unsafe fn operator_comma(this: *const Self, o: *const S) -> S {
        return S {
            v: ((((*this).v) * (10)) + ((*o).v)),
        };
    }
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (*this).v;
    }
    pub unsafe fn to_bool(this: *const Self) -> bool {
        return (((*this).v) != (0));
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
        __return.write(
            ((unsafe { S::to_i32(&raw const (*__lhs)) })
                == (unsafe { S::to_i32(&raw const (*__rhs)) })),
        );
    }
    unsafe fn is_equal(__lhs: LvalueRefUnsafe<Const<S>>, __rhs: LvalueRefUnsafe<Const<S>>) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        return ((unsafe { S::to_i32(&raw const (*__lhs)) })
            == (unsafe { S::to_i32(&raw const (*__rhs)) }));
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
            ((unsafe { S::to_i32(&raw const (*__lhs)) })
                != (unsafe { S::to_i32(&raw const (*__rhs)) })),
        );
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        return ((unsafe { S::to_i32(&raw const (*__lhs)) })
            != (unsafe { S::to_i32(&raw const (*__rhs)) }));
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
            ((unsafe { S::to_i32(&raw const (*__lhs)) })
                < (unsafe { S::to_i32(&raw const (*__rhs)) })),
        );
    }
    unsafe fn is_less(__lhs: LvalueRefUnsafe<Const<S>>, __rhs: LvalueRefUnsafe<Const<S>>) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        return ((unsafe { S::to_i32(&raw const (*__lhs)) })
            < (unsafe { S::to_i32(&raw const (*__rhs)) }));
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
        __return.write(
            ((unsafe { S::to_i32(&raw const (*__lhs)) })
                < (unsafe { S::to_i32(&raw const (*__rhs)) })),
        );
    }
    unsafe fn is_less(__lhs: LvalueRefUnsafe<Const<S>>, __rhs: LvalueRefUnsafe<Const<S>>) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        return ((unsafe { S::to_i32(&raw const (*__lhs)) })
            < (unsafe { S::to_i32(&raw const (*__rhs)) }));
    }
    type GreaterResult = bool;
    unsafe fn greater(
        __return: *mut Self::GreaterResult,
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        __return.write(
            ((unsafe { S::to_i32(&raw const (*__lhs)) })
                > (unsafe { S::to_i32(&raw const (*__rhs)) })),
        );
    }
    unsafe fn is_greater(
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        return ((unsafe { S::to_i32(&raw const (*__lhs)) })
            > (unsafe { S::to_i32(&raw const (*__rhs)) }));
    }
    type LessEqualResult = bool;
    unsafe fn less_equal(
        __return: *mut Self::LessEqualResult,
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        __return.write(
            ((unsafe { S::to_i32(&raw const (*__lhs)) })
                <= (unsafe { S::to_i32(&raw const (*__rhs)) })),
        );
    }
    unsafe fn is_less_equal(
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        return ((unsafe { S::to_i32(&raw const (*__lhs)) })
            <= (unsafe { S::to_i32(&raw const (*__rhs)) }));
    }
    type GreaterEqualResult = bool;
    unsafe fn greater_equal(
        __return: *mut Self::GreaterEqualResult,
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        __return.write(
            ((unsafe { S::to_i32(&raw const (*__lhs)) })
                >= (unsafe { S::to_i32(&raw const (*__rhs)) })),
        );
    }
    unsafe fn is_greater_equal(
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        return ((unsafe { S::to_i32(&raw const (*__lhs)) })
            >= (unsafe { S::to_i32(&raw const (*__rhs)) }));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s: S = S { v: 3 };
    let mut t: S = S { v: 4 };
    assert!(((unsafe { S::operator_call_1(&raw const s,) }) == (3)));
    assert!(((unsafe { S::operator_call_2(&raw const s, 1,) }) == (4)));
    assert!(((unsafe { S::operator_call_3(&raw const s, 1, 2,) }) == (6)));
    assert!((((unsafe { S::operator_comma(&raw const s, &t,) }).v) == (34)));
    let mut i: i32 = (unsafe { S::to_i32(&raw const s) });
    assert!(((i) == (3)));
    assert!((((unsafe { S::to_i32(&raw const s,) }) + (1)) == (4)));
    if (unsafe { S::to_bool(&raw const s) }) {
        assert!((unsafe { S::to_bool(&raw const s,) }));
    } else {
        assert!(false);
    }
    let mut z: S = S { v: 0 };
    assert!((unsafe { S::to_bool(&raw const s,) }));
    assert!(!(unsafe { S::to_bool(&raw const z,) }));
    assert!((unsafe { S::to_bool(&raw const s,) }) && (!(unsafe { S::to_bool(&raw const z,) })));
    let mut st: Static = <Static>::default();
    assert!(((unsafe { Static::operator_call(6, 7,) }) == (42)));
    assert!(((unsafe { S::operator_call_1(&S { v: 5 },) }) == (5)));
    assert!(((unsafe { S::operator_call_3(&S { v: 5 }, 1, 1,) }) == (7)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
