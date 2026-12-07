#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn test_0() {
    let mut source: i32 = 1;
    let mut target: i32 = source;
    assert!(((target) == (1)));
    assert!(((source) == (1)));
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
pub struct p9_move_trivially_copyable_Point {
    pub x: i32,
    pub y: i32,
}
pub unsafe fn test_1() {
    let mut source: p9_move_trivially_copyable_Point =
        p9_move_trivially_copyable_Point { x: 1, y: 2 };
    let mut target: p9_move_trivially_copyable_Point = source;
    assert!(((target.x) == (1)) && ((target.y) == (2)));
    assert!(((source.x) == (1)) && ((source.y) == (2)));
    let mut assigned: p9_move_trivially_copyable_Point =
        p9_move_trivially_copyable_Point { x: 0, y: 0 };
    let mut other: p9_move_trivially_copyable_Point =
        p9_move_trivially_copyable_Point { x: 3, y: 4 };
    assigned = other;
    assert!(((assigned.x) == (3)) && ((assigned.y) == (4)));
    assert!(((other.x) == (3)) && ((other.y) == (4)));
    let mut points: UnsafeCxxVector<
        p9_move_trivially_copyable_Point,
        UnsafeCxxStdAllocator<p9_move_trivially_copyable_Point>,
    > = {
        let mut __v: UnsafeCxxVector<
            p9_move_trivially_copyable_Point,
            UnsafeCxxStdAllocator<p9_move_trivially_copyable_Point>,
        > = ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    let mut element: p9_move_trivially_copyable_Point =
        p9_move_trivially_copyable_Point { x: 5, y: 6 };
    UnsafeCxxVector::push_back(
        (&mut points
            as LvalueRef<
                UnsafeCxxVector<
                    p9_move_trivially_copyable_Point,
                    UnsafeCxxStdAllocator<p9_move_trivially_copyable_Point>,
                >,
            >)
            .bind(),
        (&mut element).bind(),
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut points
                as LvalueRef<
                    UnsafeCxxVector<
                        p9_move_trivially_copyable_Point,
                        UnsafeCxxStdAllocator<p9_move_trivially_copyable_Point>,
                    >,
                >)
                .bind(),
            0_usize
        )
        .x) == (5))
            && ((*UnsafeCxxVector::element(
                (&mut points
                    as LvalueRef<
                        UnsafeCxxVector<
                            p9_move_trivially_copyable_Point,
                            UnsafeCxxStdAllocator<p9_move_trivially_copyable_Point>,
                        >,
                    >)
                    .bind(),
                0_usize
            )
            .y) == (6))
    );
    assert!(((element.x) == (5)) && ((element.y) == (6)));
}
#[repr(C)]
#[derive(CppRecord, DefaultInitializable, Conversions)]
#[conversions(move)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, RvalueRef<p10_move_constructor_A >)]
pub struct p10_move_constructor_A {
    pub value: i32,
}
impl p10_move_constructor_A {
    pub unsafe fn constructor_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).value).write(value);
    }
    pub unsafe fn constructor_2(this: *mut Self, other: RvalueRef<p10_move_constructor_A>) {
        let other = (other.as_ptr() as *mut p10_move_constructor_A);
        (&raw mut (*this).value).write((*other).value);
        (*other).value = 0;
    }
}
pub unsafe fn test_2() {
    object!(source, p10_move_constructor_A::constructor_1(1));
    object!(
        target,
        p10_move_constructor_A::constructor_2(RvalueRef::bind(&mut source))
    );
    assert!(((target.value) == (1)));
    assert!(((source.value) == (0)));
    let mut values: UnsafeCxxVector<
        p10_move_constructor_A,
        UnsafeCxxStdAllocator<p10_move_constructor_A>,
    > = {
        let mut __v: UnsafeCxxVector<
            p10_move_constructor_A,
            UnsafeCxxStdAllocator<p10_move_constructor_A>,
        > = ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    object!(element, p10_move_constructor_A::constructor_1(2));
    UnsafeCxxVector::push_back(
        (&mut values
            as LvalueRef<
                UnsafeCxxVector<
                    p10_move_constructor_A,
                    UnsafeCxxStdAllocator<p10_move_constructor_A>,
                >,
            >)
            .bind(),
        (&mut element).bind(),
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut values
                as LvalueRef<
                    UnsafeCxxVector<
                        p10_move_constructor_A,
                        UnsafeCxxStdAllocator<p10_move_constructor_A>,
                    >,
                >)
                .bind(),
            0_usize
        )
        .value)
            == (2))
    );
    assert!(((element.value) == (0)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_0();
    test_1();
    test_2();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
