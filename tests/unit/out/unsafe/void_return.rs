#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn f1_0(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    {
        let __first = (first).bind_parameter_object().as_ptr();
        let __last = (last).bind_parameter_object().as_ptr();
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
            } else if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
            {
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
    };
    return;
}
pub unsafe fn f1_1(mut first: *mut i32, mut last: *mut i32) {
    {
        let mut __tmp_0: *mut i32;
        let mut __tmp_1: *mut i32;
        {
            let __first = ({
                __tmp_0 = first;
                &mut __tmp_0
            })
            .bind_parameter_object()
            .as_ptr();
            let __last = ({
                __tmp_1 = last;
                &mut __tmp_1
            })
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
        };
        return;
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, CxxVector<i32>, |v| {
        let mut __tmp_2: CxxInitializerList<i32>;
        Constructor::constructor(
            (v),
            (({
                __tmp_2 = CxxInitializerList::new([1, 3, 0, 2, 8, 7]);
                &mut __tmp_2
            })
            .bind_parameter_object(),),
        )
    });
    ({
        let mut _first: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
        (&raw mut _first).write(CxxVector::begin((&mut v).bind_lvalue()));
        let mut _last: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
        (&raw mut _last).write(CxxVector::end((&mut v).bind_lvalue()));
        f1_0(
            ParameterObject::bind(&mut _first),
            ParameterObject::bind(&mut _last),
        )
    });
    let mut a: [i32; 3] = [1, 2, 3];
    ({
        let _first: *mut i32 = a.as_mut_ptr();
        let _last: *mut i32 = a.as_mut_ptr().offset((2) as isize);
        f1_1(_first, _last)
    });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
