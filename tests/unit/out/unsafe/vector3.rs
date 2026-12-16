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
    object!(v, (CxxVector<CxxVector<i32>>), |v| {
        DefaultConstructible::default_constructor((v))
    });
    CxxVector::resize((&raw mut v).bind_lvalue(), 2_usize);
    CxxVector::resize(
        (&mut *CxxVector::element((&raw mut v).bind_lvalue(), 0_usize)).bind_lvalue(),
        2_usize,
    );
    CxxVector::resize(
        (&mut *CxxVector::element((&raw mut v).bind_lvalue(), 1_usize)).bind_lvalue(),
        1_usize,
    );
    (*CxxVector::element(
        (&mut *CxxVector::element((&raw mut v).bind_lvalue(), 0_usize)).bind_lvalue(),
        0_usize,
    )) = 1;
    (*CxxVector::element(
        (&mut *CxxVector::element((&raw mut v).bind_lvalue(), 0_usize)).bind_lvalue(),
        1_usize,
    )) = 5;
    (*CxxVector::element(
        (&mut *CxxVector::element((&raw mut v).bind_lvalue(), 1_usize)).bind_lvalue(),
        0_usize,
    )) = 6;
    {
        object!(
            __begin1,
            (RandomAccessIterator<CxxVector<i32>>),
            |__begin1| (__begin1).write(CxxVector::begin((&raw mut v).bind_lvalue()))
        );
        object!(__end1, (RandomAccessIterator<CxxVector<i32>>), |__end1| {
            (__end1).write(CxxVector::end((&raw mut v).bind_lvalue()))
        });
        'loop_: for _ in Iterator::new(
            (&raw mut __begin1).bind_lvalue(),
            (&raw mut __end1).bind_lvalue_const(),
        ) {
            let v2: *mut CxxVector<i32> =
                &raw mut (*Indirection::indirection((&raw mut __begin1).bind_lvalue_const())
                    .as_ptr());
            {
                object!(__begin2, (RandomAccessIterator<i32>), |__begin2| (__begin2)
                    .write(CxxVector::begin((v2).bind_lvalue())));
                object!(__end2, (RandomAccessIterator<i32>), |__end2| (__end2)
                    .write(CxxVector::end((v2).bind_lvalue())));
                'loop_: for _ in Iterator::new(
                    (&raw mut __begin2).bind_lvalue(),
                    (&raw mut __end2).bind_lvalue_const(),
                ) {
                    let i: *mut i32 = &raw mut (*Indirection::indirection(
                        (&raw mut __begin2).bind_lvalue_const(),
                    )
                    .as_ptr());
                    (*i).prefix_inc();
                }
            }
        }
    }
    {
        object!(
            __begin1,
            (RandomAccessIterator<CxxVector<i32>>),
            |__begin1| (__begin1).write(CxxVector::begin((&raw mut v).bind_lvalue()))
        );
        object!(__end1, (RandomAccessIterator<CxxVector<i32>>), |__end1| {
            (__end1).write(CxxVector::end((&raw mut v).bind_lvalue()))
        });
        'loop_: for _ in Iterator::new(
            (&raw mut __begin1).bind_lvalue(),
            (&raw mut __end1).bind_lvalue_const(),
        ) {
            let v2: *mut CxxVector<i32> =
                &raw mut (*Indirection::indirection((&raw mut __begin1).bind_lvalue_const())
                    .as_ptr());
            {
                object!(__begin2, (RandomAccessIterator<i32>), |__begin2| (__begin2)
                    .write(CxxVector::begin((v2).bind_lvalue())));
                object!(__end2, (RandomAccessIterator<i32>), |__end2| (__end2)
                    .write(CxxVector::end((v2).bind_lvalue())));
                'loop_: for _ in Iterator::new(
                    (&raw mut __begin2).bind_lvalue(),
                    (&raw mut __end2).bind_lvalue_const(),
                ) {
                    let mut i: i32 =
                        (*Indirection::indirection((&raw mut __begin2).bind_lvalue_const())
                            .as_ptr());
                    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, ((i) + (3)));
                }
            }
        }
    }
    {
        object!(
            __begin1,
            (RandomAccessIterator<CxxVector<i32>>),
            |__begin1| (__begin1).write(CxxVector::begin((&raw mut v).bind_lvalue()))
        );
        object!(__end1, (RandomAccessIterator<CxxVector<i32>>), |__end1| {
            (__end1).write(CxxVector::end((&raw mut v).bind_lvalue()))
        });
        'loop_: for _ in Iterator::new(
            (&raw mut __begin1).bind_lvalue(),
            (&raw mut __end1).bind_lvalue_const(),
        ) {
            object!(v2, (CxxVector<i32>), |v2| {
                CopyConstructible::copy_constructor(
                    (v2),
                    (Indirection::indirection((&raw mut __begin1).bind_lvalue_const()).as_ptr())
                        .bind_lvalue_const(),
                )
            });
            {
                object!(__begin2, (RandomAccessIterator<i32>), |__begin2| (__begin2)
                    .write(CxxVector::begin((&raw mut v2).bind_lvalue())));
                object!(__end2, (RandomAccessIterator<i32>), |__end2| (__end2)
                    .write(CxxVector::end((&raw mut v2).bind_lvalue())));
                'loop_: for _ in Iterator::new(
                    (&raw mut __begin2).bind_lvalue(),
                    (&raw mut __end2).bind_lvalue_const(),
                ) {
                    let mut i: i32 =
                        (*Indirection::indirection((&raw mut __begin2).bind_lvalue_const())
                            .as_ptr());
                    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (i));
                }
            }
        }
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
