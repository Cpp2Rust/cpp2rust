#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn sum_with_copy_0(mut count: i32, __args: Box<[VaArg]>) -> i32 {
    let mut ap: *const VaArg = ::std::ptr::null();
    let mut aq: *const VaArg = ::std::ptr::null();
    ap = __args.as_ptr();
    aq = ap.clone();
    let mut sum1: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (count)) {
            'for_body: {
                sum1 += ap.arg::<i32>();
            }
            PrefixIncrement::prefix_increment((&mut i).bind_lvalue());
        }
    };
    let mut sum2: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (count)) {
            'for_body: {
                sum2 += aq.arg::<i32>();
            }
            PrefixIncrement::prefix_increment((&mut i).bind_lvalue());
        }
    };
    assert!(((sum1) == (sum2)));
    return ((sum1) + (sum2));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(((sum_with_copy_0(3, Box::new([(10).into(), (20).into(), (30).into(),]))) == (120)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
