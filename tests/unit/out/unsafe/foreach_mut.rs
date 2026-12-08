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
    object!(v1, std_vector_int__std_allocator_int__, |v1| {
        DefaultConstructible::default_constructor(v1)
    });
    UnsafeCxxVector::push_back_rvalue((&mut v1).bind_lvalue(), (&mut 1).bind_rvalue());
    UnsafeCxxVector::push_back_rvalue((&mut v1).bind_lvalue(), (&mut 2).bind_rvalue());
    UnsafeCxxVector::push_back_rvalue((&mut v1).bind_lvalue(), (&mut 3).bind_rvalue());
    let mut sum: i32 = 0;
    'loop_: for x in IterRange::new(
        UnsafeCxxVector::begin((&mut v1).bind_lvalue()),
        UnsafeCxxVector::end((&mut v1).bind_lvalue()),
    ) {
        let mut x: i32 = (*x.iter_deref());
        sum += (*x.prefix_inc());
    }
    'loop_: for x in IterRange::new(
        UnsafeCxxVector::begin((&mut v1).bind_lvalue()),
        UnsafeCxxVector::end((&mut v1).bind_lvalue()),
    ) {
        let x: i32 = (*x.iter_deref());
        sum += x;
    }
    'loop_: for x in IterRange::new(
        UnsafeCxxVector::begin((&mut v1).bind_lvalue()),
        UnsafeCxxVector::end((&mut v1).bind_lvalue()),
    ) {
        let x: *mut i32 = &mut (*x.iter_deref());
        (*x) += 10;
    }
    'loop_: for x in IterRange::new(
        UnsafeCxxVector::begin((&mut v1).bind_lvalue()),
        UnsafeCxxVector::end((&mut v1).bind_lvalue()),
    ) {
        let x: *const i32 = &(*x.iter_deref());
        sum += (*x);
    }
    object!(v2, std_vector_int_ptr__std_allocator_int_ptr__, |v2| {
        DefaultConstructible::default_constructor(v2)
    });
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
        let mut p: *mut i32 = (*p.iter_deref());
        (*p) += 5;
    }
    'loop_: for p in IterRange::new(
        UnsafeCxxVector::begin((&mut v2).bind_lvalue()),
        UnsafeCxxVector::end((&mut v2).bind_lvalue()),
    ) {
        let p: *mut i32 = (*p.iter_deref());
        sum += (*p);
    }
    'loop_: for p in IterRange::new(
        UnsafeCxxVector::begin((&mut v2).bind_lvalue()),
        UnsafeCxxVector::end((&mut v2).bind_lvalue()),
    ) {
        let mut p: *mut i32 = (*p.iter_deref());
        (*p) += 5;
    }
    'loop_: for p in IterRange::new(
        UnsafeCxxVector::begin((&mut v2).bind_lvalue()),
        UnsafeCxxVector::end((&mut v2).bind_lvalue()),
    ) {
        let mut p: *const i32 = (*p.iter_deref()).cast_const();
        sum += (*p);
    }
    assert!(((sum) == (168)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
