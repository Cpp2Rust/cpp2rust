#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn strlen_0(mut ptr: *mut libc::c_char) -> u32 {
    let mut count: u32 = 0_u32;
    'loop_: while (((*{
        let mut __v: *mut libc::c_char = ZeroInitialization::zero_init();
        PostfixIncrement::postfix_increment(&raw mut __v, (&mut ptr).bind_lvalue());
        __v
    }) as i32)
        != (('\0' as libc::c_char) as i32))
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
    let mut string: [libc::c_char; 6] = [
        ('h' as libc::c_char),
        ('e' as libc::c_char),
        ('l' as libc::c_char),
        ('l' as libc::c_char),
        ('o' as libc::c_char),
        ('\0' as libc::c_char),
    ];
    assert!(((strlen_0((&mut string[(0) as usize] as *mut libc::c_char),)) == (5_u32)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
