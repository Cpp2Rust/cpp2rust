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
    object!(v1, (CxxVector<bool>), |v1| Constructor::constructor(
        (v1),
        (
            (&mut (CxxInitializerList::new((&mut ([true,]) as *const bool), 1)))
                .bind_parameter_object(),
        )
    ));
    let mut r1: *mut bool = CxxVector::element((&mut v1).bind_lvalue(), 0_usize);
    assert!((*CxxVector::element((&mut v1).bind_lvalue(), 0_usize)) && (*r1));
    {
        *r1 = false;
        r1
    };
    assert!(!(*CxxVector::element((&mut v1).bind_lvalue(), 0_usize)));
    object!(it, (RandomAccessIterator<bool>), |it| (it)
        .write(CxxVector::begin((&mut v1).bind_lvalue())));
    let mut r2: *mut bool = {
        let mut __r: <RandomAccessIterator<bool> as Indirection>::IndirectionResult =
            ZeroInitialization::zero_init();
        Indirection::indirection(&raw mut __r, (&mut it).bind_lvalue_const());
        __r
    };
    {
        *r2 = true;
        r2
    };
    assert!(*CxxVector::element((&mut v1).bind_lvalue(), 0_usize));
    {
        temporary!(__tmp_1: *mut bool = ZeroInitialization::zero_init());
        match (
            (temporary!(__tmp_1 = CxxVector::element((&mut v1).bind_lvalue(), 0_usize))
                as *mut *mut bool),
        ) {
            (__tmp_0,) => {
                *(*__tmp_0) = false;
                (*__tmp_0)
            }
        }
    };
    assert!(!(*CxxVector::element((&mut v1).bind_lvalue(), 0_usize)));
    {
        object!(v, (CxxVector<bool>), |v| Constructor::constructor(
            (v),
            (
                (&mut (CxxInitializerList::new((&mut ([false, false, false,]) as *const bool), 3)))
                    .bind_parameter_object(),
            )
        ));
        let mut i: i32 = 0;
        let mut b: bool = *match ((&mut (CxxVector::element(
            (&mut v).bind_lvalue(),
            (i.postfix_inc() as usize),
        )) as *mut *mut bool),)
        {
            (__tmp_2,) => {
                *(*__tmp_2) = true;
                (*__tmp_2)
            }
        };
        assert!((b) && ((i) == (1)));
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
