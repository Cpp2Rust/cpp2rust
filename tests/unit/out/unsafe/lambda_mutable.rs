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
    let mut start: i32 = 5;
    let mut next: FnPtr<fn() -> i32> = lambda!(
        {
            let start: i32 = start;
        },
        || -> i32 {
            return {
                let mut __v: i32 = ZeroInitialization::zero_init();
                PostfixIncrement::postfix_increment(&raw mut __v, (&mut start).bind_lvalue());
                __v
            };
        }
    );
    assert!(((next.call()) == (5)));
    assert!(((next.call()) == (6)));
    assert!(((next.call()) == (7)));
    assert!(((start) == (5)));
    let mut total: i32 = 0;
    let mut accumulate: FnPtr<fn(i32) -> i32> = lambda!(
        {
            let total: i32 = total;
        },
        |mut x: i32| -> i32 {
            total += x;
            return total;
        }
    );
    assert!(((accumulate.call(1,)) == (1)));
    assert!(((accumulate.call(2,)) == (3)));
    assert!(((total) == (0)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
