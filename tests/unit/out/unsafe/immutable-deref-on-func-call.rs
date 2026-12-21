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
pub struct Item {
    pub value: i32,
}
impl Item {
    pub unsafe fn foo(self: LvalueRef<Self>, mut other: *mut Item) {
        let this = (self.as_ptr() as *mut Item);
        (*other).value = 10;
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut arr: *mut Item = Box::leak(
        (0..2_usize)
            .map(|_| <Item>::default())
            .collect::<Box<[Item]>>(),
    )
    .as_mut_ptr();
    (*arr.offset((0) as isize)).value = 1;
    (*arr.offset((1) as isize)).value = 2;
    ({
        let _other: *mut Item = (&mut (*arr.offset((1) as isize)) as *mut Item);
        (&raw mut (*arr.offset((0) as isize)))
            .bind_lvalue()
            .foo(_other)
    });
    let mut result: i32 =
        (((*arr.offset((0) as isize)).value) + ((*arr.offset((1) as isize)).value));
    {
        let __p = arr;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<Item>(),
            )))
        }
    };
    assert!(((result) == (11)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
