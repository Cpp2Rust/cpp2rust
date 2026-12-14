#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: [i32; 4] = [0_i32; 4];
    let mut p: *mut ::libc::c_void = ((&mut a[(1) as usize] as *mut i32) as *mut ::libc::c_void);
    let mut q: *mut ::libc::c_void = ((&mut a[(3) as usize] as *mut i32) as *mut ::libc::c_void);
    let mut r: *const ::libc::c_void = (q).cast_const();
    assert!(
        ((((p as ::std::primitive::isize).wrapping_sub(q as ::std::primitive::isize)) as i64)
            == (-8_i32 as i64))
    );
    assert!(
        ((((r as ::std::primitive::isize).wrapping_sub(p as ::std::primitive::isize)) as i64)
            == (8_i64))
    );
    assert!(
        ((((p as ::std::primitive::isize).wrapping_sub(p as ::std::primitive::isize)) as i64)
            == (0_i64))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
