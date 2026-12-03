extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn operator_lt_0(x: *const S, y: *const S) -> bool {
    return (((*x).data_) < ((*y).data_));
}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, MemberwiseUnsafe, Default,
)]
#[memberwise(move_constructor)]
#[derive(ConversionsUnsafe)]
#[conversions(move)]
#[constructor(value(i32))]
pub struct S {
    data_: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for S {
    unsafe fn constructor(this: *mut Self, (mut data,): (i32,)) {
        (&raw mut (*this).data_).write(data);
    }
}
impl ConvertibleToUnsafe<S> for i32 {}
impl std::cmp::Ord for S {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        unsafe {
            if operator_lt_0((self as *const Self), (other as *const Self)) {
                std::cmp::Ordering::Less
            } else if operator_lt_0((other as *const Self), (self as *const Self)) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        }
    }
}
impl std::cmp::PartialOrd for S {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl std::cmp::PartialEq for S {
    fn eq(&self, other: &Self) -> bool {
        unsafe {
            WeaklyEqualityComparableWithUnsafe::equal((self as *const Self), (other as *const Self))
        }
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
    object_unsafe!(a, S, (i32,), (1,));
    object_unsafe!(b, S, (i32,), (2,));
    object_unsafe!(c, S, (i32,), (1,));
    assert!(
        (unsafe {
            let _x: *const S = &a;
            WeaklyEqualityComparableWithUnsafe::equal(_x, &c)
        })
    );
    assert!(
        (unsafe {
            let _x: *const S = &a;
            operator_lt_0(_x, &b)
        })
    );
    assert!(
        !(unsafe {
            let _x: *const S = &b;
            operator_lt_0(_x, &a)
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
