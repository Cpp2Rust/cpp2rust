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
    let mut x1: i32 = 1;
    let mut x2: i16 = 2_i16;
    let mut x3: u32 = 4_u32;
    object!(v, CxxVector<i32>, |v| {
        DefaultConstructible::default_constructor((v))
    });
    {
        temporary!(__tmp_0: i32 );
        CxxVector::push_back_rvalue(
            (&mut v).bind_lvalue(),
            ({
                temporary!(__tmp_0 = 1);
                &mut __tmp_0
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_1: i32 );
        CxxVector::push_back_rvalue(
            (&mut v).bind_lvalue(),
            ({
                temporary!(__tmp_1 = 2);
                &mut __tmp_1
            })
            .bind_rvalue(),
        )
    };
    let mut sum: i32 = 0;
    {
        'loop_: for __begin1 in Iterator::new(
            CxxVector::begin((&mut v).bind_lvalue()),
            CxxVector::end((&mut v).bind_lvalue()),
        ) {
            let mut elem: i32 =
                (*Indirection::indirection((__begin1).bind_lvalue_const()).as_ptr());
            sum += elem;
        }
    }
    assert!(((sum) == (3)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
