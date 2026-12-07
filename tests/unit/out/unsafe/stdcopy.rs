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
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Conversions)]
#[conversions(copy, move)]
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
        let mut __tmp_0 = { input.as_mut_ptr().offset((3) as isize) };
        let mut __first = input.as_mut_ptr();
        let mut __out = output.as_mut_ptr();
        while NotEqualComparable::is_not_equal(
            (&__first).bind_lvalue_const(),
            (&__tmp_0).bind_lvalue_const(),
        ) {
            object!(__value, i32, |__this| ConvertibleTo::convert(
                Indirection::indirection((&__first).bind_lvalue_const()),
                __this
            ));
            MoveAssignable::move_assign(
                Indirection::indirection((&__out).bind_lvalue_const()).as_ptr(),
                (&raw mut __value).bind_rvalue(),
            );
            PrefixIncrement::prefix_increment((&raw mut __first).bind_lvalue());
            PrefixIncrement::prefix_increment((&raw mut __out).bind_lvalue());
        }
        __out
    };
    let mut widened: UnsafeCxxVector<i64> = {
        let mut __v: UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(&raw mut __v, (3_usize, (&mut 0_i64).bind_lvalue_const()));
        __v
    };
    {
        let mut __tmp_1 = { input.as_mut_ptr().offset((3) as isize) };
        let mut __first = input.as_mut_ptr();
        let mut __out = UnsafeCxxVector::begin((&mut widened).bind_lvalue());
        while NotEqualComparable::is_not_equal(
            (&__first).bind_lvalue_const(),
            (&__tmp_1).bind_lvalue_const(),
        ) {
            object!(__value, i64, |__this| ConvertibleTo::convert(
                Indirection::indirection((&__first).bind_lvalue_const()),
                __this
            ));
            MoveAssignable::move_assign(
                Indirection::indirection((&__out).bind_lvalue_const()).as_ptr(),
                (&raw mut __value).bind_rvalue(),
            );
            PrefixIncrement::prefix_increment((&raw mut __first).bind_lvalue());
            PrefixIncrement::prefix_increment((&raw mut __out).bind_lvalue());
        }
        __out
    };
    assert!(
        ((*UnsafeCxxVector::element((&mut widened).bind_lvalue(), 0_usize)) == (1_i64))
            && ((*UnsafeCxxVector::element((&mut widened).bind_lvalue(), 2_usize)) == (3_i64))
    );
    let mut constructed: UnsafeCxxVector<Degrees> = {
        let mut __tmp_2: Degrees = ZeroInitialization::zero_init();
        {
            let mut __v: UnsafeCxxVector<Degrees, UnsafeCxxStdAllocator<Degrees>> =
                ZeroInitialization::zero_init();
            Constructor::constructor(
                &raw mut __v,
                (
                    3_usize,
                    ({
                        Degrees::constructor_1(&raw mut __tmp_2, 0);
                        &mut __tmp_2
                    })
                    .bind_lvalue_const(),
                ),
            );
            __v
        }
    };
    {
        let mut __tmp_3 = { input.as_mut_ptr().offset((3) as isize) };
        let mut __first = input.as_mut_ptr();
        let mut __out = UnsafeCxxVector::begin((&mut constructed).bind_lvalue());
        while NotEqualComparable::is_not_equal(
            (&__first).bind_lvalue_const(),
            (&__tmp_3).bind_lvalue_const(),
        ) {
            object!(__value, Degrees, |__this| ConvertibleTo::convert(
                Indirection::indirection((&__first).bind_lvalue_const()),
                __this
            ));
            MoveAssignable::move_assign(
                Indirection::indirection((&__out).bind_lvalue_const()).as_ptr(),
                (&raw mut __value).bind_rvalue(),
            );
            PrefixIncrement::prefix_increment((&raw mut __first).bind_lvalue());
            PrefixIncrement::prefix_increment((&raw mut __out).bind_lvalue());
        }
        __out
    };
    assert!(
        (((*UnsafeCxxVector::element((&mut constructed).bind_lvalue(), 0_usize)).value) == (1))
            && (((*UnsafeCxxVector::element((&mut constructed).bind_lvalue(), 2_usize)).value)
                == (3))
    );
    let mut wide: [i64; 2] = [7_i64, 8_i64];
    let mut floating: UnsafeCxxVector<f64> = {
        let mut __v: UnsafeCxxVector<f64, UnsafeCxxStdAllocator<f64>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(&raw mut __v, (2_usize, (&mut 0_f64).bind_lvalue_const()));
        __v
    };
    {
        let mut __tmp_4 = { wide.as_mut_ptr().offset((2) as isize) };
        let mut __first = wide.as_mut_ptr();
        let mut __out = UnsafeCxxVector::begin((&mut floating).bind_lvalue());
        while NotEqualComparable::is_not_equal(
            (&__first).bind_lvalue_const(),
            (&__tmp_4).bind_lvalue_const(),
        ) {
            object!(__value, f64, |__this| ConvertibleTo::convert(
                Indirection::indirection((&__first).bind_lvalue_const()),
                __this
            ));
            MoveAssignable::move_assign(
                Indirection::indirection((&__out).bind_lvalue_const()).as_ptr(),
                (&raw mut __value).bind_rvalue(),
            );
            PrefixIncrement::prefix_increment((&raw mut __first).bind_lvalue());
            PrefixIncrement::prefix_increment((&raw mut __out).bind_lvalue());
        }
        __out
    };
    assert!(((*UnsafeCxxVector::element((&mut floating).bind_lvalue(), 1_usize)) == (8_f64)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
