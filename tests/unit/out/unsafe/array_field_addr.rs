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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct S {
    pub before: i32,
    pub mask: [u8; 4],
    pub after: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Inner {
    pub a: [i32; 2],
    pub b: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Outer {
    pub inner: Inner,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut o: Outer = Outer {
        inner: Inner {
            a: [0_i32; 2],
            b: 0_i32,
        },
    };
    let mut p: *mut Inner = (&mut o.inner as *mut Inner);
    assert!(
        (((((*p).a.as_mut_ptr().offset((2) as isize)) == (&mut (*p).b as *mut i32)) as i32)
            == (((((*p).a.as_mut_ptr().offset((2) as isize)) <= (&mut (*p).b as *mut i32))
                && (((*p).a.as_mut_ptr().offset((2) as isize)) >= (&mut (*p).b as *mut i32)))
                as i32))
    );
    let mut s: *mut S = (c_malloc((::std::mem::size_of::<S>())) as *mut S);
    assert!((!((s).is_null())));
    (*s).before = 1;
    {
        let mut __tmp_0 = { ((*s).mask.as_mut_ptr() as *mut ::libc::c_void) };
        let byte_0 = (__tmp_0) as *mut u8;
        for offset in 0..(::std::mem::size_of::<[u8; 4]>()) {
            *byte_0.offset(offset as isize) = (5) as u8;
        }
        (__tmp_0)
    };
    (*s).after = 2;
    (*((&mut (*s).mask as *mut [u8; 4]) as *mut u8)) = 7_u8;
    let mut out: [u8; 4] = [0_u8; 4];
    {
        let mut __tmp_1 = { (out.as_mut_ptr() as *mut ::libc::c_void) };
        let mut __tmp_2 = { ((&mut (*s).mask as *mut [u8; 4]) as *const ::libc::c_void) };
        if (::std::mem::size_of::<[u8; 4]>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_2),
                (__tmp_1),
                (::std::mem::size_of::<[u8; 4]>()),
            )
        }
        (__tmp_1)
    };
    assert!((((out[(0) as usize] as i32) == (7)) && ((out[(3) as usize] as i32) == (5))));
    assert!(((((*s).before) == (1)) && (((*s).after) == (2))));
    c_free((s as *mut ::libc::c_void));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
