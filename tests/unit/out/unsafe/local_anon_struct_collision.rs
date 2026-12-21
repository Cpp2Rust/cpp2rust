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
pub unsafe fn first_0() -> i32 {
    let mut p: anon_1 = <anon_1>::default();
    p.x = 1;
    p.y = 2;
    return ((p.x) + (p.y));
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_1 {
    pub x: i32,
    pub y: i32,
}
pub unsafe fn second_2() -> i32 {
    let mut q: anon_3 = <anon_3>::default();
    q.a = 10_i64;
    q.b = 20_i64;
    return (((q.a) + (q.b)) as i32);
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_3 {
    pub a: i64,
    pub b: i64,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(((first_0()) == (3)));
    assert!(((second_2()) == (30)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
