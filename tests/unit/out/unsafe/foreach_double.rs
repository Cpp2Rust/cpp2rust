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
    object!(v, (CxxVector<i32>), |v| {
        DefaultConstructible::default_constructor((v))
    });
    CxxVector::push_back_rvalue((&raw mut v).bind_lvalue(), (&mut (1)).bind_rvalue());
    CxxVector::push_back_rvalue((&raw mut v).bind_lvalue(), (&mut (2)).bind_rvalue());
    CxxVector::push_back_rvalue((&raw mut v).bind_lvalue(), (&mut (3)).bind_rvalue());
    let mut square: i32 = 0;
    {
        object!(__begin1, (RandomAccessIterator<i32>), |__begin1| (__begin1)
            .write(CxxVector::begin((&raw mut v).bind_lvalue())));
        object!(__end1, (RandomAccessIterator<i32>), |__end1| (__end1)
            .write(CxxVector::end((&raw mut v).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (&raw mut __begin1).bind_lvalue(),
            (&raw mut __end1).bind_lvalue_const(),
        ) {
            let mut e1: i32 =
                (*Indirection::indirection((&raw mut __begin1).bind_lvalue_const()).as_ptr());
            {
                object!(__begin2, (RandomAccessIterator<i32>), |__begin2| (__begin2)
                    .write(CxxVector::begin((&raw mut v).bind_lvalue())));
                object!(__end2, (RandomAccessIterator<i32>), |__end2| (__end2)
                    .write(CxxVector::end((&raw mut v).bind_lvalue())));
                'loop_: for _ in Iterator::new(
                    (&raw mut __begin2).bind_lvalue(),
                    (&raw mut __end2).bind_lvalue_const(),
                ) {
                    let mut e2: i32 =
                        (*Indirection::indirection((&raw mut __begin2).bind_lvalue_const())
                            .as_ptr());
                    square += ((e1) * (e2));
                }
            }
        }
    }
    {
        object!(__begin1, (RandomAccessIterator<i32>), |__begin1| (__begin1)
            .write(CxxVector::begin((&raw mut v).bind_lvalue())));
        object!(__end1, (RandomAccessIterator<i32>), |__end1| (__end1)
            .write(CxxVector::end((&raw mut v).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (&raw mut __begin1).bind_lvalue(),
            (&raw mut __end1).bind_lvalue_const(),
        ) {
            let e1: *mut i32 =
                &raw mut (*Indirection::indirection((&raw mut __begin1).bind_lvalue_const())
                    .as_ptr());
            {
                object!(__begin2, (RandomAccessIterator<i32>), |__begin2| (__begin2)
                    .write(CxxVector::begin((&raw mut v).bind_lvalue())));
                object!(__end2, (RandomAccessIterator<i32>), |__end2| (__end2)
                    .write(CxxVector::end((&raw mut v).bind_lvalue())));
                'loop_: for _ in Iterator::new(
                    (&raw mut __begin2).bind_lvalue(),
                    (&raw mut __end2).bind_lvalue_const(),
                ) {
                    let e2: *const i32 = &raw const (*Indirection::indirection(
                        (&raw mut __begin2).bind_lvalue_const(),
                    )
                    .as_ptr());
                    square += ((*e1) * (*e2));
                }
            }
        }
    }
    {
        object!(__begin1, (RandomAccessIterator<i32>), |__begin1| (__begin1)
            .write(CxxVector::begin((&raw mut v).bind_lvalue())));
        object!(__end1, (RandomAccessIterator<i32>), |__end1| (__end1)
            .write(CxxVector::end((&raw mut v).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (&raw mut __begin1).bind_lvalue(),
            (&raw mut __end1).bind_lvalue_const(),
        ) {
            let e1: *const i32 =
                &raw const (*Indirection::indirection((&raw mut __begin1).bind_lvalue_const())
                    .as_ptr());
            {
                object!(__begin2, (RandomAccessIterator<i32>), |__begin2| (__begin2)
                    .write(CxxVector::begin((&raw mut v).bind_lvalue())));
                object!(__end2, (RandomAccessIterator<i32>), |__end2| (__end2)
                    .write(CxxVector::end((&raw mut v).bind_lvalue())));
                'loop_: for _ in Iterator::new(
                    (&raw mut __begin2).bind_lvalue(),
                    (&raw mut __end2).bind_lvalue_const(),
                ) {
                    let e2: *mut i32 = &raw mut (*Indirection::indirection(
                        (&raw mut __begin2).bind_lvalue_const(),
                    )
                    .as_ptr());
                    square += ((*e1) * (*e2));
                }
            }
        }
    }
    {
        object!(__begin1, (RandomAccessIterator<i32>), |__begin1| (__begin1)
            .write(CxxVector::begin((&raw mut v).bind_lvalue())));
        object!(__end1, (RandomAccessIterator<i32>), |__end1| (__end1)
            .write(CxxVector::end((&raw mut v).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (&raw mut __begin1).bind_lvalue(),
            (&raw mut __end1).bind_lvalue_const(),
        ) {
            let e1: *mut i32 =
                &raw mut (*Indirection::indirection((&raw mut __begin1).bind_lvalue_const())
                    .as_ptr());
            {
                object!(__begin2, (RandomAccessIterator<i32>), |__begin2| (__begin2)
                    .write(CxxVector::begin((&raw mut v).bind_lvalue())));
                object!(__end2, (RandomAccessIterator<i32>), |__end2| (__end2)
                    .write(CxxVector::end((&raw mut v).bind_lvalue())));
                'loop_: for _ in Iterator::new(
                    (&raw mut __begin2).bind_lvalue(),
                    (&raw mut __end2).bind_lvalue_const(),
                ) {
                    let e2: *mut i32 = &raw mut (*Indirection::indirection(
                        (&raw mut __begin2).bind_lvalue_const(),
                    )
                    .as_ptr());
                    square += ((*e1) * (*e2));
                }
            }
        }
    }
    object!(m, (CxxVector<CxxVector<i32>>), |m| {
        DefaultConstructible::default_constructor((m))
    });
    object!(v1, (CxxVector<i32>), |v1| {
        DefaultConstructible::default_constructor((v1))
    });
    CxxVector::push_back_rvalue((&raw mut m).bind_lvalue(), (&raw mut v1).bind_rvalue());
    object!(v2, (CxxVector<i32>), |v2| {
        DefaultConstructible::default_constructor((v2))
    });
    CxxVector::push_back_rvalue((&raw mut m).bind_lvalue(), (&raw mut v2).bind_rvalue());
    object!(v3, (CxxVector<i32>), |v3| {
        DefaultConstructible::default_constructor((v3))
    });
    CxxVector::push_back_rvalue((&raw mut m).bind_lvalue(), (&raw mut v3).bind_rvalue());
    {
        object!(
            __begin1,
            (RandomAccessIterator<CxxVector<i32>>),
            |__begin1| (__begin1).write(CxxVector::begin((&raw mut m).bind_lvalue()))
        );
        object!(__end1, (RandomAccessIterator<CxxVector<i32>>), |__end1| {
            (__end1).write(CxxVector::end((&raw mut m).bind_lvalue()))
        });
        'loop_: for _ in Iterator::new(
            (&raw mut __begin1).bind_lvalue(),
            (&raw mut __end1).bind_lvalue_const(),
        ) {
            let row: *mut CxxVector<i32> =
                &raw mut (*Indirection::indirection((&raw mut __begin1).bind_lvalue_const())
                    .as_ptr());
            {
                object!(__begin2, (RandomAccessIterator<i32>), |__begin2| (__begin2)
                    .write(CxxVector::begin((row).bind_lvalue())));
                object!(__end2, (RandomAccessIterator<i32>), |__end2| (__end2)
                    .write(CxxVector::end((row).bind_lvalue())));
                'loop_: for _ in Iterator::new(
                    (&raw mut __begin2).bind_lvalue(),
                    (&raw mut __end2).bind_lvalue_const(),
                ) {
                    let col: *mut i32 = &raw mut (*Indirection::indirection(
                        (&raw mut __begin2).bind_lvalue_const(),
                    )
                    .as_ptr());
                    square += (*col);
                }
            }
        }
    }
    assert!(((square) == (144)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
