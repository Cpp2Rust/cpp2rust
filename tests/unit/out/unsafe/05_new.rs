#![feature(arbitrary_self_types, arbitrary_self_types_pointers)]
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct A {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct D {}
impl D {
    pub unsafe fn operator_call(self: LvalueRef<Const<Self>>, mut ptr: *const A) {
        let this = (self.as_ptr() as *const D);
        {
            let __p = ptr;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p.cast_mut()))
            }
        };
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut d: *mut i32 = (Box::leak(Box::new(0)) as *mut i32);
    (*d) = 5;
    {
        let __p = d;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    let mut c: *const i32 = (Box::leak(Box::new(3)) as *mut i32).cast_const();
    {
        let __p = c;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p.cast_mut()))
        }
    };
    {
        temporary!(__tmp_0: D = ZeroInitialization::zero_init());
        (&(*(temporary!(__tmp_0 = <D>::default()))))
            .bind_lvalue_const()
            .operator_call((Box::leak(Box::new(<A>::default())) as *mut A).cast_const())
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
