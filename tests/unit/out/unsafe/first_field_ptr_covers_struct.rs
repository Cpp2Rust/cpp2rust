extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    Default,
)]
pub struct In {
    pub a: i16,
    pub b: i16,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    Default,
)]
pub struct S {
    pub x: i32,
    pub in_: In,
    pub z: i32,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut src: S = S {
        x: 1,
        in_: In { a: 2_i16, b: 3_i16 },
        z: 4,
    };
    let mut p: *mut S = (libcc2rs::malloc_unsafe(::std::mem::size_of::<S>()) as *mut S);
    assert!((!((p).is_null())));
    {
        let mut __tmp_0 = { ((&mut (*p).x as *mut i32) as *mut ::libc::c_void) };
        let mut __tmp_1 = { ((&mut src as *mut S) as *const ::libc::c_void) };
        if ::std::mem::size_of::<S>() != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, ::std::mem::size_of::<S>())
        }
        __tmp_0
    };
    assert!(
        ((((((*p).x) == (1)) && (((*p).in_.a as i32) == (2))) && (((*p).in_.b as i32) == (3)))
            && (((*p).z) == (4)))
    );
    let mut n: In = In { a: 5_i16, b: 6_i16 };
    {
        let mut __tmp_2 = { ((&mut (*p).in_ as *mut In) as *mut ::libc::c_void) };
        let mut __tmp_3 = { ((&mut n as *mut In) as *const ::libc::c_void) };
        if ::std::mem::size_of::<In>() != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_3, __tmp_2, ::std::mem::size_of::<In>())
        }
        __tmp_2
    };
    assert!(
        ((((((*p).x) == (1)) && (((*p).in_.a as i32) == (5))) && (((*p).in_.b as i32) == (6)))
            && (((*p).z) == (4)))
    );
    let mut bz: *mut u8 = ((&mut (*p).z as *mut i32) as *mut u8);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                (*bz.offset((i) as isize)) = 1_u8;
            }
            i.postfix_inc();
        }
    }
    assert!(((((*p).z) == (16843009)) && (((*p).in_.b as i32) == (6))));
    libcc2rs::free_unsafe((p as *mut ::libc::c_void));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
