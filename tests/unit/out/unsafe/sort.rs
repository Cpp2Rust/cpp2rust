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
    CxxVector::push_back((&mut v).bind_lvalue(), (10));
    CxxVector::push_back((&mut v).bind_lvalue(), (1));
    CxxVector::push_back((&mut v).bind_lvalue(), (9));
    CxxVector::push_back((&mut v).bind_lvalue(), (2));
    CxxVector::push_back((&mut v).bind_lvalue(), (8));
    CxxVector::push_back((&mut v).bind_lvalue(), (3));
    CxxVector::push_back((&mut v).bind_lvalue(), (7));
    CxxVector::push_back((&mut v).bind_lvalue(), (4));
    CxxVector::push_back((&mut v).bind_lvalue(), (5));
    CxxVector::push_back((&mut v).bind_lvalue(), (6));
    {
        temporary!(__tmp_0: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_1: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_0 = (v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_1 = (v).end()))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut i32 {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const i32;
                let __b = __at(__y) as *const i32;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    std::cmp::Ordering::Less
                } else if LessThanComparable::is_less(
                    __b.bind_lvalue_const(),
                    __a.bind_lvalue_const(),
                ) {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
            let __values: Vec<_> = __order
                .iter()
                .map(|&__i| std::ptr::read(__at(__i)))
                .collect();
            for (__i, __v) in (0..__n).zip(__values) {
                std::ptr::write(__at(__i), __v);
            }
        }
    };
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < (((v).size()).wrapping_sub(1_usize))) {
            'for_body: {
                assert!(
                    ((*(v).element((i as usize)))
                        < (*(v).element((((i).wrapping_add(1_u32)) as usize))))
                );
            }
            i.prefix_inc();
        }
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
