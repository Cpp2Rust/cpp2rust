extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
impl WeaklyEqualityComparableWithUnsafe for S {
    unsafe fn equal(&self, __rhs: *const Self) -> bool {
        let x: *const S = self as *const S;
        let y: *const S = (&*__rhs) as *const S;
        return (((*x).data_) == ((*y).data_));
    }
}
pub unsafe fn operator_lt_0(x: *const S, y: *const S) -> bool {
    return (((*x).data_) < ((*y).data_));
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultInitializableUnsafe,
    MemberwiseUnsafe,
    Default,
)]
#[memberwise(move_constructor)]
#[cpp_from(i32, construct, value)]
pub struct S {
    data_: i32,
}
impl S {
    pub unsafe fn construct(&mut self, mut data: i32) {
        (&raw mut self.data_).write(data);
    }
}
impl std::cmp::Ord for S {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        unsafe {
            if operator_lt_0(self as *const S, other as *const S) {
                std::cmp::Ordering::Less
            } else if operator_lt_0(other as *const S, self as *const S) {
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
    object_unsafe!(a, S(1));
    object_unsafe!(b, S(2));
    object_unsafe!(c, S(1));
    assert!(
        (unsafe {
            let _x: *const S = &a;
            WeaklyEqualityComparableWithUnsafe::equal(&*(_x), &c)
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
pub unsafe fn __cpp2rust_init_globals() {}
