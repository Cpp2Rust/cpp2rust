#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct S {
    pub a: i32,
}
pub static mut s_0: std::cell::LazyCell<*mut S> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: *mut S = std::ptr::null_mut();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut s_0))
        });
        __static
    }
});
pub static mut file_1: std::cell::LazyCell<*mut ::libc::FILE> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: *mut ::libc::FILE = std::ptr::null_mut();
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut file_1))
            });
            __static
        }
    });
pub static mut size_2: std::cell::LazyCell<usize> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: usize = 0_usize;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut size_2))
        });
        __static
    }
});
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut s_0)).is_null());
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut file_1)).is_null());
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut size_2)) == (0_usize)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const s_0);
    std::cell::LazyCell::force(&*&raw const file_1);
    std::cell::LazyCell::force(&*&raw const size_2);
}
