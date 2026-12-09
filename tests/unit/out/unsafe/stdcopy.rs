#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, i32)]
pub struct Degrees {
    pub value: i32,
}
impl Degrees {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).value).write(v);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut input: [i32; 3] = [1, 2, 3];
    let mut output: [i32; 3] = [0_i32; 3];
    {
        let mut __tmp_0: *mut i32;
        let mut __tmp_1: *mut i32;
        let mut __tmp_2: *mut i32;
        {
            let mut __v: *mut i32 = ZeroInitialization::zero_init();
            {
                let __first = ({
                    __tmp_0 = input.as_mut_ptr();
                    &mut __tmp_0
                })
                .bind_parameter_object()
                .as_ptr();
                let __last = ({
                    __tmp_1 = input.as_mut_ptr().offset((3) as isize);
                    &mut __tmp_1
                })
                .bind_parameter_object()
                .as_ptr();
                let __out = ({
                    __tmp_2 = output.as_mut_ptr();
                    &mut __tmp_2
                })
                .bind_parameter_object()
                .as_ptr();
                while NotEqualComparable::is_not_equal(
                    __first.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) {
                    {
                        let (__lhs, __arg0) = (
                            Indirection::indirection(__out.bind_lvalue_const()).as_ptr(),
                            Indirection::indirection(__first.bind_lvalue_const()).as_ptr(),
                        );
                        (*__lhs) = (*__arg0);
                    };
                    PrefixIncrement::prefix_increment(__first.bind_lvalue());
                    PrefixIncrement::prefix_increment(__out.bind_lvalue());
                }
                MoveConstructible::move_constructor((&raw mut __v), __out.bind_rvalue());
            };
        }
    };
    object!(widened, CxxVector<i64>, |widened| Constructor::constructor(
        (widened),
        (3_usize, (&mut 0_i64).bind_lvalue_const())
    ));
    {
        let mut __tmp_3: *mut i32;
        let mut __tmp_4: *mut i32;
        let mut __tmp_5: RandomAccessIterator<i64> = ZeroInitialization::zero_init();
        {
            let mut __v: RandomAccessIterator<i64> = ZeroInitialization::zero_init();
            {
                let __first = ({
                    __tmp_3 = input.as_mut_ptr();
                    &mut __tmp_3
                })
                .bind_parameter_object()
                .as_ptr();
                let __last = ({
                    __tmp_4 = input.as_mut_ptr().offset((3) as isize);
                    &mut __tmp_4
                })
                .bind_parameter_object()
                .as_ptr();
                let __out = ({
                    (&raw mut __tmp_5).write(CxxVector::begin((&mut widened).bind_lvalue()));
                    &mut __tmp_5
                })
                .bind_parameter_object()
                .as_ptr();
                while NotEqualComparable::is_not_equal(
                    __first.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) {
                    {
                        let (__lhs, __arg0) = (
                            Indirection::indirection(__out.bind_lvalue_const()).as_ptr(),
                            Indirection::indirection(__first.bind_lvalue_const()).as_ptr(),
                        );
                        (*__lhs) = ((*__arg0) as i64);
                    };
                    PrefixIncrement::prefix_increment(__first.bind_lvalue());
                    PrefixIncrement::prefix_increment(__out.bind_lvalue());
                }
                MoveConstructible::move_constructor((&raw mut __v), __out.bind_rvalue());
            };
        }
    };
    assert!(
        ((*CxxVector::element((&mut widened).bind_lvalue(), 0_usize)) == (1_i64))
            && ((*CxxVector::element((&mut widened).bind_lvalue(), 2_usize)) == (3_i64))
    );
    object!(constructed, CxxVector<Degrees>, |constructed| {
        let mut __tmp_6: Degrees = ZeroInitialization::zero_init();
        Constructor::constructor(
            (constructed),
            (
                3_usize,
                ({
                    Degrees::constructor_1(&raw mut __tmp_6, 0);
                    &mut __tmp_6
                })
                .bind_lvalue_const(),
            ),
        )
    });
    {
        let mut __tmp_7: *mut i32;
        let mut __tmp_8: *mut i32;
        let mut __tmp_9: RandomAccessIterator<Degrees> = ZeroInitialization::zero_init();
        {
            let mut __v: RandomAccessIterator<Degrees> = ZeroInitialization::zero_init();
            {
                let __first = ({
                    __tmp_7 = input.as_mut_ptr();
                    &mut __tmp_7
                })
                .bind_parameter_object()
                .as_ptr();
                let __last = ({
                    __tmp_8 = input.as_mut_ptr().offset((3) as isize);
                    &mut __tmp_8
                })
                .bind_parameter_object()
                .as_ptr();
                let __out = ({
                    (&raw mut __tmp_9).write(CxxVector::begin((&mut constructed).bind_lvalue()));
                    &mut __tmp_9
                })
                .bind_parameter_object()
                .as_ptr();
                while NotEqualComparable::is_not_equal(
                    __first.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) {
                    {
                        let (__lhs, __arg0) = (
                            Indirection::indirection(__out.bind_lvalue_const()).as_ptr(),
                            Indirection::indirection(__first.bind_lvalue_const()).as_ptr(),
                        );
                        (*__lhs) = {
                            let mut __v: Degrees = ZeroInitialization::zero_init();
                            Degrees::constructor_1(&raw mut __v, (*__arg0));
                            __v
                        };
                    };
                    PrefixIncrement::prefix_increment(__first.bind_lvalue());
                    PrefixIncrement::prefix_increment(__out.bind_lvalue());
                }
                MoveConstructible::move_constructor((&raw mut __v), __out.bind_rvalue());
            };
        }
    };
    assert!(
        (((*CxxVector::element((&mut constructed).bind_lvalue(), 0_usize)).value) == (1))
            && (((*CxxVector::element((&mut constructed).bind_lvalue(), 2_usize)).value) == (3))
    );
    let mut wide: [i64; 2] = [7_i64, 8_i64];
    object!(floating, CxxVector<f64>, |floating| {
        Constructor::constructor((floating), (2_usize, (&mut 0_f64).bind_lvalue_const()))
    });
    {
        let mut __tmp_10: *mut i64;
        let mut __tmp_11: *mut i64;
        let mut __tmp_12: RandomAccessIterator<f64> = ZeroInitialization::zero_init();
        {
            let mut __v: RandomAccessIterator<f64> = ZeroInitialization::zero_init();
            {
                let __first = ({
                    __tmp_10 = wide.as_mut_ptr();
                    &mut __tmp_10
                })
                .bind_parameter_object()
                .as_ptr();
                let __last = ({
                    __tmp_11 = wide.as_mut_ptr().offset((2) as isize);
                    &mut __tmp_11
                })
                .bind_parameter_object()
                .as_ptr();
                let __out = ({
                    (&raw mut __tmp_12).write(CxxVector::begin((&mut floating).bind_lvalue()));
                    &mut __tmp_12
                })
                .bind_parameter_object()
                .as_ptr();
                while NotEqualComparable::is_not_equal(
                    __first.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) {
                    {
                        let (__lhs, __arg0) = (
                            Indirection::indirection(__out.bind_lvalue_const()).as_ptr(),
                            Indirection::indirection(__first.bind_lvalue_const()).as_ptr(),
                        );
                        (*__lhs) = ((*__arg0) as f64);
                    };
                    PrefixIncrement::prefix_increment(__first.bind_lvalue());
                    PrefixIncrement::prefix_increment(__out.bind_lvalue());
                }
                MoveConstructible::move_constructor((&raw mut __v), __out.bind_rvalue());
            };
        }
    };
    assert!(((*CxxVector::element((&mut floating).bind_lvalue(), 1_usize)) == (8_f64)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
