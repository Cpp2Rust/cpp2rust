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
    let mut m: Map<i32, (i32, f64)> = Map::new();
    let _dtor_m = std::mem::DropGuard::new(&raw mut m, |__p| unsafe { Destructible::destroy(__p) });
    {
        let mut i: i32 = 0;
        let mut k: i32 = 100;
        'loop_: while ((i) < (100)) {
            'for_body: {
                (*m.subscript(&i, || 0_f64)) = ((k as f64) / (2_f64));
            }
            {
                i.prefix_inc();
                k.prefix_dec()
            };
        }
    }
    let mut sum: f64 = 0_f64;
    {
        'loop_: for __begin1 in Iterator::new(
            {
                let mut __v: BidirectionalIterator<(i32, f64)> = ZeroInitialization::zero_init();
                (&raw mut __v).write(m.begin());
                __v
            },
            {
                let mut __v: BidirectionalIterator<(i32, f64)> = ZeroInitialization::zero_init();
                (&raw mut __v).write(m.end());
                __v
            },
        ) {
            let i: *const (i32, f64) =
                &(*Indirection::indirection((__begin1).bind_lvalue_const()).as_ptr());
            sum += (*i).1;
        }
    }
    {
        'loop_: for __begin1 in Iterator::new(
            {
                let mut __v: BidirectionalIterator<(i32, f64)> = ZeroInitialization::zero_init();
                (&raw mut __v).write(m.begin());
                __v
            },
            {
                let mut __v: BidirectionalIterator<(i32, f64)> = ZeroInitialization::zero_init();
                (&raw mut __v).write(m.end());
                __v
            },
        ) {
            object!(i, ((i32, f64)), |i| match ((Indirection::indirection(
                (__begin1).bind_lvalue_const()
            )
            .as_ptr() as *const (i32, f64)),)
            {
                (__tmp_0,) => {
                    {
                        CopyConstructible::copy_constructor(
                            &raw mut (*(i)).0,
                            (&raw const (*__tmp_0).0).bind_lvalue_const(),
                        );
                        CopyConstructible::copy_constructor(
                            &raw mut (*(i)).1,
                            (&raw const (*__tmp_0).1).bind_lvalue_const(),
                        );
                    }
                }
            });
            sum += ((i.0) as f64);
        }
    }
    assert!(((sum) == (7475_f64)));
    {
        'loop_: for __begin1 in Iterator::new(
            {
                let mut __v: BidirectionalIterator<(i32, f64)> = ZeroInitialization::zero_init();
                (&raw mut __v).write(m.begin());
                __v
            },
            {
                let mut __v: BidirectionalIterator<(i32, f64)> = ZeroInitialization::zero_init();
                (&raw mut __v).write(m.end());
                __v
            },
        ) {
            object!(i, ((i32, f64)), |i| match ((Indirection::indirection(
                (__begin1).bind_lvalue_const()
            )
            .as_ptr() as *const (i32, f64)),)
            {
                (__tmp_1,) => {
                    {
                        CopyConstructible::copy_constructor(
                            &raw mut (*(i)).0,
                            (&raw const (*__tmp_1).0).bind_lvalue_const(),
                        );
                        CopyConstructible::copy_constructor(
                            &raw mut (*(i)).1,
                            (&raw const (*__tmp_1).1).bind_lvalue_const(),
                        );
                    }
                }
            });
            i.1 = (-1_i32 as f64);
            assert!(((i.1) == (-1_i32 as f64)));
        }
    }
    {
        'loop_: for __begin1 in Iterator::new(
            {
                let mut __v: BidirectionalIterator<(i32, f64)> = ZeroInitialization::zero_init();
                (&raw mut __v).write(m.begin());
                __v
            },
            {
                let mut __v: BidirectionalIterator<(i32, f64)> = ZeroInitialization::zero_init();
                (&raw mut __v).write(m.end());
                __v
            },
        ) {
            let i: *const (i32, f64) =
                &(*Indirection::indirection((__begin1).bind_lvalue_const()).as_ptr());
            assert!((((*i).1) != (-1_i32 as f64)));
        }
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
