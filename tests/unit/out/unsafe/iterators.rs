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
    let mut x: Vec<libc::c_char> = std::slice::from_raw_parts(
        c"hello".as_ptr(),
        (0..)
            .take_while(|&i| *c"hello".as_ptr().add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_x = std::mem::DropGuard::new(&raw mut x, |__p| unsafe { Destructible::destroy(__p) });
    {
        'loop_: for __begin1 in Iterator::new(
            RandomAccessIterator::Vec(x.as_mut_ptr()),
            RandomAccessIterator::Vec(x.as_mut_ptr().add(x.len() - 1)),
        ) {
            let c: *mut libc::c_char =
                &mut (*Indirection::indirection((__begin1).bind_lvalue_const()).as_ptr());
            (*c).prefix_inc();
        }
    }
    {
        'loop_: for __begin1 in Iterator::new(
            RandomAccessIterator::Vec(x.as_mut_ptr()),
            RandomAccessIterator::Vec(x.as_mut_ptr().add(x.len() - 1)),
        ) {
            let c: *mut libc::c_char =
                &mut (*Indirection::indirection((__begin1).bind_lvalue_const()).as_ptr());
            libc::printf(c"%c\n".as_ptr() as *const libc::c_char, ((*c) as i32));
        }
    }
    {
        'loop_: for __begin1 in Iterator::new(
            RandomAccessIterator::Vec(x.as_mut_ptr()),
            RandomAccessIterator::Vec(x.as_mut_ptr().add(x.len() - 1)),
        ) {
            let mut c: libc::c_char =
                (*Indirection::indirection((__begin1).bind_lvalue_const()).as_ptr());
            libc::printf(c"%c\n".as_ptr() as *const libc::c_char, (c as i32));
        }
    }
    object!(v, CxxVector<*mut i32>, |v| {
        DefaultConstructible::default_constructor((v))
    });
    {
        temporary!(__tmp_0: *mut i32  = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (&mut v).bind_lvalue(),
            (temporary!(__tmp_0 = (Box::leak(Box::new(2)) as *mut i32))).bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_1: *mut i32  = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (&mut v).bind_lvalue(),
            (temporary!(__tmp_1 = (Box::leak(Box::new(3)) as *mut i32))).bind_rvalue(),
        )
    };
    {
        'loop_: for __begin1 in Iterator::new(
            CxxVector::begin((&mut v).bind_lvalue()),
            CxxVector::end((&mut v).bind_lvalue()),
        ) {
            let mut p: *mut i32 =
                (*Indirection::indirection((__begin1).bind_lvalue_const()).as_ptr());
            libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (*p));
        }
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
