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
pub struct StructWithCtor {
    x1_: i32,
    x2_: i32,
}
impl StructWithCtor {
    pub unsafe fn x1(this: *const Self) -> *const i32 {
        return &(*this).x1_;
    }
    pub unsafe fn x2(this: *const Self) -> *const i32 {
        return &(*this).x2_;
    }
}
impl ConstructibleFromUnsafe<(i32, i32)> for StructWithCtor {
    unsafe fn constructor(this: *mut Self, (mut x1, mut x2): (i32, i32)) {
        (&raw mut (*this).x1_).write(x1);
        (&raw mut (*this).x2_).write(x2);
        (*this).x1_.prefix_inc();
        (*this).x2_.prefix_dec();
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
)]
pub struct Value_ {
    pub v: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for Value_ {
    unsafe fn constructor(this: *mut Self, (mut u,): (i32,)) {
        (&raw mut (*this).v).write(u);
    }
}
impl ConvertibleToUnsafe<Value_> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for Value_ {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <Value_ as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Value_> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for Value_ {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <Value_ as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Value_> for RvalueRefUnsafe<i32> {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct Ptr_ {
    pub v1: Value_,
    pub v2: Value_,
}
impl ConstructibleFromUnsafe<()> for Ptr_ {
    unsafe fn constructor(this: *mut Self, _: ()) {
        <Value_ as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut (*this).v1, (11,));
        <Value_ as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut (*this).v2, (22,));
    }
}
impl Default for Ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Ptr_ = <Ptr_>::zero_init();
                <Ptr_ as ConstructibleFromUnsafe<()>>::constructor(&raw mut __v, ());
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
    object_unsafe!(struct_with_ctor, StructWithCtor, (i32, i32,), (1, 2,));
    let mut x: i32 = 3;
    assert!(
        (((*(unsafe { foo_0(&mut x,) })) == (3))
            && ((*(unsafe { StructWithCtor::x1(&raw const struct_with_ctor,) })) == (2)))
            && ((*(unsafe { StructWithCtor::x2(&raw const struct_with_ctor,) })) == (1))
    );
    object_unsafe!(p, Ptr_);
    assert!(((p.v1.v) == (11)));
    assert!(((p.v2.v) == (22)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
