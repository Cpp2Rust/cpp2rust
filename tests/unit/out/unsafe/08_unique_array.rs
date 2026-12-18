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
    let mut g: Option<Box<[i32]>> = Some((0..(2_usize)).map(|_| 0_i32).collect::<Box<[_]>>());
    let _dtor_g = std::mem::DropGuard::new(&raw mut g, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    (*(((g)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
        .add((0_usize))
        .bind_lvalue())
    .as_ptr() as *mut i32)) = 11;
    (*(((g)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
        .add((1_usize))
        .bind_lvalue())
    .as_ptr() as *mut i32)) = 12;
    let mut g_ptr: *mut i32 = (g)
        .as_deref_mut()
        .map_or(::std::ptr::null_mut(), |s| s.as_mut_ptr());
    (*g_ptr.offset((0) as isize)) = 13;
    (*g_ptr.offset((1) as isize)) = 14;
    assert!(
        (((*(((g)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add((0_usize))
            .bind_lvalue())
        .as_ptr() as *mut i32))
            + (*(((g)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add((1_usize))
                .bind_lvalue())
            .as_ptr() as *mut i32)))
            == (27))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
