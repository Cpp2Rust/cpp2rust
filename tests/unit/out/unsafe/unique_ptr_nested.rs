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
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct Inner {
    pub x: i32,
    pub y: i32,
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(move_constructor, move_assign)]
pub struct Outer {
    pub inner: Option<Box<Inner>>,
}
impl Outer {
    pub unsafe fn construct_1(&mut self) {
        (&raw mut self.inner).write(None);
    }
}
impl DefaultConstructibleUnsafe for Outer {
    unsafe fn default_constructor(&mut self) {
        unsafe {
            Outer::construct_1(&mut *self);
        }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut o: Option<Box<Outer>> = Some(Box::new(Outer {
        inner: Some(Box::new(Inner { x: 10, y: 20 })),
    }));
    (*(*o
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const Outer as *mut Outer))
    .inner
    .as_deref()
    .map_or(::std::ptr::null_mut(), |v| v as *const Inner as *mut Inner))
    .x += 5;
    let mut sum: i32 = (((*(*o
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const Outer as *mut Outer))
    .inner
    .as_deref()
    .map_or(::std::ptr::null_mut(), |v| v as *const Inner as *mut Inner))
    .x) + ((*(*o
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const Outer as *mut Outer))
    .inner
    .as_deref()
    .map_or(::std::ptr::null_mut(), |v| v as *const Inner as *mut Inner))
    .y));
    let mut a: Option<Box<i32>> = Some(Box::new(100));
    let mut b: Option<Box<i32>> = Some(Box::new(0));
    (*b.as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)) = (*a
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32));
    assert!(
        (((sum)
            + (*b
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)))
            == (135))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
