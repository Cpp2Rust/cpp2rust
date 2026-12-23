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
    object!(v, (CxxVector<i32>), |v| Constructor::construct((v), ()));
    CxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut (1)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut (2)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut (3)).bind_rvalue());
    let mut square: i32 = 0;
    {
        let mut __begin1: RandomAccessIterator<i32> = CxxVector::begin((&mut v).bind_lvalue());
        let mut __end1: RandomAccessIterator<i32> = CxxVector::end((&mut v).bind_lvalue());
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut e1: i32 = (*((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut i32));
            {
                let mut __begin2: RandomAccessIterator<i32> =
                    CxxVector::begin((&mut v).bind_lvalue());
                let mut __end2: RandomAccessIterator<i32> = CxxVector::end((&mut v).bind_lvalue());
                'loop_: for _ in Iterator::new(
                    (&mut __begin2).bind_lvalue(),
                    (&mut __end2).bind_lvalue_const(),
                ) {
                    let mut e2: i32 =
                        (*((Indirection::indirection((&mut __begin2).bind_lvalue_const())).as_ptr()
                            as *mut i32));
                    square += ((e1) * (e2));
                }
            }
        }
    }
    {
        let mut __begin1: RandomAccessIterator<i32> = CxxVector::begin((&mut v).bind_lvalue());
        let mut __end1: RandomAccessIterator<i32> = CxxVector::end((&mut v).bind_lvalue());
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let e1: *mut i32 =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut i32));
            {
                let mut __begin2: RandomAccessIterator<i32> =
                    CxxVector::begin((&mut v).bind_lvalue());
                let mut __end2: RandomAccessIterator<i32> = CxxVector::end((&mut v).bind_lvalue());
                'loop_: for _ in Iterator::new(
                    (&mut __begin2).bind_lvalue(),
                    (&mut __end2).bind_lvalue_const(),
                ) {
                    let e2: *const i32 = &(*((Indirection::indirection(
                        (&mut __begin2).bind_lvalue_const(),
                    ))
                    .as_ptr() as *mut i32));
                    square += ((*e1) * (*e2));
                }
            }
        }
    }
    {
        let mut __begin1: RandomAccessIterator<i32> = CxxVector::begin((&mut v).bind_lvalue());
        let mut __end1: RandomAccessIterator<i32> = CxxVector::end((&mut v).bind_lvalue());
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let e1: *const i32 = &(*((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut i32));
            {
                let mut __begin2: RandomAccessIterator<i32> =
                    CxxVector::begin((&mut v).bind_lvalue());
                let mut __end2: RandomAccessIterator<i32> = CxxVector::end((&mut v).bind_lvalue());
                'loop_: for _ in Iterator::new(
                    (&mut __begin2).bind_lvalue(),
                    (&mut __end2).bind_lvalue_const(),
                ) {
                    let e2: *mut i32 =
                        &mut (*((Indirection::indirection((&mut __begin2).bind_lvalue_const()))
                            .as_ptr() as *mut i32));
                    square += ((*e1) * (*e2));
                }
            }
        }
    }
    {
        let mut __begin1: RandomAccessIterator<i32> = CxxVector::begin((&mut v).bind_lvalue());
        let mut __end1: RandomAccessIterator<i32> = CxxVector::end((&mut v).bind_lvalue());
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let e1: *mut i32 =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut i32));
            {
                let mut __begin2: RandomAccessIterator<i32> =
                    CxxVector::begin((&mut v).bind_lvalue());
                let mut __end2: RandomAccessIterator<i32> = CxxVector::end((&mut v).bind_lvalue());
                'loop_: for _ in Iterator::new(
                    (&mut __begin2).bind_lvalue(),
                    (&mut __end2).bind_lvalue_const(),
                ) {
                    let e2: *mut i32 =
                        &mut (*((Indirection::indirection((&mut __begin2).bind_lvalue_const()))
                            .as_ptr() as *mut i32));
                    square += ((*e1) * (*e2));
                }
            }
        }
    }
    object!(m, (CxxVector<CxxVector<i32>>), |m| Constructor::construct(
        (m),
        ()
    ));
    object!(v1, (CxxVector<i32>), |v1| Constructor::construct((v1), ()));
    CxxVector::push_back_rvalue((&mut m).bind_lvalue(), (&mut v1).bind_rvalue());
    object!(v2, (CxxVector<i32>), |v2| Constructor::construct((v2), ()));
    CxxVector::push_back_rvalue((&mut m).bind_lvalue(), (&mut v2).bind_rvalue());
    object!(v3, (CxxVector<i32>), |v3| Constructor::construct((v3), ()));
    CxxVector::push_back_rvalue((&mut m).bind_lvalue(), (&mut v3).bind_rvalue());
    {
        let mut __begin1: RandomAccessIterator<CxxVector<i32>> =
            CxxVector::begin((&mut m).bind_lvalue());
        let mut __end1: RandomAccessIterator<CxxVector<i32>> =
            CxxVector::end((&mut m).bind_lvalue());
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let row: *mut CxxVector<i32> =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut CxxVector<i32>));
            {
                let mut __begin2: RandomAccessIterator<i32> = CxxVector::begin((row).bind_lvalue());
                let mut __end2: RandomAccessIterator<i32> = CxxVector::end((row).bind_lvalue());
                'loop_: for _ in Iterator::new(
                    (&mut __begin2).bind_lvalue(),
                    (&mut __end2).bind_lvalue_const(),
                ) {
                    let col: *mut i32 =
                        &mut (*((Indirection::indirection((&mut __begin2).bind_lvalue_const()))
                            .as_ptr() as *mut i32));
                    square += (*col);
                }
            }
        }
    }
    assert!(((square) == (144)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
