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
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct S {
    pub v: CxxVector<i32>,
    pub a: i32,
}
impl S {
    pub unsafe fn constructor_1(this: *mut Self) {
        DefaultConstructible::default_constructor((&raw mut (*this).v));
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
    CxxVector::push_back_rvalue((&mut s.v).bind_lvalue(), (&mut (1)).bind_rvalue());
    {
        object!(__begin1, (RandomAccessIterator<i32>), |__begin1| (__begin1)
            .write(CxxVector::begin((&mut s.v).bind_lvalue())));
        object!(__end1, (RandomAccessIterator<i32>), |__end1| (__end1)
            .write(CxxVector::end((&mut s.v).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut e: i32 = (*(({
                let mut __r: <RandomAccessIterator<i32> as Indirection>::IndirectionResult =
                    ZeroInitialization::zero_init();
                Indirection::indirection(&raw mut __r, (&mut __begin1).bind_lvalue_const());
                __r
            })
            .as_ptr() as *mut i32));
            s.a.postfix_inc();
        }
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
