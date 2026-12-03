extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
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
    let mut arr: *mut u32 = libcc2rs::alloc_array_unsafe::<u32>(2_usize, || 0_u32);
    (*arr.offset((0) as isize)) = 67305985_u32;
    (*arr.offset((1) as isize)) = 134678021_u32;
    let mut bytes: *mut u8 = (arr as *mut u8);
    assert!((((*bytes.offset((0) as isize)) as i32) == (1)));
    assert!((((*bytes.offset((4) as isize)) as i32) == (5)));
    assert!((((*bytes.offset((7) as isize)) as i32) == (8)));
    (*bytes.offset((0) as isize)) = 170_u8;
    assert!(((*arr.offset((0) as isize)) == (67306154_u32)));
    (*bytes.offset((5) as isize)) = 187_u8;
    assert!(((*arr.offset((1) as isize)) == (134724357_u32)));
    {
        let __p = arr;
        if !__p.is_null() {
            libcc2rs::dealloc_array_unsafe(__p);
        }
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
