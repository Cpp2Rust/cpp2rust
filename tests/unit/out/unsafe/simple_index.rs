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
    object!(v, CxxVector<bool>, |v| {
        temporary!(__tmp_1: [ bool ; 1]  = ZeroInitialization::zero_init());
        temporary!(__tmp_0: CxxInitializerList<bool>  = ZeroInitialization::zero_init());
        Constructor::constructor(
            (v),
            ((temporary!(
                __tmp_0 =
                    CxxInitializerList::new((temporary!(__tmp_1 = [true,]) as *const bool), 1)
            ))
            .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_2: *mut bool  = ZeroInitialization::zero_init());
        assert!(*(*temporary!(__tmp_2 = CxxVector::element((&mut v).bind_lvalue(), 0_usize))))
    };
    let mut r: *mut bool = CxxVector::element((&mut v).bind_lvalue(), 0_usize);
    let mut copy: *mut bool = r;
    assert!(*copy);
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
