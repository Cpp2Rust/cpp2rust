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
pub struct StructWithCtor {
    x1_: i32,
    x2_: i32,
}
impl StructWithCtor {
    pub unsafe fn construct(&mut self, mut x1: i32, mut x2: i32) {
        (&raw mut self.x1_).write(x1);
        (&raw mut self.x2_).write(x2);
        self.x1_.prefix_inc();
        self.x2_.prefix_dec();
    }
    pub unsafe fn x1(&self) -> *const i32 {
        return &self.x1_;
    }
    pub unsafe fn x2(&self) -> *const i32 {
        return &self.x2_;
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
    CppFromUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    Default,
)]
#[cpp_from(i32, construct, value)]
pub struct Value_ {
    pub v: i32,
}
impl Value_ {
    pub unsafe fn construct(&mut self, mut u: i32) {
        (&raw mut self.v).write(u);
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
)]
pub struct Ptr_ {
    pub v1: Value_,
    pub v2: Value_,
}
impl Ptr_ {
    pub unsafe fn construct(&mut self) {
        (&raw mut self.v1).write({
            let mut __v: Value_ = <Value_>::zero_init();
            Value_::construct(&mut __v, { 11 });
            __v
        });
        (&raw mut self.v2).write({
            let mut __v: Value_ = <Value_>::zero_init();
            Value_::construct(&mut __v, { 22 });
            __v
        });
    }
}
impl Default for Ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Ptr_ = <Ptr_>::zero_init();
                Ptr_::construct(&mut __v);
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
    let mut struct_with_ctor: StructWithCtor = {
        let mut __v: StructWithCtor = <StructWithCtor>::zero_init();
        StructWithCtor::construct(&mut __v, { 1 }, { 2 });
        __v
    };
    let mut x: i32 = 3;
    assert!(
        (((*(unsafe { foo_0(&mut x,) })) == (3))
            && ((*(unsafe { StructWithCtor::x1(&struct_with_ctor,) })) == (2)))
            && ((*(unsafe { StructWithCtor::x2(&struct_with_ctor,) })) == (1))
    );
    let mut p: Ptr_ = {
        let mut __v: Ptr_ = <Ptr_>::zero_init();
        Ptr_::construct(&mut __v);
        __v
    };
    assert!(((p.v1.v) == (11)));
    assert!(((p.v2.v) == (22)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
