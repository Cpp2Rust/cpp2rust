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
pub struct Inner {
    pub a: i32,
    pub b: i32,
}
pub unsafe fn sum_inner_0(mut i: *mut Inner) -> i32 {
    return (((*i).a) + ((*i).b));
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    FnPtrArg,
    VaArg,
    ZeroInitializationUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
)]
pub union anon_1 {
    pub inner: Inner,
    pub raw_: [libc::c_char; 16],
}
impl Default for anon_1 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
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
pub struct Outer {
    pub u: anon_1,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut standalone: Inner = <Inner>::default();
    standalone.a = 3;
    standalone.b = 4;
    assert!(((unsafe { sum_inner_0((&mut standalone as *mut Inner),) }) == (7)));
    let mut outer: Outer = <Outer>::default();
    {
        let mut __tmp_0 = { ((&mut outer as *mut Outer) as *mut ::libc::c_void) };
        let byte_0 = __tmp_0 as *mut u8;
        for offset in 0..::std::mem::size_of::<Outer>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        __tmp_0
    };
    outer.u.inner.a = 3;
    outer.u.inner.b = 4;
    assert!(((unsafe { sum_inner_0((&mut outer.u.inner as *mut Inner),) }) == (7)));
    assert!((((outer.u.raw_[(0) as usize] as u8) as i32) == (3)));
    assert!((((outer.u.raw_[(4) as usize] as u8) as i32) == (4)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
