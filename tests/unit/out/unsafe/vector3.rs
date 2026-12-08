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
    object!(v, UnsafeCxxVector<UnsafeCxxVector<i32>>, |v| {
        DefaultConstructible::default_constructor((v))
    });
    UnsafeCxxVector::resize((&mut v).bind_lvalue(), 2_usize);
    UnsafeCxxVector::resize(
        (&mut *UnsafeCxxVector::element((&mut v).bind_lvalue(), 0_usize)).bind_lvalue(),
        2_usize,
    );
    UnsafeCxxVector::resize(
        (&mut *UnsafeCxxVector::element((&mut v).bind_lvalue(), 1_usize)).bind_lvalue(),
        1_usize,
    );
    (*UnsafeCxxVector::element(
        (&mut *UnsafeCxxVector::element((&mut v).bind_lvalue(), 0_usize)).bind_lvalue(),
        0_usize,
    )) = 1;
    (*UnsafeCxxVector::element(
        (&mut *UnsafeCxxVector::element((&mut v).bind_lvalue(), 0_usize)).bind_lvalue(),
        1_usize,
    )) = 5;
    (*UnsafeCxxVector::element(
        (&mut *UnsafeCxxVector::element((&mut v).bind_lvalue(), 1_usize)).bind_lvalue(),
        0_usize,
    )) = 6;
    'loop_: for __begin1 in Iterator::new(
        UnsafeCxxVector::begin((&mut v).bind_lvalue()),
        UnsafeCxxVector::end((&mut v).bind_lvalue()),
    ) {
        let v2: *mut UnsafeCxxVector<i32> =
            &mut (*Indirection::indirection((__begin1).bind_lvalue_const()).as_ptr());
        'loop_: for __begin2 in Iterator::new(
            UnsafeCxxVector::begin((v2).bind_lvalue()),
            UnsafeCxxVector::end((v2).bind_lvalue()),
        ) {
            let i: *mut i32 =
                &mut (*Indirection::indirection((__begin2).bind_lvalue_const()).as_ptr());
            PrefixIncrement::prefix_increment((i).bind_lvalue());
        }
    }
    'loop_: for __begin1 in Iterator::new(
        UnsafeCxxVector::begin((&mut v).bind_lvalue()),
        UnsafeCxxVector::end((&mut v).bind_lvalue()),
    ) {
        let v2: *mut UnsafeCxxVector<i32> =
            &mut (*Indirection::indirection((__begin1).bind_lvalue_const()).as_ptr());
        'loop_: for __begin2 in Iterator::new(
            UnsafeCxxVector::begin((v2).bind_lvalue()),
            UnsafeCxxVector::end((v2).bind_lvalue()),
        ) {
            let mut i: i32 = (*Indirection::indirection((__begin2).bind_lvalue_const()).as_ptr());
            libc::printf(c"%d\n".as_ptr() as *const libc::c_char, ((i) + (3)));
        }
    }
    'loop_: for __begin1 in Iterator::new(
        UnsafeCxxVector::begin((&mut v).bind_lvalue()),
        UnsafeCxxVector::end((&mut v).bind_lvalue()),
    ) {
        object!(v2, UnsafeCxxVector<i32>, |v2| {
            CopyConstructible::copy_constructor(
                (v2),
                (Indirection::indirection((__begin1).bind_lvalue_const()).as_ptr())
                    .bind_lvalue_const(),
            )
        });
        'loop_: for __begin2 in Iterator::new(
            UnsafeCxxVector::begin((&mut v2).bind_lvalue()),
            UnsafeCxxVector::end((&mut v2).bind_lvalue()),
        ) {
            let mut i: i32 = (*Indirection::indirection((__begin2).bind_lvalue_const()).as_ptr());
            libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (i));
        }
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
