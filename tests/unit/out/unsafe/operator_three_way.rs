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
    PartiallyOrderedWithUnsafe,
)]
#[three_way(ThreeWayComparableUnsafe::three_way)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
pub struct S {
    pub v: i32,
}
impl ThreeWayComparableUnsafe for S {
    type Category = libcc2rs::StrongOrdering;
    unsafe fn three_way(this: *const Self, o: *const S) -> libcc2rs::StrongOrdering {
        if (((*this).v) < ((*o).v)) {
            return libcc2rs::STRONG_ORDERING_LESS;
        }
        if (((*this).v) > ((*o).v)) {
            return libcc2rs::STRONG_ORDERING_GREATER;
        }
        return libcc2rs::STRONG_ORDERING_EQUAL;
    }
}
impl LessThanComparableUnsafe for S {
    unsafe fn less(this: *const Self, o: *const Self) -> bool {
        libcc2rs::is_lt(ThreeWayComparableUnsafe::three_way(this, o))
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
        (unsafe { ThreeWayComparableUnsafe::three_way(&raw const a, &b,) })
    ));
    assert!(libcc2rs::is_gt(
        (unsafe { ThreeWayComparableUnsafe::three_way(&raw const b, &a,) })
    ));
    assert!(libcc2rs::is_lteq(
        (unsafe { ThreeWayComparableUnsafe::three_way(&raw const a, &b,) })
    ));
    assert!(libcc2rs::is_gteq(
        (unsafe { ThreeWayComparableUnsafe::three_way(&raw const b, &a,) })
    ));
    assert!(!(unsafe { WeaklyEqualityComparableWithUnsafe::equal(&raw const a, &b,) }));
    assert!({
        let __a = libcc2rs::PartialOrdering::from(
            (unsafe { ThreeWayComparableUnsafe::three_way(&raw const a, &b) }),
        );
        let __b = libcc2rs::PartialOrdering::from(libcc2rs::STRONG_ORDERING_LESS);
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    return 0;
}
impl WeaklyEqualityComparableWithUnsafe for S {
    unsafe fn equal(this: *const Self, o: *const S) -> bool {
        return (((*this).v) == ((*o).v));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
