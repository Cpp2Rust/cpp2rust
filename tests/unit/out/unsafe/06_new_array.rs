extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn take_0(p: *mut *mut libc::c_char) -> libc::c_char {
    (*(*p).offset((0) as isize)) = (9 as libc::c_char);
    let mut c: libc::c_char = (*(*p).offset((0) as isize));
    {
        let __p = (*p);
        if !__p.is_null() {
            libcc2rs::dealloc_array_unsafe(__p);
        }
    };
    return c;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut e: *mut i32 = libcc2rs::alloc_array_unsafe::<i32>(2_usize, || 0_i32);
    (*e.offset((0) as isize)) = 6;
    (*e.offset((1) as isize)) = 7;
    {
        let __p = e;
        if !__p.is_null() {
            libcc2rs::dealloc_array_unsafe(__p);
        }
    };
    let mut c: libc::c_char = (unsafe {
        let mut _p: *mut libc::c_char =
            libcc2rs::alloc_array_unsafe::<libc::c_char>(4_usize, || (0 as libc::c_char));
        take_0(&mut _p)
    });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
