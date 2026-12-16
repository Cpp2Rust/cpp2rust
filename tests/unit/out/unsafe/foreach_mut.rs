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
    object!(v1, (CxxVector<i32>), |v1| {
        DefaultConstructible::default_constructor((v1))
    });
    CxxVector::push_back_rvalue((&raw mut v1).bind_lvalue(), (&mut (1)).bind_rvalue());
    CxxVector::push_back_rvalue((&raw mut v1).bind_lvalue(), (&mut (2)).bind_rvalue());
    CxxVector::push_back_rvalue((&raw mut v1).bind_lvalue(), (&mut (3)).bind_rvalue());
    let mut sum: i32 = 0;
    {
        object!(__begin1, (RandomAccessIterator<i32>), |__begin1| (__begin1)
            .write(CxxVector::begin((&raw mut v1).bind_lvalue())));
        object!(__end1, (RandomAccessIterator<i32>), |__end1| (__end1)
            .write(CxxVector::end((&raw mut v1).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (&raw mut __begin1).bind_lvalue(),
            (&raw mut __end1).bind_lvalue_const(),
        ) {
            let mut x: i32 =
                (*Indirection::indirection((&raw mut __begin1).bind_lvalue_const()).as_ptr());
            sum += (*x.prefix_inc());
        }
    }
    {
        object!(__begin1, (RandomAccessIterator<i32>), |__begin1| (__begin1)
            .write(CxxVector::begin((&raw mut v1).bind_lvalue())));
        object!(__end1, (RandomAccessIterator<i32>), |__end1| (__end1)
            .write(CxxVector::end((&raw mut v1).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (&raw mut __begin1).bind_lvalue(),
            (&raw mut __end1).bind_lvalue_const(),
        ) {
            let x: i32 =
                (*Indirection::indirection((&raw mut __begin1).bind_lvalue_const()).as_ptr());
            sum += x;
        }
    }
    {
        object!(__begin1, (RandomAccessIterator<i32>), |__begin1| (__begin1)
            .write(CxxVector::begin((&raw mut v1).bind_lvalue())));
        object!(__end1, (RandomAccessIterator<i32>), |__end1| (__end1)
            .write(CxxVector::end((&raw mut v1).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (&raw mut __begin1).bind_lvalue(),
            (&raw mut __end1).bind_lvalue_const(),
        ) {
            let x: *mut i32 =
                &raw mut (*Indirection::indirection((&raw mut __begin1).bind_lvalue_const())
                    .as_ptr());
            (*x) += 10;
        }
    }
    {
        object!(__begin1, (RandomAccessIterator<i32>), |__begin1| (__begin1)
            .write(CxxVector::begin((&raw mut v1).bind_lvalue())));
        object!(__end1, (RandomAccessIterator<i32>), |__end1| (__end1)
            .write(CxxVector::end((&raw mut v1).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (&raw mut __begin1).bind_lvalue(),
            (&raw mut __end1).bind_lvalue_const(),
        ) {
            let x: *const i32 =
                &raw const (*Indirection::indirection((&raw mut __begin1).bind_lvalue_const())
                    .as_ptr());
            sum += (*x);
        }
    }
    object!(v2, (CxxVector<*mut i32>), |v2| {
        DefaultConstructible::default_constructor((v2))
    });
    CxxVector::push_back_rvalue(
        (&raw mut v2).bind_lvalue(),
        (&mut (&raw mut (*CxxVector::element((&raw mut v1).bind_lvalue(), 0_usize)) as *mut i32))
            .bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (&raw mut v2).bind_lvalue(),
        (&mut (&raw mut (*CxxVector::element((&raw mut v1).bind_lvalue(), 1_usize)) as *mut i32))
            .bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (&raw mut v2).bind_lvalue(),
        (&mut (&raw mut (*CxxVector::element((&raw mut v1).bind_lvalue(), 2_usize)) as *mut i32))
            .bind_rvalue(),
    );
    {
        object!(__begin1, (RandomAccessIterator<*mut i32>), |__begin1| {
            (__begin1).write(CxxVector::begin((&raw mut v2).bind_lvalue()))
        });
        object!(__end1, (RandomAccessIterator<*mut i32>), |__end1| (__end1)
            .write(CxxVector::end((&raw mut v2).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (&raw mut __begin1).bind_lvalue(),
            (&raw mut __end1).bind_lvalue_const(),
        ) {
            let mut p: *mut i32 =
                (*Indirection::indirection((&raw mut __begin1).bind_lvalue_const()).as_ptr());
            (*p) += 5;
        }
    }
    {
        object!(__begin1, (RandomAccessIterator<*mut i32>), |__begin1| {
            (__begin1).write(CxxVector::begin((&raw mut v2).bind_lvalue()))
        });
        object!(__end1, (RandomAccessIterator<*mut i32>), |__end1| (__end1)
            .write(CxxVector::end((&raw mut v2).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (&raw mut __begin1).bind_lvalue(),
            (&raw mut __end1).bind_lvalue_const(),
        ) {
            let p: *mut i32 =
                (*Indirection::indirection((&raw mut __begin1).bind_lvalue_const()).as_ptr());
            sum += (*p);
        }
    }
    {
        object!(__begin1, (RandomAccessIterator<*mut i32>), |__begin1| {
            (__begin1).write(CxxVector::begin((&raw mut v2).bind_lvalue()))
        });
        object!(__end1, (RandomAccessIterator<*mut i32>), |__end1| (__end1)
            .write(CxxVector::end((&raw mut v2).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (&raw mut __begin1).bind_lvalue(),
            (&raw mut __end1).bind_lvalue_const(),
        ) {
            let mut p: *mut i32 =
                (*Indirection::indirection((&raw mut __begin1).bind_lvalue_const()).as_ptr());
            (*p) += 5;
        }
    }
    {
        object!(__begin1, (RandomAccessIterator<*mut i32>), |__begin1| {
            (__begin1).write(CxxVector::begin((&raw mut v2).bind_lvalue()))
        });
        object!(__end1, (RandomAccessIterator<*mut i32>), |__end1| (__end1)
            .write(CxxVector::end((&raw mut v2).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (&raw mut __begin1).bind_lvalue(),
            (&raw mut __end1).bind_lvalue_const(),
        ) {
            let mut p: *const i32 =
                (*Indirection::indirection((&raw mut __begin1).bind_lvalue_const()).as_ptr())
                    .cast_const();
            sum += (*p);
        }
    }
    assert!(((sum) == (168)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
