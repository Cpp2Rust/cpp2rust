#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, LvalueRef<Const<i32 >>)]
pub struct S {
    pub r: *const i32,
}
impl S {
    pub unsafe fn constructor_1(this: *mut Self, x: LvalueRef<Const<i32>>) {
        let x = (x.as_ptr() as *const i32);
        (&raw mut (*this).r).write(x);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(s, S, |s| {
        temporary!(__tmp_0: i32 );
        S::constructor_1(
            s,
            LvalueRef::bind({
                temporary!(__tmp_0 = 5);
                &mut __tmp_0
            }),
        )
    });
    assert!(((*s.r) == (5)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
