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
    object!(vec_, CxxVector<u32>, |vec_| {
        DefaultConstructible::default_constructor((vec_))
    });
    {
        temporary!(__tmp_0: u32 );
        CxxVector::push_back_rvalue(
            (&mut vec_).bind_lvalue(),
            ({
                temporary!(__tmp_0 = 67305985_u32);
                &mut __tmp_0
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_1: u32 );
        CxxVector::push_back_rvalue(
            (&mut vec_).bind_lvalue(),
            ({
                temporary!(__tmp_1 = 134678021_u32);
                &mut __tmp_1
            })
            .bind_rvalue(),
        )
    };
    let mut bytes: *mut u8 = ((CxxVector::data((&mut vec_).bind_lvalue())) as *mut u8);
    assert!((((*bytes.offset((0) as isize)) as i32) == (1)));
    assert!((((*bytes.offset((1) as isize)) as i32) == (2)));
    assert!((((*bytes.offset((2) as isize)) as i32) == (3)));
    assert!((((*bytes.offset((3) as isize)) as i32) == (4)));
    assert!((((*bytes.offset((4) as isize)) as i32) == (5)));
    assert!((((*bytes.offset((7) as isize)) as i32) == (8)));
    (*bytes.offset((4) as isize)) = 255_u8;
    assert!(((*CxxVector::element((&mut vec_).bind_lvalue(), 1_usize)) == (134678271_u32)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
