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
pub struct S {
    pub r: *const i32,
}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for S {
    unsafe fn constructor(this: *mut Self, (x,): (LvalueRefUnsafe<Const<i32>>,)) {
        let x = (x.as_ptr() as *const i32);
        (&raw mut (*this).r).write(x);
    }
}
impl ConvertibleToUnsafe<S> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for S {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <S as ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)>>::constructor(
                this,
                (src.into(),),
            )
        }
    }
}
impl ConvertibleToUnsafe<S> for RvalueRefUnsafe<i32> {}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object_unsafe!(s, S, |s| {
        let mut __tmp_0: i32 = 5;
        <S as ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)>>::constructor(
            s,
            (LvalueRefUnsafe::bind(&mut __tmp_0),),
        )
    });
    assert!(((*s.r) == (5)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
