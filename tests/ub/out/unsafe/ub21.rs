#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn strlen_0(mut s: *const libc::c_char) -> usize {
    let mut count: usize = 0_usize;
    'loop_: while ((*{
        let mut __v: *const libc::c_char = ZeroInitialization::zero_init();
        PostfixIncrement::postfix_increment(&raw mut __v, (&mut s).bind_lvalue());
        __v
    }) != 0)
    {
        PrefixIncrement::prefix_increment((&mut count).bind_lvalue());
    }
    return count;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let s: [libc::c_char; 3] = [
        ('s' as libc::c_char),
        ('t' as libc::c_char),
        ('r' as libc::c_char),
    ];
    return (strlen_0(s.as_ptr()) as i32);
}
pub unsafe fn __cpp2rust_init_globals() {}
