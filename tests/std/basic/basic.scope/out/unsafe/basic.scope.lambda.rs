#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn test_0() {
    let mut total: i32 = 4;
    let mut bump: FnPtr<fn() -> i32> = lambda!(
        {
            let total: i32 = ((total) + (1));
        },
        || -> i32 {
            return (*(PrefixIncrement::prefix_increment((&mut total).bind_lvalue()).as_ptr()
                as *mut i32));
        }
    );
    assert!(((total) == (4)));
    assert!(((bump.call()) == (6)));
    assert!(((bump.call()) == (7)));
    assert!(((total) == (4)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_0();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
