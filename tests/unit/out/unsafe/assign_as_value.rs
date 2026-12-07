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
    let mut buf: [libc::c_char; 2] = [(0 as libc::c_char); 2];
    let mut p: *mut libc::c_char = buf.as_mut_ptr();
    let mut q: *mut libc::c_char = std::ptr::null_mut();
    q = {
        p = (p).wrapping_add((1 as i32) as usize);
        p
    };
    assert!(((q) == (buf.as_mut_ptr().offset((1) as isize))));
    q = {
        p = (p).wrapping_sub((1 as i32) as usize);
        p
    };
    assert!(((p) == (buf.as_mut_ptr())));
    assert!(((q) == (buf.as_mut_ptr())));
    p = (p).wrapping_add((1 as i32) as usize);
    let mut i: i32 = 0;
    q = match (
        { 1 },
        &mut (*((&mut p as *mut *mut libc::c_char).offset(
            ({
                let mut __v: i32 = ZeroInitialization::zero_init();
                PostfixIncrement::postfix_increment(&raw mut __v, (&mut i).bind_lvalue());
                __v
            }) as isize,
        ))),
    ) {
        (__tmp_0, __tmp_1) => {
            (*__tmp_1) = (*__tmp_1).offset(-(__tmp_0 as isize));
            (*__tmp_1).clone()
        }
    };
    assert!(((i) == (1)));
    assert!(((p) == (buf.as_mut_ptr())));
    assert!(((q) == (buf.as_mut_ptr())));
    let mut out: libc::c_char = (0 as libc::c_char);
    'switch: {
        match {
            (({
                out = (('x' as i32) as libc::c_char);
                out
            }) as i32)
        } {
            __v if __v == ('x' as i32) => {
                assert!(true);
                break 'switch;
            }
            _ => {
                assert!(false);
                break 'switch;
            }
        }
    };
    assert!(((out as i32) == ('x' as i32)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
