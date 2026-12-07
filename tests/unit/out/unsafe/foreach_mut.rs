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
    let mut v1: UnsafeCxxVector<i32> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    UnsafeCxxVector::push_back_rvalue((&mut v1).bind_lvalue(), (&mut 1).bind_rvalue());
    UnsafeCxxVector::push_back_rvalue((&mut v1).bind_lvalue(), (&mut 2).bind_rvalue());
    UnsafeCxxVector::push_back_rvalue((&mut v1).bind_lvalue(), (&mut 3).bind_rvalue());
    let mut sum: i32 = 0;
    'loop_: for x in IterRange::new(
        UnsafeCxxVector::begin((&mut v1).bind_lvalue()),
        UnsafeCxxVector::end((&mut v1).bind_lvalue()),
    ) {
        let mut x: i32 = (*Indirection::indirection((&mut x).bind_lvalue_const()).as_ptr());
        sum += (*(PrefixIncrement::prefix_increment((&mut x).bind_lvalue()).as_ptr() as *mut i32));
    }
    'loop_: for x in IterRange::new(
        UnsafeCxxVector::begin((&mut v1).bind_lvalue()),
        UnsafeCxxVector::end((&mut v1).bind_lvalue()),
    ) {
        let x: i32 = (*Indirection::indirection((&mut x).bind_lvalue_const()).as_ptr());
        sum += x;
    }
    'loop_: for x in IterRange::new(
        UnsafeCxxVector::begin((&mut v1).bind_lvalue()),
        UnsafeCxxVector::end((&mut v1).bind_lvalue()),
    ) {
        let x: *mut i32 = &mut (*Indirection::indirection((&mut x).bind_lvalue_const()).as_ptr());
        (*x) += 10;
    }
    'loop_: for x in IterRange::new(
        UnsafeCxxVector::begin((&mut v1).bind_lvalue()),
        UnsafeCxxVector::end((&mut v1).bind_lvalue()),
    ) {
        let x: *const i32 = &(*Indirection::indirection((&mut x).bind_lvalue_const()).as_ptr());
        sum += (*x);
    }
    let mut v2: UnsafeCxxVector<*mut i32> = {
        let mut __v: UnsafeCxxVector<*mut i32, UnsafeCxxStdAllocator<*mut i32>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    UnsafeCxxVector::push_back_rvalue(
        (&mut v2).bind_lvalue(),
        (&mut { (&mut (*UnsafeCxxVector::element((&mut v1).bind_lvalue(), 0_usize)) as *mut i32) })
            .bind_rvalue(),
    );
    UnsafeCxxVector::push_back_rvalue(
        (&mut v2).bind_lvalue(),
        (&mut { (&mut (*UnsafeCxxVector::element((&mut v1).bind_lvalue(), 1_usize)) as *mut i32) })
            .bind_rvalue(),
    );
    UnsafeCxxVector::push_back_rvalue(
        (&mut v2).bind_lvalue(),
        (&mut { (&mut (*UnsafeCxxVector::element((&mut v1).bind_lvalue(), 2_usize)) as *mut i32) })
            .bind_rvalue(),
    );
    'loop_: for p in IterRange::new(
        UnsafeCxxVector::begin((&mut v2).bind_lvalue()),
        UnsafeCxxVector::end((&mut v2).bind_lvalue()),
    ) {
        let mut p: *mut i32 = (*Indirection::indirection((&mut p).bind_lvalue_const()).as_ptr());
        (*p) += 5;
    }
    'loop_: for p in IterRange::new(
        UnsafeCxxVector::begin((&mut v2).bind_lvalue()),
        UnsafeCxxVector::end((&mut v2).bind_lvalue()),
    ) {
        let p: *mut i32 = (*Indirection::indirection((&mut p).bind_lvalue_const()).as_ptr());
        sum += (*p);
    }
    'loop_: for p in IterRange::new(
        UnsafeCxxVector::begin((&mut v2).bind_lvalue()),
        UnsafeCxxVector::end((&mut v2).bind_lvalue()),
    ) {
        let mut p: *mut i32 = (*Indirection::indirection((&mut p).bind_lvalue_const()).as_ptr());
        (*p) += 5;
    }
    'loop_: for p in IterRange::new(
        UnsafeCxxVector::begin((&mut v2).bind_lvalue()),
        UnsafeCxxVector::end((&mut v2).bind_lvalue()),
    ) {
        let mut p: *const i32 =
            (*Indirection::indirection((&mut p).bind_lvalue_const()).as_ptr()).cast_const();
        sum += (*p);
    }
    assert!(((sum) == (168)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
