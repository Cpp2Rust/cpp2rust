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
    CxxVector::push_back_rvalue((&mut v1).bind_lvalue(), (&mut (1)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut v1).bind_lvalue(), (&mut (2)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut v1).bind_lvalue(), (&mut (3)).bind_rvalue());
    let mut sum: i32 = 0;
    {
        'loop_: for __begin1 in Iterator::new(
            CxxVector::begin((&mut v1).bind_lvalue()),
            CxxVector::end((&mut v1).bind_lvalue()),
        ) {
            let mut x: i32 = (*(({
                let mut __r: <RandomAccessIterator<i32> as Indirection>::IndirectionResult =
                    ZeroInitialization::zero_init();
                Indirection::indirection(&raw mut __r, (__begin1).bind_lvalue_const());
                __r
            })
            .as_ptr() as *mut i32));
            sum += (*x.prefix_inc());
        }
    }
    {
        'loop_: for __begin1 in Iterator::new(
            CxxVector::begin((&mut v1).bind_lvalue()),
            CxxVector::end((&mut v1).bind_lvalue()),
        ) {
            let x: i32 = (*(({
                let mut __r: <RandomAccessIterator<i32> as Indirection>::IndirectionResult =
                    ZeroInitialization::zero_init();
                Indirection::indirection(&raw mut __r, (__begin1).bind_lvalue_const());
                __r
            })
            .as_ptr() as *mut i32));
            sum += x;
        }
    }
    {
        'loop_: for __begin1 in Iterator::new(
            CxxVector::begin((&mut v1).bind_lvalue()),
            CxxVector::end((&mut v1).bind_lvalue()),
        ) {
            let x: *mut i32 = &mut (*(({
                let mut __r: <RandomAccessIterator<i32> as Indirection>::IndirectionResult =
                    ZeroInitialization::zero_init();
                Indirection::indirection(&raw mut __r, (__begin1).bind_lvalue_const());
                __r
            })
            .as_ptr() as *mut i32));
            (*x) += 10;
        }
    }
    {
        'loop_: for __begin1 in Iterator::new(
            CxxVector::begin((&mut v1).bind_lvalue()),
            CxxVector::end((&mut v1).bind_lvalue()),
        ) {
            let x: *const i32 = &(*(({
                let mut __r: <RandomAccessIterator<i32> as Indirection>::IndirectionResult =
                    ZeroInitialization::zero_init();
                Indirection::indirection(&raw mut __r, (__begin1).bind_lvalue_const());
                __r
            })
            .as_ptr() as *mut i32));
            sum += (*x);
        }
    }
    object!(v2, (CxxVector<*mut i32>), |v2| {
        DefaultConstructible::default_constructor((v2))
    });
    CxxVector::push_back_rvalue(
        (&mut v2).bind_lvalue(),
        (&mut (&mut (*CxxVector::element((&mut v1).bind_lvalue(), 0_usize)) as *mut i32))
            .bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (&mut v2).bind_lvalue(),
        (&mut (&mut (*CxxVector::element((&mut v1).bind_lvalue(), 1_usize)) as *mut i32))
            .bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (&mut v2).bind_lvalue(),
        (&mut (&mut (*CxxVector::element((&mut v1).bind_lvalue(), 2_usize)) as *mut i32))
            .bind_rvalue(),
    );
    {
        'loop_: for __begin1 in Iterator::new(
            CxxVector::begin((&mut v2).bind_lvalue()),
            CxxVector::end((&mut v2).bind_lvalue()),
        ) {
            let mut p: *mut i32 = (*(({
                let mut __r: <RandomAccessIterator<*mut i32> as Indirection>::IndirectionResult =
                    ZeroInitialization::zero_init();
                Indirection::indirection(&raw mut __r, (__begin1).bind_lvalue_const());
                __r
            })
            .as_ptr() as *mut *mut i32));
            (*p) += 5;
        }
    }
    {
        'loop_: for __begin1 in Iterator::new(
            CxxVector::begin((&mut v2).bind_lvalue()),
            CxxVector::end((&mut v2).bind_lvalue()),
        ) {
            let p: *mut i32 = (*(({
                let mut __r: <RandomAccessIterator<*mut i32> as Indirection>::IndirectionResult =
                    ZeroInitialization::zero_init();
                Indirection::indirection(&raw mut __r, (__begin1).bind_lvalue_const());
                __r
            })
            .as_ptr() as *mut *mut i32));
            sum += (*p);
        }
    }
    {
        'loop_: for __begin1 in Iterator::new(
            CxxVector::begin((&mut v2).bind_lvalue()),
            CxxVector::end((&mut v2).bind_lvalue()),
        ) {
            let mut p: *mut i32 = (*(({
                let mut __r: <RandomAccessIterator<*mut i32> as Indirection>::IndirectionResult =
                    ZeroInitialization::zero_init();
                Indirection::indirection(&raw mut __r, (__begin1).bind_lvalue_const());
                __r
            })
            .as_ptr() as *mut *mut i32));
            (*p) += 5;
        }
    }
    {
        'loop_: for __begin1 in Iterator::new(
            CxxVector::begin((&mut v2).bind_lvalue()),
            CxxVector::end((&mut v2).bind_lvalue()),
        ) {
            let mut p: *const i32 = (*(({
                let mut __r: <RandomAccessIterator<*mut i32> as Indirection>::IndirectionResult =
                    ZeroInitialization::zero_init();
                Indirection::indirection(&raw mut __r, (__begin1).bind_lvalue_const());
                __r
            })
            .as_ptr() as *mut *mut i32))
                .cast_const();
            sum += (*p);
        }
    }
    assert!(((sum) == (168)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
