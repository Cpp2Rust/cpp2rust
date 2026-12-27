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
    object!(v1, (CxxVector<i32>), |v1| Constructor::construct((v1), ()));
    CxxVector::push_back((&mut v1).bind_lvalue(), (1));
    CxxVector::push_back((&mut v1).bind_lvalue(), (2));
    CxxVector::push_back((&mut v1).bind_lvalue(), (3));
    let mut sum: i32 = 0;
    {
        let mut __begin1: RandomAccessIterator<i32> = (v1).begin();
        let mut __end1: RandomAccessIterator<i32> = (v1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut x: i32 = (*((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut i32));
            sum += (*x.prefix_inc());
        }
    }
    {
        let mut __begin1: RandomAccessIterator<i32> = (v1).begin();
        let mut __end1: RandomAccessIterator<i32> = (v1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let x: i32 = (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                as *mut i32));
            sum += x;
        }
    }
    {
        let mut __begin1: RandomAccessIterator<i32> = (v1).begin();
        let mut __end1: RandomAccessIterator<i32> = (v1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let x: *mut i32 =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut i32));
            (*x) += 10;
        }
    }
    {
        let mut __begin1: RandomAccessIterator<i32> = (v1).begin();
        let mut __end1: RandomAccessIterator<i32> = (v1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let x: *const i32 = &(*((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut i32));
            sum += (*x);
        }
    }
    object!(v2, (CxxVector<*mut i32>), |v2| Constructor::construct(
        (v2),
        ()
    ));
    CxxVector::push_back(
        (&mut v2).bind_lvalue(),
        (&mut (*(v1).element((0_usize))) as *mut i32),
    );
    CxxVector::push_back(
        (&mut v2).bind_lvalue(),
        (&mut (*(v1).element((1_usize))) as *mut i32),
    );
    CxxVector::push_back(
        (&mut v2).bind_lvalue(),
        (&mut (*(v1).element((2_usize))) as *mut i32),
    );
    {
        let mut __begin1: RandomAccessIterator<*mut i32> = (v2).begin();
        let mut __end1: RandomAccessIterator<*mut i32> = (v2).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut p: *mut i32 = (*((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut *mut i32));
            (*p) += 5;
        }
    }
    {
        let mut __begin1: RandomAccessIterator<*mut i32> = (v2).begin();
        let mut __end1: RandomAccessIterator<*mut i32> = (v2).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let p: *mut i32 = (*((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut *mut i32));
            sum += (*p);
        }
    }
    {
        let mut __begin1: RandomAccessIterator<*mut i32> = (v2).begin();
        let mut __end1: RandomAccessIterator<*mut i32> = (v2).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut p: *mut i32 = (*((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut *mut i32));
            (*p) += 5;
        }
    }
    {
        let mut __begin1: RandomAccessIterator<*mut i32> = (v2).begin();
        let mut __end1: RandomAccessIterator<*mut i32> = (v2).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut p: *const i32 =
                (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut *mut i32))
                    .cast_const();
            sum += (*p);
        }
    }
    assert!(((sum) == (168)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
