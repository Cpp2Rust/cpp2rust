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
    let mut N: i32 = 5;
    let mut A: *mut i32 = libcc2rs::alloc_array_unsafe::<i32>((N as usize), || 0_i32);
    {
        let __p = A;
        if !__p.is_null() {
            libcc2rs::dealloc_array_unsafe(__p);
        }
    };
    let N2: *mut i32 = &mut N;
    let mut A2: *mut i32 = libcc2rs::alloc_array_unsafe::<i32>(((*N2) as usize), || 0_i32);
    {
        let __p = A2;
        if !__p.is_null() {
            libcc2rs::dealloc_array_unsafe(__p);
        }
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
