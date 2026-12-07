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
    let mut v: UnsafeCxxVector<i32> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (10)) {
            'for_body: {
                UnsafeCxxVector::push_back((&mut v).bind_lvalue(), (&mut i).bind_lvalue_const());
            }
            PrefixIncrement::prefix_increment((&mut i).bind_lvalue());
        }
    }
    let mut sum: i32 = 0;
    'loop_: for x in IterRange::new(
        UnsafeCxxVector::begin((&mut v).bind_lvalue()),
        UnsafeCxxVector::end((&mut v).bind_lvalue()),
    ) {
        let mut x: i32 = (*Indirection::indirection((&mut x).bind_lvalue_const()).as_ptr());
        sum += x;
    }
    assert!(((sum) == (45)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
