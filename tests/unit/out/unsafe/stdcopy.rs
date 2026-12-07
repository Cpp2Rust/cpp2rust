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
        while <*mut i32 as NotEqualComparable>::is_not_equal((&__first).bind(), (&__tmp_0).bind()) {
            object!(__value, i32, |__this| ConvertibleTo::convert(
                LvalueRef::<i32>::bind(__first.iter_deref()),
                __this
            ));
            MoveAssignable::move_assign(__out.iter_deref(), (&raw mut __value).bind());
            __first.iter_inc();
            __out.iter_inc();
        }
        __out
    };
    let mut widened: UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>> = {
        let mut __v: UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            (3_usize, (&mut 0_i64).bind::<LvalueRef<Const<i64>>>()),
        );
        __v
    };
    {
        let mut __tmp_1 = { input.as_mut_ptr().offset((3) as isize) };
        let mut __first = input.as_mut_ptr();
        let mut __out = UnsafeCxxVector::begin(
            (&mut widened).bind::<LvalueRef<UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>>>>(),
        );
        while <*mut i32 as NotEqualComparable>::is_not_equal((&__first).bind(), (&__tmp_1).bind()) {
            object!(__value, i64, |__this| ConvertibleTo::convert(
                LvalueRef::<i32>::bind(__first.iter_deref()),
                __this
            ));
            MoveAssignable::move_assign(__out.iter_deref(), (&raw mut __value).bind());
            __first.iter_inc();
            __out.iter_inc();
        }
        __out
    };
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut widened).bind::<LvalueRef<UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>>>>(),
            0_usize
        )) == (1_i64))
            && ((*UnsafeCxxVector::element(
                (&mut widened)
                    .bind::<LvalueRef<UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>>>>(),
                2_usize
            )) == (3_i64))
    );
    let mut constructed: UnsafeCxxVector<Degrees, UnsafeCxxStdAllocator<Degrees>> = {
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
                    .bind::<LvalueRef<Const<Degrees>>>(),
                ),
            );
            __v
        }
    };
    {
        let mut __tmp_3 = { input.as_mut_ptr().offset((3) as isize) };
        let mut __first = input.as_mut_ptr();
        let mut __out = UnsafeCxxVector::begin(
            (&mut constructed)
                .bind::<LvalueRef<UnsafeCxxVector<Degrees, UnsafeCxxStdAllocator<Degrees>>>>(),
        );
        while <*mut i32 as NotEqualComparable>::is_not_equal((&__first).bind(), (&__tmp_3).bind()) {
            object!(__value, Degrees, |__this| ConvertibleTo::convert(
                LvalueRef::<i32>::bind(__first.iter_deref()),
                __this
            ));
            MoveAssignable::move_assign(__out.iter_deref(), (&raw mut __value).bind());
            __first.iter_inc();
            __out.iter_inc();
        }
        __out
    };
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut constructed)
                .bind::<LvalueRef<UnsafeCxxVector<Degrees, UnsafeCxxStdAllocator<Degrees>>>>(),
            0_usize
        ))
        .value)
            == (1))
            && (((*UnsafeCxxVector::element(
                (&mut constructed)
                    .bind::<LvalueRef<UnsafeCxxVector<Degrees, UnsafeCxxStdAllocator<Degrees>>>>(),
                2_usize
            ))
            .value)
                == (3))
    );
    let mut wide: [i64; 2] = [7_i64, 8_i64];
    let mut floating: UnsafeCxxVector<f64, UnsafeCxxStdAllocator<f64>> = {
        let mut __v: UnsafeCxxVector<f64, UnsafeCxxStdAllocator<f64>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            (2_usize, (&mut 0_f64).bind::<LvalueRef<Const<f64>>>()),
        );
        __v
    };
    {
        let mut __tmp_4 = { wide.as_mut_ptr().offset((2) as isize) };
        let mut __first = wide.as_mut_ptr();
        let mut __out = UnsafeCxxVector::begin(
            (&mut floating).bind::<LvalueRef<UnsafeCxxVector<f64, UnsafeCxxStdAllocator<f64>>>>(),
        );
        while <*mut i64 as NotEqualComparable>::is_not_equal((&__first).bind(), (&__tmp_4).bind()) {
            object!(__value, f64, |__this| ConvertibleTo::convert(
                LvalueRef::<i64>::bind(__first.iter_deref()),
                __this
            ));
            MoveAssignable::move_assign(__out.iter_deref(), (&raw mut __value).bind());
            __first.iter_inc();
            __out.iter_inc();
        }
        __out
    };
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut floating).bind::<LvalueRef<UnsafeCxxVector<f64, UnsafeCxxStdAllocator<f64>>>>(),
            1_usize
        )) == (8_f64))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
