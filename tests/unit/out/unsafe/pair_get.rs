#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn second_of_0(p: LvalueRef<Const<(f64, i32)>>) -> i32 {
    let p = (p.as_ptr() as *const (f64, i32));
    return (*(((*p).get::<1>().bind_lvalue_const()).as_ptr() as *const i32));
}
pub unsafe fn first_of_1(p: LvalueRef<Const<(f64, i32)>>) -> f64 {
    let p = (p.as_ptr() as *const (f64, i32));
    return (*(((*p).get::<0>().bind_lvalue_const()).as_ptr() as *const f64));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut p: (f64, i32) = ((1.5_f64), (2));
    assert!(((*(((p).get_mut::<0>().bind_lvalue()).as_ptr() as *mut f64)) == (1.5_f64)));
    assert!(((*(((p).get_mut::<1>().bind_lvalue()).as_ptr() as *mut i32)) == (2)));
    assert!(((first_of_1(LvalueRef::bind(&p),)) == (1.5_f64)));
    assert!(((second_of_0(LvalueRef::bind(&p),)) == (2)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
