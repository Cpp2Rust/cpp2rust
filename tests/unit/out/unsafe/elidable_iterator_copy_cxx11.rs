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
    object!(v, CxxVector<i32>, |v| {
        DefaultConstructible::default_constructor((v))
    });
    CxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut 4).bind_rvalue());
    CxxVector::push_back_rvalue((&mut v).bind_lvalue(), (&mut 7).bind_rvalue());
    object!(it, RandomAccessIterator<i32>, |it| {
        let mut __tmp_2: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
        let mut __tmp_3: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
        {
            let __it = ({
                (&raw mut __tmp_2).write(CxxVector::begin((&mut v).bind_lvalue()));
                &mut __tmp_2
            })
            .bind_parameter_object()
            .as_ptr();
            let __last = ({
                (&raw mut __tmp_3).write(CxxVector::end((&mut v).bind_lvalue()));
                &mut __tmp_3
            })
            .bind_parameter_object()
            .as_ptr();
            while NotEqualComparable::is_not_equal(
                __it.bind_lvalue_const(),
                __last.bind_lvalue_const(),
            ) && !Cpp17EqualityComparable::is_equal(
                Indirection::indirection(__it.bind_lvalue_const())
                    .as_ptr()
                    .bind_lvalue_const(),
                (&7).bind_lvalue_const(),
            ) {
                PrefixIncrement::prefix_increment(__it.bind_lvalue());
            }
            MoveConstructible::move_constructor((it), __it.bind_rvalue());
        }
    });
    assert!(NotEqualComparable::is_not_equal(
        (&mut it).bind_lvalue_const(),
        (temporary!(RandomAccessIterator<i32>, |__this| (__this)
            .write(CxxVector::end((&mut v).bind_lvalue()))))
        .bind_lvalue_const()
    ));
    assert!(((*Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr()) == (7)));
    {
        let mut __tmp_5: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
        let mut __tmp_6: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
        {
            let __first = ({
                (&raw mut __tmp_5).write(CxxVector::begin((&mut v).bind_lvalue()));
                &mut __tmp_5
            })
            .bind_parameter_object()
            .as_ptr();
            let __last = ({
                (&raw mut __tmp_6).write(CxxVector::end((&mut v).bind_lvalue()));
                &mut __tmp_6
            })
            .bind_parameter_object()
            .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> LvalueRef<i32> {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
            };
            for __i in (1..__n).rev() {
                let __j = libc::rand() as isize % (__i + 1);
                Swappable::swap(__at(__i), __at(__j));
            }
        }
    };
    {
        let mut __tmp_7: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
        let mut __tmp_8: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
        {
            let __first = ({
                (&raw mut __tmp_7).write(CxxVector::begin((&mut v).bind_lvalue()));
                &mut __tmp_7
            })
            .bind_parameter_object()
            .as_ptr();
            let __last = ({
                (&raw mut __tmp_8).write(CxxVector::end((&mut v).bind_lvalue()));
                &mut __tmp_8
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
        }
    };
    assert!(
        ((*CxxVector::element((&mut v).bind_lvalue(), 0_usize)) == (4))
            && ((*CxxVector::element((&mut v).bind_lvalue(), 1_usize)) == (7))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
