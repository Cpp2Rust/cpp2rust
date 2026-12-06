extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe trait Animal {
    unsafe fn bark(&self) -> bool;
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    CopyableUnsafe,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct Dog {}
impl Dog {
    pub unsafe fn constructor_1(this: *mut Self) {}
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    CopyableUnsafe,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct Cat {}
impl Cat {
    unsafe fn meow(this: *const Self) -> bool {
        return true;
    }
    pub unsafe fn constructor_1(this: *mut Self) {}
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object_unsafe!(dog, Dog::constructor_1());
    let mut animal: *mut dyn Animal = (&mut dog as *mut Dog);
    let mut eat1: bool = (unsafe { (*(animal).cast_const()).bark() });
    object_unsafe!(cat, Cat::constructor_1());
    animal = (&mut cat as *mut Cat);
    let mut eat2: bool = (unsafe { (*(animal).cast_const()).bark() });
    assert!((eat1) && (!(eat2)));
    return 0;
}
unsafe impl Animal for Cat {
    unsafe fn bark(&self) -> bool {
        return false;
    }
}
unsafe impl Animal for Dog {
    unsafe fn bark(&self) -> bool {
        return true;
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
