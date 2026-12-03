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
    pub unsafe fn operator_cmp(&self, o: *const S) -> std::cmp::Ordering {
        if ((self.v) < ((*o).v)) {
            return libcc2rs::STRONG_ORDERING_LESS;
        }
        if ((self.v) > ((*o).v)) {
            return libcc2rs::STRONG_ORDERING_GREATER;
        }
        return libcc2rs::STRONG_ORDERING_EQUAL;
    }
}
impl WeaklyEqualityComparableWithUnsafe for S {
    unsafe fn equal(&self, o: *const S) -> bool {
        return ((self.v) == ((*o).v));
    }
}
impl std::cmp::Ord for S {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        unsafe { S::operator_cmp(self, other as *const S) }
    }
}
impl std::cmp::PartialOrd for S {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl std::cmp::PartialEq for S {
    fn eq(&self, other: &Self) -> bool {
        unsafe { WeaklyEqualityComparableWithUnsafe::equal(self, other as *const S) }
    }
}
impl std::cmp::Eq for S {}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: S = S { v: 1 };
    let mut b: S = S { v: 2 };
    assert!((unsafe { S::operator_cmp(&a, &b,) }) == std::cmp::Ordering::Less);
    assert!((unsafe { S::operator_cmp(&b, &a,) }) == std::cmp::Ordering::Greater);
    assert!((unsafe { S::operator_cmp(&a, &b,) }) != std::cmp::Ordering::Greater);
    assert!((unsafe { S::operator_cmp(&b, &a,) }) != std::cmp::Ordering::Less);
    assert!(!(unsafe { WeaklyEqualityComparableWithUnsafe::equal(&a, &b,) }));
    assert!((unsafe { S::operator_cmp(&a, &b,) }) == libcc2rs::STRONG_ORDERING_LESS);
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
