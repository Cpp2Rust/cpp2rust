#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, CxxVector<i32>, |v| {
        temporary!(__tmp_1: [ i32 ; 3] );
        temporary!(__tmp_0: CxxInitializerList<i32> );
        Constructor::constructor(
            (v),
            (({
                temporary!(
                    __tmp_0 = CxxInitializerList::new(
                        ({
                            temporary!(__tmp_1 = [1, 2, 3,]);
                            &mut __tmp_1
                        } as *const i32),
                        3
                    )
                );
                &mut __tmp_0
            })
            .bind_parameter_object(),),
        )
    });
    let mut idx: usize = CxxVector::size((&mut v).bind_lvalue_const());
    let mut p: *mut i32 = (&mut *CxxVector::at((&mut v).bind_lvalue(), idx));
    return (((p).is_null()) as i32);
}
pub unsafe fn __cpp2rust_init_globals() {}
