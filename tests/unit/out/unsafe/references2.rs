#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn change_0(p: LvalueRef<Option<Box<i32>>>) {
    let p = (p.as_ptr() as *mut Option<Box<i32>>);
    object!(q, (Option<Box<i32>>), |q| (q).write(Some(new_object::<
        i32,
        _,
        _,
    >(7))));
    {
        (*p) = (q).take();
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, (Option<Box<i32>>), |a| (a).write(Some(new_object::<
        i32,
        _,
        _,
    >(5))));
    change_0(LvalueRef::bind(&mut a));
    assert!(
        ((*(a)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
            == (7))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
