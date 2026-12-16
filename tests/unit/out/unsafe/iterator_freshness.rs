#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn foo_0(a0: ParameterObject<RandomAccessIterator<i32>>) {
    let a0 = (a0.as_ptr() as *mut RandomAccessIterator<i32>);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(vec_, (CxxVector<i32>), |vec_| Constructor::constructor(
        (vec_),
        (4_usize,)
    ));
    object!(it, (RandomAccessIterator<i32>), |it| (it)
        .write(CxxVector::begin((&raw mut vec_).bind_lvalue())));
    {
        temporary!(__tmp_0: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_0,
                CopyConstructible::copy_constructor(
                    (&raw mut __tmp_0),
                    (&raw mut it).bind_lvalue_const()
                )
            );
            foo_0(ParameterObject::bind(&raw mut __tmp_0))
        })
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
