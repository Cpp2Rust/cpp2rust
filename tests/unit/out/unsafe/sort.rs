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
    {
        temporary!(__tmp_0: i32 );
        CxxVector::push_back_rvalue(
            (&mut v).bind_lvalue(),
            ({
                temporary!(__tmp_0 = 10);
                &mut __tmp_0
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_1: i32 );
        CxxVector::push_back_rvalue(
            (&mut v).bind_lvalue(),
            ({
                temporary!(__tmp_1 = 1);
                &mut __tmp_1
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_2: i32 );
        CxxVector::push_back_rvalue(
            (&mut v).bind_lvalue(),
            ({
                temporary!(__tmp_2 = 9);
                &mut __tmp_2
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_3: i32 );
        CxxVector::push_back_rvalue(
            (&mut v).bind_lvalue(),
            ({
                temporary!(__tmp_3 = 2);
                &mut __tmp_3
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_4: i32 );
        CxxVector::push_back_rvalue(
            (&mut v).bind_lvalue(),
            ({
                temporary!(__tmp_4 = 8);
                &mut __tmp_4
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_5: i32 );
        CxxVector::push_back_rvalue(
            (&mut v).bind_lvalue(),
            ({
                temporary!(__tmp_5 = 3);
                &mut __tmp_5
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_6: i32 );
        CxxVector::push_back_rvalue(
            (&mut v).bind_lvalue(),
            ({
                temporary!(__tmp_6 = 7);
                &mut __tmp_6
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_7: i32 );
        CxxVector::push_back_rvalue(
            (&mut v).bind_lvalue(),
            ({
                temporary!(__tmp_7 = 4);
                &mut __tmp_7
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_8: i32 );
        CxxVector::push_back_rvalue(
            (&mut v).bind_lvalue(),
            ({
                temporary!(__tmp_8 = 5);
                &mut __tmp_8
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_9: i32 );
        CxxVector::push_back_rvalue(
            (&mut v).bind_lvalue(),
            ({
                temporary!(__tmp_9 = 6);
                &mut __tmp_9
            })
            .bind_rvalue(),
        )
    };
    {
        let mut __tmp_10 = { CxxVector::begin((&mut v).bind_lvalue()) };
        let mut __n: isize = 0;
        Subtraction::subtraction(
            &raw mut __n,
            (&CxxVector::end((&mut v).bind_lvalue())).bind_lvalue_const(),
            (&__tmp_10).bind_lvalue_const(),
        );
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
            < ((CxxVector::size((&mut v).bind_lvalue_const())).wrapping_sub(1_usize)))
        {
            'for_body: {
                assert!(
                    ((*CxxVector::element((&mut v).bind_lvalue(), (i as usize)))
                        < (*CxxVector::element(
                            (&mut v).bind_lvalue(),
                            (((i).wrapping_add(1_u32)) as usize)
                        )))
                );
            }
            i.prefix_inc();
        }
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
