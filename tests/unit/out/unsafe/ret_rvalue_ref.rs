#![feature(arbitrary_self_types, arbitrary_self_types_pointers)]
#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn foo_0(v: RvalueRef<i32>) -> i32 {
    let v = (v.as_ptr() as *mut i32);
    return (*v);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
    let i2: *mut i32 = temporary!(__tmp_0 = 5);
    assert!(((*i2) == (5)));
    let mut i3: i32 = foo_0(RvalueRef::bind(i2));
    assert!(((i3) == (5)));
    {
        temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_1 = 5);
                foo_0(RvalueRef::bind(&mut __tmp_1))
            }) == (5))
        )
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
