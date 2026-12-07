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
    let mut array: *mut i32 =
        Box::leak((0..100_usize).map(|_| 0_i32).collect::<Box<[i32]>>()).as_mut_ptr();
    {
        let mut __tmp_0 = { (array as *mut ::libc::c_void) };
        let byte_0 = __tmp_0 as *mut u8;
        for offset in 0..(::std::mem::size_of::<i32>() as usize).wrapping_mul(100_usize) {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        __tmp_0
    };
    (*array.offset((99) as isize)) = -1_i32;
    {
        let mut p1: *mut i32 = array;
        'loop_: while ((*p1) >= (0)) {
            'for_body: {
                (*p1) = 1;
            }
            PrefixIncrement::prefix_increment((&mut p1).bind_lvalue());
        }
    }
    let mut out: i32 = 0;
    {
        let mut p1: *mut i32 = array;
        'loop_: while ((*p1) >= (0)) {
            'for_body: {
                out += (*p1);
            }
            PrefixIncrement::prefix_increment((&mut p1).bind_lvalue());
        }
    }
    let mut p2: *mut i32 = array;
    {
        let __p = p2;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<i32>(),
            )))
        }
    };
    assert!(((out) == (99)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
