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
    object!(v1, UnsafeCxxVector<bool>, |v1| Constructor::constructor(
        (v1),
        ((&mut { UnsafeCxxInitializerList::new([true,]) }).bind_parameter_object(),)
    ));
    let mut r1: *mut bool = UnsafeCxxVector::element((&mut v1).bind_lvalue(), 0_usize);
    assert!((*UnsafeCxxVector::element((&mut v1).bind_lvalue(), 0_usize)) && (*r1));
    {
        *r1 = false;
        r1
    };
    assert!(!(*UnsafeCxxVector::element((&mut v1).bind_lvalue(), 0_usize)));
    let mut it: UnsafeRandomAccessIterator<bool> = UnsafeCxxVector::begin((&mut v1).bind_lvalue());
    let mut r2: *mut bool = Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr();
    {
        *r2 = true;
        r2
    };
    assert!(*UnsafeCxxVector::element((&mut v1).bind_lvalue(), 0_usize));
    match ((&mut { UnsafeCxxVector::element((&mut v1).bind_lvalue(), 0_usize) } as *mut *mut bool),)
    {
        (__tmp_0,) => {
            *(*__tmp_0) = false;
            (*__tmp_0)
        }
    };
    assert!(!(*UnsafeCxxVector::element((&mut v1).bind_lvalue(), 0_usize)));
    {
        object!(v, UnsafeCxxVector<bool>, |v| Constructor::constructor(
            (v),
            (
                (&mut { UnsafeCxxInitializerList::new([false, false, false,]) })
                    .bind_parameter_object(),
            )
        ));
        let mut i: i32 = 0;
        let mut b: bool = *match ((&mut {
            UnsafeCxxVector::element(
                (&mut v).bind_lvalue(),
                ({
                    let mut __v: i32 = ZeroInitialization::zero_init();
                    PostfixIncrement::postfix_increment(&raw mut __v, (&mut i).bind_lvalue());
                    __v
                } as usize),
            )
        } as *mut *mut bool),)
        {
            (__tmp_1,) => {
                *(*__tmp_1) = true;
                (*__tmp_1)
            }
        };
        assert!((b) && ((i) == (1)));
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
