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
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[constructor(constructor_1, value(i32), value(i32))]
pub struct StructWithCtor {
    x1_: i32,
    x2_: i32,
}
impl StructWithCtor {
    pub unsafe fn constructor_1(this: *mut Self, mut x1: i32, mut x2: i32) {
        (&raw mut (*this).x1_).write(x1);
        (&raw mut (*this).x2_).write(x2);
        (*this).x1_.prefix_inc();
        (*this).x2_.prefix_dec();
    }
    pub unsafe fn x1(this: *const Self) -> *const i32 {
        return &(*this).x1_;
    }
    pub unsafe fn x2(this: *const Self) -> *const i32 {
        return &(*this).x2_;
    }
}
pub unsafe fn foo_0(x: *mut i32) -> *mut i32 {
    return x;
}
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
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[constructor(constructor_1, value(i32))]
pub struct Value_ {
    pub v: i32,
}
impl Value_ {
    pub unsafe fn constructor_1(this: *mut Self, mut u: i32) {
        (&raw mut (*this).v).write(u);
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyCopyableUnsafe,
    ConversionsUnsafe,
)]
#[conversions(copy, move, default = constructor_1)]
pub struct Ptr_ {
    pub v1: Value_,
    pub v2: Value_,
}
impl Ptr_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        Value_::constructor_1(&raw mut (*this).v1, 11);
        Value_::constructor_1(&raw mut (*this).v2, 22);
    }
}
impl Default for Ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Ptr_ = ZeroInitializationUnsafe::zero_init();
                Ptr_::constructor_1(&raw mut __v);
                __v
            }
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
    object_unsafe!(struct_with_ctor, StructWithCtor::constructor_1(1, 2));
    let mut x: i32 = 3;
    assert!(
        (((*(unsafe { foo_0(&mut x,) })) == (3))
            && ((*(unsafe { StructWithCtor::x1(&raw const struct_with_ctor,) })) == (2)))
            && ((*(unsafe { StructWithCtor::x2(&raw const struct_with_ctor,) })) == (1))
    );
    object_unsafe!(p, Ptr_::constructor_1());
    assert!(((p.v1.v) == (11)));
    assert!(((p.v2.v) == (22)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
