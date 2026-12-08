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
    object!(v, UnsafeCxxVector<i32>, |v| {
        DefaultConstructible::default_constructor((v))
    });
    UnsafeCxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut 1).bind_rvalue());
    UnsafeCxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut 2).bind_rvalue());
    UnsafeCxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut 3).bind_rvalue());
    let mut square: i32 = 0;
    'loop_: for __begin1 in Iterator::new(
        UnsafeCxxVector::begin((&mut v).bind_lvalue()),
        UnsafeCxxVector::end((&mut v).bind_lvalue()),
    ) {
        let mut e1: i32 = (*Indirection::indirection((__begin1).bind_lvalue_const()).as_ptr());
        'loop_: for __begin2 in Iterator::new(
            UnsafeCxxVector::begin((&mut v).bind_lvalue()),
            UnsafeCxxVector::end((&mut v).bind_lvalue()),
        ) {
            let mut e2: i32 = (*Indirection::indirection((__begin2).bind_lvalue_const()).as_ptr());
            square += ((e1) * (e2));
        }
    }
    'loop_: for __begin1 in Iterator::new(
        UnsafeCxxVector::begin((&mut v).bind_lvalue()),
        UnsafeCxxVector::end((&mut v).bind_lvalue()),
    ) {
        let e1: *mut i32 =
            &mut (*Indirection::indirection((__begin1).bind_lvalue_const()).as_ptr());
        'loop_: for __begin2 in Iterator::new(
            UnsafeCxxVector::begin((&mut v).bind_lvalue()),
            UnsafeCxxVector::end((&mut v).bind_lvalue()),
        ) {
            let e2: *const i32 =
                &(*Indirection::indirection((__begin2).bind_lvalue_const()).as_ptr());
            square += ((*e1) * (*e2));
        }
    }
    'loop_: for __begin1 in Iterator::new(
        UnsafeCxxVector::begin((&mut v).bind_lvalue()),
        UnsafeCxxVector::end((&mut v).bind_lvalue()),
    ) {
        let e1: *const i32 = &(*Indirection::indirection((__begin1).bind_lvalue_const()).as_ptr());
        'loop_: for __begin2 in Iterator::new(
            UnsafeCxxVector::begin((&mut v).bind_lvalue()),
            UnsafeCxxVector::end((&mut v).bind_lvalue()),
        ) {
            let e2: *mut i32 =
                &mut (*Indirection::indirection((__begin2).bind_lvalue_const()).as_ptr());
            square += ((*e1) * (*e2));
        }
    }
    'loop_: for __begin1 in Iterator::new(
        UnsafeCxxVector::begin((&mut v).bind_lvalue()),
        UnsafeCxxVector::end((&mut v).bind_lvalue()),
    ) {
        let e1: *mut i32 =
            &mut (*Indirection::indirection((__begin1).bind_lvalue_const()).as_ptr());
        'loop_: for __begin2 in Iterator::new(
            UnsafeCxxVector::begin((&mut v).bind_lvalue()),
            UnsafeCxxVector::end((&mut v).bind_lvalue()),
        ) {
            let e2: *mut i32 =
                &mut (*Indirection::indirection((__begin2).bind_lvalue_const()).as_ptr());
            square += ((*e1) * (*e2));
        }
    }
    object!(m, UnsafeCxxVector<UnsafeCxxVector<i32>>, |m| {
        DefaultConstructible::default_constructor((m))
    });
    object!(v1, UnsafeCxxVector<i32>, |v1| {
        DefaultConstructible::default_constructor((v1))
    });
    UnsafeCxxVector::push_back_rvalue((&mut m).bind_lvalue(), (&mut v1).bind_rvalue());
    object!(v2, UnsafeCxxVector<i32>, |v2| {
        DefaultConstructible::default_constructor((v2))
    });
    UnsafeCxxVector::push_back_rvalue((&mut m).bind_lvalue(), (&mut v2).bind_rvalue());
    object!(v3, UnsafeCxxVector<i32>, |v3| {
        DefaultConstructible::default_constructor((v3))
    });
    UnsafeCxxVector::push_back_rvalue((&mut m).bind_lvalue(), (&mut v3).bind_rvalue());
    'loop_: for __begin1 in Iterator::new(
        UnsafeCxxVector::begin((&mut m).bind_lvalue()),
        UnsafeCxxVector::end((&mut m).bind_lvalue()),
    ) {
        let row: *mut UnsafeCxxVector<i32> =
            &mut (*Indirection::indirection((__begin1).bind_lvalue_const()).as_ptr());
        'loop_: for __begin2 in Iterator::new(
            UnsafeCxxVector::begin((row).bind_lvalue()),
            UnsafeCxxVector::end((row).bind_lvalue()),
        ) {
            let col: *mut i32 =
                &mut (*Indirection::indirection((__begin2).bind_lvalue_const()).as_ptr());
            square += (*col);
        }
    }
    assert!(((square) == (144)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
