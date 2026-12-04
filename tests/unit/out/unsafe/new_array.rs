extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn sum_0(mut p: *mut i32, mut n: i32) -> i32 {
    let mut total: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (n)) {
            'for_body: {
                total += (*p.offset((i) as isize));
            }
            i.prefix_inc();
        }
    }
    return total;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut array: *mut i32 = libcc2rs::alloc_array_unsafe::<i32>(100_usize, || 0_i32);
    {
        let __p = array;
        if !__p.is_null() {
            libcc2rs::dealloc_array_unsafe(__p);
        }
    };
    let mut filled: *mut i32 = libcc2rs::alloc_array_unsafe::<i32>(4_usize, || 0_i32);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                (*filled.offset((i) as isize)) = ((i) + (1));
            }
            i.prefix_inc();
        }
    }
    if ((unsafe { sum_0(filled, 4) }) != (10)) {
        return 1;
    }
    {
        let __p = filled;
        if !__p.is_null() {
            libcc2rs::dealloc_array_unsafe(__p);
        }
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
