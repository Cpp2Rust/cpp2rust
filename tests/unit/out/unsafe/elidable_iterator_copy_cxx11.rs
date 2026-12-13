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
    CxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut (4)).bind_rvalue());
    CxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut (7)).bind_rvalue());
    object!(it, (RandomAccessIterator<i32>), |it| {
        temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_2: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        match ((temporary!(__tmp_1 = 7) as *const i32),) {
            (__tmp_0,) => {
                let __it = (temporary!(
                    __tmp_2,
                    (&raw mut __tmp_2).write(CxxVector::begin((&mut v).bind_lvalue()))
                ))
                .bind_parameter_object()
                .as_ptr();
                let __last = (temporary!(
                    __tmp_3,
                    (&raw mut __tmp_3).write(CxxVector::end((&mut v).bind_lvalue()))
                ))
                .bind_parameter_object()
                .as_ptr();
                while NotEqualComparable::is_not_equal(
                    __it.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) && !<i32 as Cpp17EqualityComparable<_, _>>::is_equal(
                    {
                        let mut __r: <RandomAccessIterator<i32> as Indirection>::IndirectionResult =
                            ZeroInitialization::zero_init();
                        Indirection::indirection(&raw mut __r, __it.bind_lvalue_const());
                        __r
                    },
                    (&(*__tmp_0)).bind_lvalue_const(),
                ) {
                    let mut __r: <RandomAccessIterator<i32>  as PrefixIncrement>::PrefixIncrementResult = ZeroInitialization::zero_init();
                    PrefixIncrement::prefix_increment(&raw mut __r, __it.bind_lvalue());
                }
                MoveConstructible::move_constructor((it), __it.bind_rvalue());
            }
        }
    });
    {
        temporary!(__tmp_4: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!(NotEqualComparable::is_not_equal(
            (&mut it).bind_lvalue_const(),
            (temporary!(
                __tmp_4,
                (&raw mut __tmp_4).write(CxxVector::end((&mut v).bind_lvalue()))
            ))
            .bind_lvalue_const()
        ))
    };
    assert!(
        ((*(({
            let mut __r: <RandomAccessIterator<i32> as Indirection>::IndirectionResult =
                ZeroInitialization::zero_init();
            Indirection::indirection(&raw mut __r, (&mut it).bind_lvalue_const());
            __r
        })
        .as_ptr() as *mut i32))
            == (7))
    );
    {
        temporary!(__tmp_5: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_6: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(
                __tmp_5,
                (&raw mut __tmp_5).write(CxxVector::begin((&mut v).bind_lvalue()))
            ))
            .bind_parameter_object()
            .as_ptr();
            let __last = (temporary!(
                __tmp_6,
                (&raw mut __tmp_6).write(CxxVector::end((&mut v).bind_lvalue()))
            ))
            .bind_parameter_object()
            .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> LvalueRef<i32> {
                {
                    let mut __r: <RandomAccessIterator<i32>  as Subscripting<isize>>::SubscriptingResult = ZeroInitialization::zero_init();
                    Subscripting::subscripting(
                        &raw mut __r,
                        __first.bind_lvalue_const(),
                        (&__i).bind_lvalue_const(),
                    );
                    __r
                }
            };
            for __i in (1..__n).rev() {
                let __j = libc::rand() as isize % (__i + 1);
                Swappable::swap(__at(__i), __at(__j));
            }
        }
    };
    {
        temporary!(__tmp_7: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_8: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(
                __tmp_7,
                (&raw mut __tmp_7).write(CxxVector::begin((&mut v).bind_lvalue()))
            ))
            .bind_parameter_object()
            .as_ptr();
            let __last = (temporary!(
                __tmp_8,
                (&raw mut __tmp_8).write(CxxVector::end((&mut v).bind_lvalue()))
            ))
            .bind_parameter_object()
            .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut i32 {
                ({ let mut __r: <RandomAccessIterator<i32>  as Subscripting<isize>>::SubscriptingResult = ZeroInitialization::zero_init(); Subscripting::subscripting( &raw mut __r, __first.bind_lvalue_const(), (&__i).bind_lvalue_const(), ); __r }).as_ptr()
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
    assert!(
        ((*CxxVector::element((&mut v).bind_lvalue(), 0_usize)) == (4))
            && ((*CxxVector::element((&mut v).bind_lvalue(), 1_usize)) == (7))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
