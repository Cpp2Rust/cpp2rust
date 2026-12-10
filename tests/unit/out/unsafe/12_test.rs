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
    object!(v, CxxVector<CxxVector<i32>>, |v| {
        DefaultConstructible::default_constructor((v))
    });
    {
        let mut __tmp_0: CxxVector<i32> = ZeroInitialization::zero_init();
        let mut __tmp_1: CxxVector<i32> = ZeroInitialization::zero_init();
        CxxVector::push_back_rvalue(
            (&mut v).bind_lvalue(),
            ({
                {
                    Constructor::constructor((&raw mut __tmp_1), (10_usize,));
                };
                &mut __tmp_0
            })
            .bind_rvalue(),
        )
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
