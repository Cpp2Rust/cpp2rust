extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
impl LessThanComparableUnsafe for S {
    unsafe fn less(x: *const S, y: *const S) -> bool {
        return (((*x).data_) < ((*y).data_));
    }
}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, MemberwiseUnsafe, Default,
)]
#[memberwise(move_constructor)]
#[derive(ConversionsUnsafe)]
#[conversions(move)]
#[constructor(constructor_1, i32)]
pub struct S {
    data_: i32,
}
impl S {
    pub unsafe fn constructor_1(this: *mut Self, mut data: i32) {
        (&raw mut (*this).data_).write(data);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object_unsafe!(a, S::constructor_1(1));
    object_unsafe!(b, S::constructor_1(2));
    object_unsafe!(c, S::constructor_1(1));
    assert!(
        (unsafe {
            let _x: *const S = &a;
            WeaklyEqualityComparableWithUnsafe::equal(_x, &c)
        })
    );
    assert!(
        (unsafe {
            let _x: *const S = &a;
            LessThanComparableUnsafe::less(_x, &b)
        })
    );
    assert!(
        !(unsafe {
            let _x: *const S = &b;
            LessThanComparableUnsafe::less(_x, &a)
        })
    );
    return 0;
}
impl WeaklyEqualityComparableWithUnsafe for S {
    unsafe fn equal(x: *const S, y: *const S) -> bool {
        return (((*x).data_) == ((*y).data_));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
