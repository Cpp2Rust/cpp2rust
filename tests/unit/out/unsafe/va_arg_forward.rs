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
pub unsafe fn inner_0(mut count: i32, mut ap: *const VaArg) -> i32 {
    let mut total: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (count)) {
            'for_body: {
                total += ap.arg::<i32>();
            }
            i.postfix_inc();
        }
    }
    return total;
}
pub unsafe fn outer_1(mut count: i32, __args: Box<[VaArg]>) -> i32 {
    let mut ap: *const VaArg = ::std::ptr::null();
    ap = __args.as_ptr();
    let mut result: i32 = inner_0(count, ap);
    return result;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(((outer_1(3, Box::new([(10).into(), (20).into(), (30).into(),]))) == (60)));
    assert!(((outer_1(1, Box::new([(42).into(),]))) == (42)));
    assert!(((outer_1(0, Box::new([]))) == (0)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
