#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe trait Animal {
    unsafe fn bark(&self) -> bool;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, Copyable, Constructors)]
#[constructor(constructor_1)]
pub struct Dog {}
impl Dog {
    pub unsafe fn constructor_1(this: *mut Self) {}
}
impl IsNothrowMoveConstructible for Dog {
    type Type = TrueType;
}
impl IsCopyConstructible for Dog {
    type Type = TrueType;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, Copyable, Constructors)]
#[constructor(constructor_1)]
pub struct Cat {}
impl Cat {
    unsafe fn meow(this: *const Self) -> bool {
        return true;
    }
    pub unsafe fn constructor_1(this: *mut Self) {}
}
impl IsNothrowMoveConstructible for Cat {
    type Type = TrueType;
}
impl IsCopyConstructible for Cat {
    type Type = TrueType;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(dog, Dog::constructor_1());
    let mut animal: *mut dyn Animal = (&mut dog as *mut Dog);
    let mut eat1: bool = (*(animal).cast_const()).bark();
    object!(cat, Cat::constructor_1());
    animal = (&mut cat as *mut Cat);
    let mut eat2: bool = (*(animal).cast_const()).bark();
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
