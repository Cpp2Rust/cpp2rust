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
    pub unsafe fn operator_lt_7(this: *const Self, mut o: i32) -> bool {
        return (((*this).v) < (o));
    }
}
impl LessThanComparableUnsafe for S {
    unsafe fn less(this: *const Self, o: *const S) -> bool {
        return (((*this).v) < ((*o).v));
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
    let mut c: S = S { v: 1 };
    assert!((unsafe { WeaklyEqualityComparableWithUnsafe::equal(&raw const a, &c,) }));
    assert!((unsafe { WeaklyEqualityComparableWithUnsafe::not_equal(&raw const a, &b,) }));
    assert!((unsafe { LessThanComparableUnsafe::less(&raw const a, &b,) }));
    assert!((unsafe { PartiallyOrderedWithUnsafe::greater(&raw const b, &a,) }));
    assert!((unsafe { PartiallyOrderedWithUnsafe::less_equal(&raw const a, &c,) }));
    assert!((unsafe { PartiallyOrderedWithUnsafe::greater_equal(&raw const a, &c,) }));
    assert!(!(unsafe { LessThanComparableUnsafe::less(&raw const b, &a,) }));
    assert!((unsafe { S::operator_lt_7(&raw const a, 5,) }));
    return 0;
}
impl PartiallyOrderedWithUnsafe for S {
    unsafe fn greater(this: *const Self, o: *const S) -> bool {
        return (((*this).v) > ((*o).v));
    }
    unsafe fn less_equal(this: *const Self, o: *const S) -> bool {
        return (((*this).v) <= ((*o).v));
    }
    unsafe fn greater_equal(this: *const Self, o: *const S) -> bool {
        return (((*this).v) >= ((*o).v));
    }
    unsafe fn less(lhs: *const Self, rhs: *const Self) -> bool {
        <Self as LessThanComparableUnsafe>::less(lhs, rhs)
    }
}
impl WeaklyEqualityComparableWithUnsafe for S {
    unsafe fn equal(this: *const Self, o: *const S) -> bool {
        return (((*this).v) == ((*o).v));
    }
    unsafe fn not_equal(this: *const Self, o: *const S) -> bool {
        return (((*this).v) != ((*o).v));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
