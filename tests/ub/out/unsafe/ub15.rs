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
    let mut arr: *mut i32 = libcc2rs::alloc_array_unsafe::<i32>(15_usize, || 0_i32);
    let mut ptr: *mut i32 = arr.offset((15) as isize);
    let mut out: i32 = (*ptr);
    {
        let __p = arr;
        if !__p.is_null() {
            libcc2rs::dealloc_array_unsafe(__p);
        }
    };
    return out;
}
pub unsafe fn __cpp2rust_init_globals() {}
