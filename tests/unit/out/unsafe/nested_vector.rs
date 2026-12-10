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
    object!(v1, CxxVector<CxxVector<i32>>, |v1| {
        DefaultConstructible::default_constructor((v1))
    });
    object!(v2, CxxVector<i32>, |v2| {
        temporary!(__tmp_1: [ i32 ; 1] );
        temporary!(__tmp_0: CxxInitializerList<i32> );
        Constructor::constructor(
            (v2),
            (({
                temporary!(
                    __tmp_0 = CxxInitializerList::new(
                        ({
                            temporary!(__tmp_1 = [1,]);
                            &mut __tmp_1
                        } as *const i32),
                        1
                    )
                );
                &mut __tmp_0
            })
            .bind_parameter_object(),),
        )
    });
    CxxVector::push_back((&mut v1).bind_lvalue(), (&mut v2).bind_lvalue_const());
    assert!(
        ((*CxxVector::at(
            (&mut *CxxVector::back((&mut v1).bind_lvalue())).bind_lvalue(),
            0_usize
        )) == (1))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
