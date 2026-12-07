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
    let mut v: UnsafeCxxVector<i32> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    UnsafeCxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut 10).bind_rvalue());
    UnsafeCxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut 1).bind_rvalue());
    UnsafeCxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut 9).bind_rvalue());
    UnsafeCxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut 2).bind_rvalue());
    UnsafeCxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut 8).bind_rvalue());
    UnsafeCxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut 3).bind_rvalue());
    UnsafeCxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut 7).bind_rvalue());
    UnsafeCxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut 4).bind_rvalue());
    UnsafeCxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut 5).bind_rvalue());
    UnsafeCxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut 6).bind_rvalue());
    {
        let mut __tmp_10 = { UnsafeCxxVector::begin((&mut v).bind_lvalue()) };
        object!(__distance, isize, |__this| Subtraction::subtraction(
            __this,
            (&UnsafeCxxVector::end((&mut v).bind_lvalue())).bind_lvalue_const(),
            (&__tmp_10).bind_lvalue_const()
        ));
        let __n: isize = move_constructed(&raw mut __distance);
        let __at = |__i: isize| -> *mut i32 {
            Subscripting::subscripting((&__tmp_10).bind_lvalue_const(), (&__i).bind_lvalue_const())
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
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize)
            < ((UnsafeCxxVector::size((&mut v).bind_lvalue_const())).wrapping_sub(1_usize)))
        {
            'for_body: {
                assert!(
                    ((*UnsafeCxxVector::element((&mut v).bind_lvalue(), (i as usize)))
                        < (*UnsafeCxxVector::element(
                            (&mut v).bind_lvalue(),
                            (((i).wrapping_add(1_u32)) as usize)
                        )))
                );
            }
            PrefixIncrement::prefix_increment((&mut i).bind_lvalue());
        }
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
