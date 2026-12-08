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
    object!(v, std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int____, |v| DefaultConstructible::default_constructor(v) );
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
    'loop_: for v2 in IterRange::new(
        UnsafeCxxVector::begin((&mut v).bind_lvalue()),
        UnsafeCxxVector::end((&mut v).bind_lvalue()),
    ) {
        let v2: *mut UnsafeCxxVector<i32> = &mut (*v2.iter_deref());
        'loop_: for i in IterRange::new(
            UnsafeCxxVector::begin((v2).bind_lvalue()),
            UnsafeCxxVector::end((v2).bind_lvalue()),
        ) {
            let i: *mut i32 = &mut (*i.iter_deref());
            (*i).prefix_inc();
        }
    }
    'loop_: for v2 in IterRange::new(
        UnsafeCxxVector::begin((&mut v).bind_lvalue()),
        UnsafeCxxVector::end((&mut v).bind_lvalue()),
    ) {
        let v2: *mut UnsafeCxxVector<i32> = &mut (*v2.iter_deref());
        'loop_: for i in IterRange::new(
            UnsafeCxxVector::begin((v2).bind_lvalue()),
            UnsafeCxxVector::end((v2).bind_lvalue()),
        ) {
            let mut i: i32 = (*i.iter_deref());
            libc::printf(c"%d\n".as_ptr() as *const libc::c_char, ((i) + (3)));
        }
    }
    'loop_: for v2 in IterRange::new(
        UnsafeCxxVector::begin((&mut v).bind_lvalue()),
        UnsafeCxxVector::end((&mut v).bind_lvalue()),
    ) {
        object!(v2, std_vector_int__std_allocator_int__, |v2| {
            CopyConstructible::copy_constructor(v2, (v2.iter_deref()).bind_lvalue_const())
        });
        'loop_: for i in IterRange::new(
            UnsafeCxxVector::begin((&mut v2).bind_lvalue()),
            UnsafeCxxVector::end((&mut v2).bind_lvalue()),
        ) {
            let mut i: i32 = (*i.iter_deref());
            libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (i));
        }
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
