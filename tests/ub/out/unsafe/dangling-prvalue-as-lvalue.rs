#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn foo_0(a: *const i32) -> *const i32 {
    return a;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, CxxVector<i32>, |v| {
        temporary!(__tmp_1: [ i32 ; 2] );
        temporary!(__tmp_0: CxxInitializerList<i32> );
        Constructor::constructor(
            (v),
            (({
                temporary!(
                    __tmp_0 = CxxInitializerList::new(
                        ({
                            temporary!(__tmp_1 = [1, 2,]);
                            &mut __tmp_1
                        } as *const i32),
                        2
                    )
                );
                &mut __tmp_0
            })
            .bind_parameter_object(),),
        )
    });
    let b: *const i32 = {
        temporary!(__tmp_2: RandomAccessIterator<i32> );
        foo_0(
            &(*Indirection::indirection(
                ({
                    temporary!(__tmp_2 = CxxVector::begin((&mut v).bind_lvalue()));
                    &mut __tmp_2
                })
                .bind_lvalue_const(),
            )
            .as_ptr()),
        )
    };
    CxxVector::clear((&mut v).bind_lvalue());
    return (*b);
}
pub unsafe fn __cpp2rust_init_globals() {}
