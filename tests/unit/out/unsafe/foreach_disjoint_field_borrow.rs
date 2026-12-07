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
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct S {
    pub v: UnsafeCxxVector<i32>,
    pub a: i32,
}
impl S {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).v).write({
            let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                ZeroInitialization::zero_init();
            DefaultConstructible::default_constructor(&raw mut __v);
            __v
        });
        (&raw mut (*this).a).write(0_i32);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(s, S::constructor_1());
    UnsafeCxxVector::push_back_rvalue((&mut s.v).bind_lvalue(), (&mut 1).bind_rvalue());
    'loop_: for e in IterRange::new(
        UnsafeCxxVector::begin((&mut s.v).bind_lvalue()),
        UnsafeCxxVector::end((&mut s.v).bind_lvalue()),
    ) {
        let mut e: i32 = (*Indirection::indirection((&mut e).bind_lvalue_const()).as_ptr());
        PrefixIncrement::prefix_increment((&mut s.a).bind_lvalue());
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
