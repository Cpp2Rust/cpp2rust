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
    pub v: i32,
}
impl S {
    pub unsafe fn operator_cmp(this: *const Self, o: *const S) -> std::cmp::Ordering {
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
        S::operator_cmp(this, o) == std::cmp::Ordering::Less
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
    assert!((unsafe { S::operator_cmp(&raw const a, &b,) }) == std::cmp::Ordering::Less);
    assert!((unsafe { S::operator_cmp(&raw const b, &a,) }) == std::cmp::Ordering::Greater);
    assert!((unsafe { S::operator_cmp(&raw const a, &b,) }) != std::cmp::Ordering::Greater);
    assert!((unsafe { S::operator_cmp(&raw const b, &a,) }) != std::cmp::Ordering::Less);
    assert!(!(unsafe { WeaklyEqualityComparableWithUnsafe::equal(&raw const a, &b,) }));
    assert!((unsafe { S::operator_cmp(&raw const a, &b,) }) == libcc2rs::STRONG_ORDERING_LESS);
    return 0;
}
impl PartiallyOrderedWithUnsafe for S {
    unsafe fn less(lhs: *const Self, rhs: *const Self) -> bool {
        <Self as LessThanComparableUnsafe>::less(lhs, rhs)
    }
    unsafe fn greater(lhs: *const Self, rhs: *const Self) -> bool {
        S::operator_cmp(lhs, rhs) == std::cmp::Ordering::Greater
    }
    unsafe fn less_equal(lhs: *const Self, rhs: *const Self) -> bool {
        S::operator_cmp(lhs, rhs) != std::cmp::Ordering::Greater
    }
    unsafe fn greater_equal(lhs: *const Self, rhs: *const Self) -> bool {
        S::operator_cmp(lhs, rhs) != std::cmp::Ordering::Less
    }
}
impl WeaklyEqualityComparableWithUnsafe for S {
    unsafe fn equal(this: *const Self, o: *const S) -> bool {
        return (((*this).v) == ((*o).v));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
