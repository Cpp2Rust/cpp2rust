#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn change_0(n: *mut Option<Box<i32>>) {
    let mut m: Option<Box<i32>> = {
        temporary!(__tmp_0: i32  = ZeroInitialization::zero_init());
        Some(Box::new((*temporary!(__tmp_0 = 20))))
    };
    let _dtor_m = std::mem::DropGuard::new(&raw mut m, |__p| unsafe { Destructible::destroy(__p) });
    {
        (*n) = m.take();
    };
    assert!(
        (m.as_deref_mut()
            .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
        .is_null()
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut n: Option<Box<i32>> = {
        temporary!(__tmp_1: i32  = ZeroInitialization::zero_init());
        Some(Box::new((*temporary!(__tmp_1 = 10))))
    };
    let _dtor_n = std::mem::DropGuard::new(&raw mut n, |__p| unsafe { Destructible::destroy(__p) });
    change_0(&mut n);
    assert!(
        ((*n.as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
            == (20))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
