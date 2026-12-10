#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn set_0(r: *mut i32) {
    (*r) = 7;
}
pub unsafe fn take_1(r: *mut i32) {
    (*r) = 8;
}
pub unsafe fn test_2() {
    let mut v: i32 = 1;
    let cr: *const i32 = &v;
    set_0((cr).cast_mut());
    assert!(((v) == (7)));
    take_1((cr).cast_mut());
    assert!(((v) == (8)));
    object!(vec_, CxxVector<i32>, |vec_| {
        temporary!(__tmp_1: [ i32 ; 1] );
        temporary!(__tmp_0: CxxInitializerList<i32> );
        Constructor::constructor(
            (vec_),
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
    let cvec: *const CxxVector<i32> = &vec_;
    {
        temporary!(__tmp_2: i32 );
        CxxVector::push_back_rvalue(
            ((cvec).cast_mut()).bind_lvalue(),
            ({
                temporary!(__tmp_2 = 2);
                &mut __tmp_2
            })
            .bind_rvalue(),
        )
    };
    assert!(((CxxVector::size((&mut vec_).bind_lvalue_const())) == (2_usize)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_2();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
