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
    object!(v, CxxVector<CxxVector<i32>>, |v| {
        DefaultConstructible::default_constructor((v))
    });
    CxxVector::resize((&mut v).bind_lvalue(), 2_usize);
    CxxVector::resize(
        (&mut *CxxVector::element((&mut v).bind_lvalue(), 0_usize)).bind_lvalue(),
        2_usize,
    );
    CxxVector::resize(
        (&mut *CxxVector::element((&mut v).bind_lvalue(), 1_usize)).bind_lvalue(),
        1_usize,
    );
    (*CxxVector::element(
        (&mut *CxxVector::element((&mut v).bind_lvalue(), 0_usize)).bind_lvalue(),
        0_usize,
    )) = 1;
    (*CxxVector::element(
        (&mut *CxxVector::element((&mut v).bind_lvalue(), 0_usize)).bind_lvalue(),
        1_usize,
    )) = 5;
    (*CxxVector::element(
        (&mut *CxxVector::element((&mut v).bind_lvalue(), 1_usize)).bind_lvalue(),
        0_usize,
    )) = 6;
    {
        'loop_: for __begin1 in Iterator::new(
            {
                let mut __v: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init();
                (&raw mut __v).write(CxxVector::begin((&mut v).bind_lvalue()));
                __v
            },
            {
                let mut __v: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init();
                (&raw mut __v).write(CxxVector::end((&mut v).bind_lvalue()));
                __v
            },
        ) {
            let v2: *mut CxxVector<i32> =
                &mut (*Indirection::indirection((__begin1).bind_lvalue_const()).as_ptr());
            {
                'loop_: for __begin2 in Iterator::new(
                    {
                        let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                        (&raw mut __v).write(CxxVector::begin((v2).bind_lvalue()));
                        __v
                    },
                    {
                        let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                        (&raw mut __v).write(CxxVector::end((v2).bind_lvalue()));
                        __v
                    },
                ) {
                    let i: *mut i32 =
                        &mut (*Indirection::indirection((__begin2).bind_lvalue_const()).as_ptr());
                    (*i).prefix_inc();
                }
            }
        }
    }
    {
        'loop_: for __begin1 in Iterator::new(
            {
                let mut __v: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init();
                (&raw mut __v).write(CxxVector::begin((&mut v).bind_lvalue()));
                __v
            },
            {
                let mut __v: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init();
                (&raw mut __v).write(CxxVector::end((&mut v).bind_lvalue()));
                __v
            },
        ) {
            let v2: *mut CxxVector<i32> =
                &mut (*Indirection::indirection((__begin1).bind_lvalue_const()).as_ptr());
            {
                'loop_: for __begin2 in Iterator::new(
                    {
                        let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                        (&raw mut __v).write(CxxVector::begin((v2).bind_lvalue()));
                        __v
                    },
                    {
                        let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                        (&raw mut __v).write(CxxVector::end((v2).bind_lvalue()));
                        __v
                    },
                ) {
                    let mut i: i32 =
                        (*Indirection::indirection((__begin2).bind_lvalue_const()).as_ptr());
                    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, ((i) + (3)));
                }
            }
        }
    }
    {
        'loop_: for __begin1 in Iterator::new(
            {
                let mut __v: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init();
                (&raw mut __v).write(CxxVector::begin((&mut v).bind_lvalue()));
                __v
            },
            {
                let mut __v: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init();
                (&raw mut __v).write(CxxVector::end((&mut v).bind_lvalue()));
                __v
            },
        ) {
            object!(
                v2,
                CxxVector<i32>,
                |v2| CopyConstructible::copy_constructor(
                    (v2),
                    (Indirection::indirection((__begin1).bind_lvalue_const()).as_ptr())
                        .bind_lvalue_const()
                )
            );
            {
                'loop_: for __begin2 in Iterator::new(
                    {
                        let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                        (&raw mut __v).write(CxxVector::begin((&mut v2).bind_lvalue()));
                        __v
                    },
                    {
                        let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                        (&raw mut __v).write(CxxVector::end((&mut v2).bind_lvalue()));
                        __v
                    },
                ) {
                    let mut i: i32 =
                        (*Indirection::indirection((__begin2).bind_lvalue_const()).as_ptr());
                    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (i));
                }
            }
        }
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
