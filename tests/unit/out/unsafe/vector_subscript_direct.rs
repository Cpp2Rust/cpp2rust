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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
impl Point {
    pub unsafe fn sum(this: *const Self) -> i32 {
        return (((*this).x) + ((*this).y));
    }
}
#[repr(C)]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct Holder {
    pub values: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
    pub points: UnsafeCxxVector<Point, UnsafeCxxStdAllocator<Point>>,
}
impl Holder {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).values).write({
            let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                ZeroInitialization::zero_init();
            DefaultConstructible::default_constructor(&raw mut __v);
            __v
        });
        (&raw mut (*this).points).write({
            let mut __v: UnsafeCxxVector<Point, UnsafeCxxStdAllocator<Point>> =
                ZeroInitialization::zero_init();
            DefaultConstructible::default_constructor(&raw mut __v);
            __v
        });
    }
}
pub unsafe fn push_and_index_0(v: *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>) -> i32 {
    UnsafeCxxVector::push_back_rvalue((v).bind_lvalue(), (&mut 42).bind_rvalue());
    return (((UnsafeCxxVector::size((v).bind_lvalue_const())) as i32) - (1));
}
pub unsafe fn sum_ref_1(v: *const UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>) -> i32 {
    let mut s: i32 = 0;
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (UnsafeCxxVector::size((v).bind_lvalue_const()))) {
            'for_body: {
                s += (*UnsafeCxxVector::element_const((v).bind_lvalue_const(), i));
            }
            i.prefix_inc();
        }
    }
    return s;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            ((&mut { UnsafeCxxInitializerList::new([1, 2, 3]) }).bind_parameter_object(),),
        );
        __v
    };
    (*UnsafeCxxVector::element((&mut v).bind_lvalue(), 0_usize)) = 10;
    assert!(((*UnsafeCxxVector::element((&mut v).bind_lvalue(), 0_usize)) == (10)));
    (*UnsafeCxxVector::element((&mut v).bind_lvalue(), 1_usize)) += 5;
    (*UnsafeCxxVector::element((&mut v).bind_lvalue(), 2_usize)).postfix_inc();
    assert!(
        ((*UnsafeCxxVector::element((&mut v).bind_lvalue(), 1_usize)) == (7))
            && ((*UnsafeCxxVector::element((&mut v).bind_lvalue(), 2_usize)) == (4))
    );
    (*UnsafeCxxVector::element((&mut v).bind_lvalue(), 0_usize)) =
        (*UnsafeCxxVector::element((&mut v).bind_lvalue(), 1_usize));
    assert!(((*UnsafeCxxVector::element((&mut v).bind_lvalue(), 0_usize)) == (7)));
    (*UnsafeCxxVector::element((&mut v).bind_lvalue(), 1_usize)) = 0;
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v).bind_lvalue(),
            ((*UnsafeCxxVector::element((&mut v).bind_lvalue(), 1_usize)) as usize)
        )) == (7))
    );
    let mut i: i32 = 0;
    (*UnsafeCxxVector::element((&mut v).bind_lvalue(), (i.postfix_inc() as usize))) = 3;
    assert!(((i) == (1)) && ((*UnsafeCxxVector::element((&mut v).bind_lvalue(), 0_usize)) == (3)));
    assert!(
        ((*UnsafeCxxVector::element((&mut v).bind_lvalue(), (push_and_index_0(&mut v,) as usize)))
            == (42))
    );
    (*UnsafeCxxVector::element((&mut v).bind_lvalue(), (push_and_index_0(&mut v) as usize))) = 5;
    assert!(
        ((UnsafeCxxVector::size((&mut v).bind_lvalue_const())) == (5_usize))
            && ((*UnsafeCxxVector::element((&mut v).bind_lvalue(), 4_usize)) == (5))
    );
    let mut p: *mut i32 =
        (&mut (*UnsafeCxxVector::element((&mut v).bind_lvalue(), 2_usize)) as *mut i32);
    (*p) = 9;
    assert!(((*UnsafeCxxVector::element((&mut v).bind_lvalue(), 2_usize)) == (9)));
    assert!(((sum_ref_1(&v,)) == (((((3) + (0)) + (9)) + (42)) + (5))));
    object!(h, Holder::constructor_1());
    UnsafeCxxVector::resize((&mut h.values).bind_lvalue(), 2_usize);
    (*UnsafeCxxVector::element((&mut h.values).bind_lvalue(), 1_usize)) = 6;
    UnsafeCxxVector::push_back_rvalue(
        (&mut h.points).bind_lvalue(),
        (&mut { Point { x: 1, y: 2 } }).bind_rvalue(),
    );
    (*UnsafeCxxVector::element((&mut h.points).bind_lvalue(), 0_usize)).y = 5;
    assert!(((*UnsafeCxxVector::element((&mut h.values).bind_lvalue(), 1_usize)) == (6)));
    assert!(
        ((Point::sum(
            &raw const (*UnsafeCxxVector::element((&mut h.points).bind_lvalue(), 0_usize)),
        )) == (6))
    );
    let mut hp: *mut Holder = (&mut h as *mut Holder);
    (*UnsafeCxxVector::element((&mut (*hp).values).bind_lvalue(), 0_usize)) =
        ((*UnsafeCxxVector::element((&mut (*hp).values).bind_lvalue(), 1_usize)) + (1));
    (*UnsafeCxxVector::element((&mut (*hp).points).bind_lvalue(), 0_usize)).x =
        (*UnsafeCxxVector::element((&mut (*hp).values).bind_lvalue(), 0_usize));
    assert!(
        ((*UnsafeCxxVector::element((&mut h.values).bind_lvalue(), 0_usize)) == (7))
            && (((*UnsafeCxxVector::element((&mut h.points).bind_lvalue(), 0_usize)).x) == (7))
    );
    let mut q: Point = (*UnsafeCxxVector::element((&mut h.points).bind_lvalue(), 0_usize));
    q.x = 0;
    assert!((((*UnsafeCxxVector::element((&mut h.points).bind_lvalue(), 0_usize)).x) == (7)));
    let mut grid: UnsafeCxxVector<
        UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
        UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
    > = {
        let mut __v: UnsafeCxxVector<
            UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
            UnsafeCxxStdAllocator<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>,
        > = ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    UnsafeCxxVector::push_back_rvalue(
        (&mut grid).bind_lvalue(),
        (&mut {
            {
                let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                    ZeroInitialization::zero_init();
                Constructor::constructor(&raw mut __v, (3_usize, (&mut 0).bind_lvalue_const()));
                __v
            }
        })
            .bind_rvalue(),
    );
    UnsafeCxxVector::push_back_rvalue(
        (&mut grid).bind_lvalue(),
        (&mut {
            {
                let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                    ZeroInitialization::zero_init();
                Constructor::constructor(&raw mut __v, (3_usize, (&mut 0).bind_lvalue_const()));
                __v
            }
        })
            .bind_rvalue(),
    );
    (*UnsafeCxxVector::element(
        (&mut *UnsafeCxxVector::element((&mut grid).bind_lvalue(), 1_usize)).bind_lvalue(),
        2_usize,
    )) = 8;
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut *UnsafeCxxVector::element((&mut grid).bind_lvalue(), 1_usize)).bind_lvalue(),
            2_usize
        )) == (8))
            && ((*UnsafeCxxVector::element(
                (&mut *UnsafeCxxVector::element((&mut grid).bind_lvalue(), 0_usize)).bind_lvalue(),
                2_usize
            )) == (0))
    );
    (*UnsafeCxxVector::element(
        (&mut *UnsafeCxxVector::element((&mut grid).bind_lvalue(), 0_usize)).bind_lvalue(),
        1_usize,
    )) = (*UnsafeCxxVector::element(
        (&mut *UnsafeCxxVector::element((&mut grid).bind_lvalue(), 1_usize)).bind_lvalue(),
        2_usize,
    ));
    (*UnsafeCxxVector::element(
        (&mut *UnsafeCxxVector::element((&mut grid).bind_lvalue(), 1_usize)).bind_lvalue(),
        0_usize,
    )) += (*UnsafeCxxVector::element(
        (&mut *UnsafeCxxVector::element((&mut grid).bind_lvalue(), 0_usize)).bind_lvalue(),
        1_usize,
    ));
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut *UnsafeCxxVector::element((&mut grid).bind_lvalue(), 0_usize)).bind_lvalue(),
            1_usize
        )) == (8))
            && ((*UnsafeCxxVector::element(
                (&mut *UnsafeCxxVector::element((&mut grid).bind_lvalue(), 1_usize)).bind_lvalue(),
                0_usize
            )) == (8))
    );
    let mut a: [i32; 3] = [4, 5, 6];
    a[(1_usize)] = ((a[(0_usize)]) + (a[(2_usize)]));
    assert!(((a[(1_usize)]) == (10)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
