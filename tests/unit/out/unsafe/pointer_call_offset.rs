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
pub unsafe fn foo_0(mut p: *mut i32) -> *mut i32 {
    return (&mut (*p.offset((5) as isize)) as *mut i32);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut p1: *mut i32 =
        Box::leak((0..10_usize).map(|_| 0_i32).collect::<Box<[i32]>>()).as_mut_ptr();
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i) < (10_u32)) {
            'for_body: {
                (*p1.offset((i) as isize)) = (i as i32);
            }
            i.prefix_inc();
        }
    }
    let mut out: i32 = (*foo_0((&mut (*p1.offset((1) as isize)) as *mut i32)).offset((3) as isize));
    {
        let __p = p1;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<i32>(),
            )))
        }
    };
    assert!(((out) == (9)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
