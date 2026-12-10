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
    CxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut (1)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut (2)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut (3)).bind_rvalue());
    let mut square: i32 = 0;
    {
        'loop_: for __begin1 in Iterator::new(
            {
                let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                (&raw mut __v).write(CxxVector::begin((&mut v).bind_lvalue()));
                __v
            },
            {
                let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                (&raw mut __v).write(CxxVector::end((&mut v).bind_lvalue()));
                __v
            },
        ) {
            let mut e1: i32 = (*Indirection::indirection((__begin1).bind_lvalue_const()).as_ptr());
            {
                'loop_: for __begin2 in Iterator::new(
                    {
                        let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                        (&raw mut __v).write(CxxVector::begin((&mut v).bind_lvalue()));
                        __v
                    },
                    {
                        let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                        (&raw mut __v).write(CxxVector::end((&mut v).bind_lvalue()));
                        __v
                    },
                ) {
                    let mut e2: i32 =
                        (*Indirection::indirection((__begin2).bind_lvalue_const()).as_ptr());
                    square += ((e1) * (e2));
                }
            }
        }
    }
    {
        'loop_: for __begin1 in Iterator::new(
            {
                let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                (&raw mut __v).write(CxxVector::begin((&mut v).bind_lvalue()));
                __v
            },
            {
                let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                (&raw mut __v).write(CxxVector::end((&mut v).bind_lvalue()));
                __v
            },
        ) {
            let e1: *mut i32 =
                &mut (*Indirection::indirection((__begin1).bind_lvalue_const()).as_ptr());
            {
                'loop_: for __begin2 in Iterator::new(
                    {
                        let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                        (&raw mut __v).write(CxxVector::begin((&mut v).bind_lvalue()));
                        __v
                    },
                    {
                        let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                        (&raw mut __v).write(CxxVector::end((&mut v).bind_lvalue()));
                        __v
                    },
                ) {
                    let e2: *const i32 =
                        &(*Indirection::indirection((__begin2).bind_lvalue_const()).as_ptr());
                    square += ((*e1) * (*e2));
                }
            }
        }
    }
    {
        'loop_: for __begin1 in Iterator::new(
            {
                let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                (&raw mut __v).write(CxxVector::begin((&mut v).bind_lvalue()));
                __v
            },
            {
                let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                (&raw mut __v).write(CxxVector::end((&mut v).bind_lvalue()));
                __v
            },
        ) {
            let e1: *const i32 =
                &(*Indirection::indirection((__begin1).bind_lvalue_const()).as_ptr());
            {
                'loop_: for __begin2 in Iterator::new(
                    {
                        let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                        (&raw mut __v).write(CxxVector::begin((&mut v).bind_lvalue()));
                        __v
                    },
                    {
                        let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                        (&raw mut __v).write(CxxVector::end((&mut v).bind_lvalue()));
                        __v
                    },
                ) {
                    let e2: *mut i32 =
                        &mut (*Indirection::indirection((__begin2).bind_lvalue_const()).as_ptr());
                    square += ((*e1) * (*e2));
                }
            }
        }
    }
    {
        'loop_: for __begin1 in Iterator::new(
            {
                let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                (&raw mut __v).write(CxxVector::begin((&mut v).bind_lvalue()));
                __v
            },
            {
                let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                (&raw mut __v).write(CxxVector::end((&mut v).bind_lvalue()));
                __v
            },
        ) {
            let e1: *mut i32 =
                &mut (*Indirection::indirection((__begin1).bind_lvalue_const()).as_ptr());
            {
                'loop_: for __begin2 in Iterator::new(
                    {
                        let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                        (&raw mut __v).write(CxxVector::begin((&mut v).bind_lvalue()));
                        __v
                    },
                    {
                        let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                        (&raw mut __v).write(CxxVector::end((&mut v).bind_lvalue()));
                        __v
                    },
                ) {
                    let e2: *mut i32 =
                        &mut (*Indirection::indirection((__begin2).bind_lvalue_const()).as_ptr());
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
    CxxVector::push_back_rvalue((&mut m).bind_lvalue(), (&mut v1).bind_rvalue());
    object!(v2, (CxxVector<i32>), |v2| {
        DefaultConstructible::default_constructor((v2))
    });
    CxxVector::push_back_rvalue((&mut m).bind_lvalue(), (&mut v2).bind_rvalue());
    object!(v3, (CxxVector<i32>), |v3| {
        DefaultConstructible::default_constructor((v3))
    });
    CxxVector::push_back_rvalue((&mut m).bind_lvalue(), (&mut v3).bind_rvalue());
    {
        'loop_: for __begin1 in Iterator::new(
            {
                let mut __v: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init();
                (&raw mut __v).write(CxxVector::begin((&mut m).bind_lvalue()));
                __v
            },
            {
                let mut __v: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init();
                (&raw mut __v).write(CxxVector::end((&mut m).bind_lvalue()));
                __v
            },
        ) {
            let row: *mut CxxVector<i32> =
                &mut (*Indirection::indirection((__begin1).bind_lvalue_const()).as_ptr());
            {
                'loop_: for __begin2 in Iterator::new(
                    {
                        let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                        (&raw mut __v).write(CxxVector::begin((row).bind_lvalue()));
                        __v
                    },
                    {
                        let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                        (&raw mut __v).write(CxxVector::end((row).bind_lvalue()));
                        __v
                    },
                ) {
                    let col: *mut i32 =
                        &mut (*Indirection::indirection((__begin2).bind_lvalue_const()).as_ptr());
                    square += (*col);
                }
            }
        }
    }
    assert!(((square) == (144)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
