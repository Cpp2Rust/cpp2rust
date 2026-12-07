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
    let mut out: i32 = 0;
    let mut arr: [i32; 5] = [1, 2, 3, 4, 0];
    {
        let mut ptr: *const i32 = (&mut arr[(0) as usize] as *mut i32).cast_const();
        'loop_: while ((*ptr) != (0)) {
            'for_body: {
                out += (*ptr);
            }
            PrefixIncrement::prefix_increment((&mut ptr).bind_lvalue());
        }
    }
    {
        let mut ptr: *mut i32 = (&mut arr[(1) as usize] as *mut i32);
        'loop_: while ((*ptr) != (4)) {
            'for_body: {
                out += (*ptr);
            }
            PrefixIncrement::prefix_increment((&mut ptr).bind_lvalue());
        }
    }
    {
        let mut ptr: *mut i32 = (&mut arr[(4) as usize] as *mut i32);
        'loop_: while ((*ptr) != (1)) {
            'for_body: {
                out += (*ptr);
            }
            PrefixDecrement::prefix_decrement((&mut ptr).bind_lvalue());
        }
    }
    {
        let mut ptr: *const i32 = (&mut arr[(3) as usize] as *mut i32).cast_const();
        'loop_: while ((*ptr) != (2)) {
            'for_body: {
                out += (*ptr);
            }
            PrefixDecrement::prefix_decrement((&mut ptr).bind_lvalue());
        }
    }
    {
        let mut ptr: *mut i32 = (&mut arr[(0) as usize] as *mut i32);
        'loop_: while ((*ptr) != (0)) {
            'for_body: {
                out += (*ptr);
            }
            ptr = ptr.offset((1) as isize);
        }
    }
    let mut ptr: *mut i32 = (&mut arr[(0) as usize] as *mut i32);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (5)) {
            'for_body: {
                out += (*ptr.offset((i) as isize));
            }
            PrefixIncrement::prefix_increment((&mut i).bind_lvalue());
        }
    }
    assert!(((out) == (51)));
    let mut step: i64 = 2_i64;
    let mut offset: *mut i32 = arr.as_mut_ptr().offset((step) as isize);
    assert!(((*offset) == (arr[(2) as usize])));
    offset = offset.offset(-((step) as isize));
    assert!(((offset) == (&mut arr[(0) as usize] as *mut i32)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
