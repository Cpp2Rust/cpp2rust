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
    let _dtor_m = std::mem::DropGuard::new(&raw mut m, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    {
        let mut i: i32 = 0;
        let mut k: i32 = 100;
        'loop_: while ((i) < (100)) {
            'for_body: {
                (*(((m).subscript(&(i), || 0_f64)).as_ptr() as *mut f64)) = ((k as f64) / (2_f64));
            }
            {
                i.prefix_inc();
                k.prefix_dec()
            };
        }
    }
    let mut sum: f64 = 0_f64;
    {
        object!(__begin1, (BidirectionalIterator<(i32, f64)>), |__begin1| {
            (__begin1).write((m).begin())
        });
        object!(__end1, (BidirectionalIterator<(i32, f64)>), |__end1| {
            (__end1).write((m).end())
        });
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let i: *const (i32, f64) =
                &(*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut (i32, f64)));
            sum += (*(((&raw const (*(i as *const (i32, f64))).1).bind_lvalue_const()).as_ptr()
                as *const f64));
        }
    }
    {
        object!(__begin1, (BidirectionalIterator<(i32, f64)>), |__begin1| {
            (__begin1).write((m).begin())
        });
        object!(__end1, (BidirectionalIterator<(i32, f64)>), |__end1| {
            (__end1).write((m).end())
        });
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            object!(i, ((i32, f64)), |i| match ((((Indirection::indirection(
                (&mut __begin1).bind_lvalue_const()
            ))
            .as_ptr() as *mut (i32, f64))
                as *const (i32, f64)),)
            {
                (__tmp_0,) => {
                    {
                        Constructor::construct(
                            &raw mut (*(i)).0,
                            (
                                (&raw const (*(__tmp_0).bind_lvalue_const().as_const_ptr()).0)
                                    .bind_lvalue_const(),
                            ),
                        );
                        Constructor::construct(
                            &raw mut (*(i)).1,
                            (
                                (&raw const (*(__tmp_0).bind_lvalue_const().as_const_ptr()).1)
                                    .bind_lvalue_const(),
                            ),
                        );
                    }
                }
            });
            sum += ((*(((&raw const (*(&mut i as *const (i32, f64))).0).bind_lvalue_const())
                .as_ptr() as *const i32)) as f64);
        }
    }
    assert!(((sum) == (7475_f64)));
    {
        object!(__begin1, (BidirectionalIterator<(i32, f64)>), |__begin1| {
            (__begin1).write((m).begin())
        });
        object!(__end1, (BidirectionalIterator<(i32, f64)>), |__end1| {
            (__end1).write((m).end())
        });
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            object!(i, ((i32, f64)), |i| match ((((Indirection::indirection(
                (&mut __begin1).bind_lvalue_const()
            ))
            .as_ptr() as *mut (i32, f64))
                as *const (i32, f64)),)
            {
                (__tmp_1,) => {
                    {
                        Constructor::construct(
                            &raw mut (*(i)).0,
                            (
                                (&raw const (*(__tmp_1).bind_lvalue_const().as_const_ptr()).0)
                                    .bind_lvalue_const(),
                            ),
                        );
                        Constructor::construct(
                            &raw mut (*(i)).1,
                            (
                                (&raw const (*(__tmp_1).bind_lvalue_const().as_const_ptr()).1)
                                    .bind_lvalue_const(),
                            ),
                        );
                    }
                }
            });
            (*(((&raw const (*(&mut i as *const (i32, f64))).1).bind_lvalue_const()).as_ptr()
                as *mut f64)) = (-1_i32 as f64);
            assert!(
                ((*(((&raw const (*(&mut i as *const (i32, f64))).1).bind_lvalue_const()).as_ptr()
                    as *mut f64))
                    == (-1_i32 as f64))
            );
        }
    }
    {
        object!(__begin1, (BidirectionalIterator<(i32, f64)>), |__begin1| {
            (__begin1).write((m).begin())
        });
        object!(__end1, (BidirectionalIterator<(i32, f64)>), |__end1| {
            (__end1).write((m).end())
        });
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let i: *const (i32, f64) =
                &(*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut (i32, f64)));
            assert!(
                ((*(((&raw const (*(i as *const (i32, f64))).1).bind_lvalue_const()).as_ptr()
                    as *const f64))
                    != (-1_i32 as f64))
            );
        }
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
