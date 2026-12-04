extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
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
    let mut p1: *mut i32 = libcc2rs::alloc_array_unsafe::<i32>(10_usize, || 0_i32);
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i) < (10_u32)) {
            'for_body: {
                (*p1.offset((i) as isize)) = (i as i32);
            }
            i.prefix_inc();
        }
    }
    let mut out: i32 =
        (*(unsafe { foo_0((&mut (*p1.offset((1) as isize)) as *mut i32)) }).offset((3) as isize));
    {
        let __p = p1;
        if !__p.is_null() {
            libcc2rs::dealloc_array_unsafe(__p);
        }
    };
    assert!(((out) == (9)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
