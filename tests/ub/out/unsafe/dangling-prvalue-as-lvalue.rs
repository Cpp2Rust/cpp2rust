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
pub unsafe fn foo_0(a: LvalueRef<Const<i32>>) -> LvalueRef<Const<i32>> {
    let a = (a.as_ptr() as *const i32);
    return LvalueRef::bind(a);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2,]) as *const i32), 2)))
                .bind_parameter_object(),
        )
    ));
    let b: *const i32 = {
        temporary!(__tmp_0: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ((foo_0(LvalueRef::bind(
            &(*((Indirection::indirection(
                (temporary!(
                    __tmp_0,
                    (&raw mut __tmp_0).write(CxxVector::begin((&mut v).bind_lvalue()))
                ))
                .bind_lvalue_const(),
            ))
            .as_ptr() as *mut i32)),
        )))
        .as_ptr() as *const i32)
    };
    CxxVector::clear((&mut v).bind_lvalue());
    return (*b);
}
pub unsafe fn __cpp2rust_init_globals() {}
