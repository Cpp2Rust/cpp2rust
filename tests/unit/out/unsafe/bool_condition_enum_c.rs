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
pub type Code = u32;
pub const Code_CODE_OK: Code = 0;
pub const Code_CODE_ERR: Code = 1;
pub const Code_CODE_FATAL: Code = 2;
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut code: Code = Code_CODE_OK;
    let mut err: Code = Code_CODE_ERR;
    if (code != 0) {
        assert!((false));
    }
    if !(code != 0) {
        assert!((true));
    }
    if (err != 0) {
        assert!((true));
    }
    if !(err != 0) {
        assert!((false));
    }
    let mut t9: i32 = (!(code != 0) as i32);
    assert!(((t9) == (1)));
    let mut b4: bool = (code != 0);
    assert!((!(b4)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
