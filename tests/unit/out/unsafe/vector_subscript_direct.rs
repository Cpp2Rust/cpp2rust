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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
impl Point {
    pub unsafe fn sum(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const Point);
        return (((*this).x) + ((*this).y));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct Holder {
    pub values: CxxVector<i32>,
    pub points: CxxVector<Point>,
}
impl Holder {
    pub unsafe fn constructor_1(this: *mut Self) {
        DefaultConstructible::default_constructor((&raw mut (*this).values));
        DefaultConstructible::default_constructor((&raw mut (*this).points));
    }
}
pub unsafe fn push_and_index_0(v: LvalueRef<CxxVector<i32>>) -> i32 {
    let v = (v.as_ptr() as *mut CxxVector<i32>);
    CxxVector::push_back_rvalue((v).bind_lvalue(), (&mut (42)).bind_rvalue());
    return (((CxxVector::size((v).bind_lvalue_const())) as i32) - (1));
}
pub unsafe fn sum_ref_1(v: LvalueRef<Const<CxxVector<i32>>>) -> i32 {
    let v = (v.as_ptr() as *const CxxVector<i32>);
    let mut s: i32 = 0;
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (CxxVector::size((v).bind_lvalue_const()))) {
            'for_body: {
                s += (*((CxxVector::element_const((v).bind_lvalue_const(), (i)).bind_lvalue_const())
                    .as_ptr() as *const i32));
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
    object!(v, (CxxVector<i32>), |v| Constructor::constructor(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    (*((CxxVector::element((&mut v).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
        as *mut i32)) = 10;
    assert!(
        ((*((CxxVector::element((&mut v).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (10))
    );
    (*((CxxVector::element((&mut v).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
        as *mut i32)) += 5;
    (*((CxxVector::element((&mut v).bind_lvalue(), (2_usize)).bind_lvalue()).as_ptr() as *mut i32))
        .postfix_inc();
    assert!(
        (((*((CxxVector::element((&mut v).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (7))
            && ((*((CxxVector::element((&mut v).bind_lvalue(), (2_usize)).bind_lvalue()).as_ptr()
                as *mut i32))
                == (4)))
    );
    (*((CxxVector::element((&mut v).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
        as *mut i32)) = (*((CxxVector::element((&mut v).bind_lvalue(), (1_usize)).bind_lvalue())
        .as_ptr() as *mut i32));
    assert!(
        ((*((CxxVector::element((&mut v).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (7))
    );
    (*((CxxVector::element((&mut v).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
        as *mut i32)) = 0;
    assert!(
        ((*((CxxVector::element(
            (&mut v).bind_lvalue(),
            ((*((CxxVector::element((&mut v).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
                as *mut i32)) as usize)
        )
        .bind_lvalue())
        .as_ptr() as *mut i32))
            == (7))
    );
    let mut i: i32 = 0;
    (*((CxxVector::element((&mut v).bind_lvalue(), (i.postfix_inc() as usize)).bind_lvalue())
        .as_ptr() as *mut i32)) = 3;
    assert!(
        (((i) == (1))
            && ((*((CxxVector::element((&mut v).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
                as *mut i32))
                == (3)))
    );
    assert!(
        ((*((CxxVector::element(
            (&mut v).bind_lvalue(),
            (push_and_index_0(LvalueRef::bind(&mut v),) as usize)
        )
        .bind_lvalue())
        .as_ptr() as *mut i32))
            == (42))
    );
    (*((CxxVector::element(
        (&mut v).bind_lvalue(),
        (push_and_index_0(LvalueRef::bind(&mut v)) as usize),
    )
    .bind_lvalue())
    .as_ptr() as *mut i32)) = 5;
    assert!(
        (((CxxVector::size((&mut v).bind_lvalue_const())) == (5_usize))
            && ((*((CxxVector::element((&mut v).bind_lvalue(), (4_usize)).bind_lvalue()).as_ptr()
                as *mut i32))
                == (5)))
    );
    let mut p: *mut i32 = (&mut (*((CxxVector::element((&mut v).bind_lvalue(), (2_usize))
        .bind_lvalue())
    .as_ptr() as *mut i32)) as *mut i32);
    (*p) = 9;
    assert!(
        ((*((CxxVector::element((&mut v).bind_lvalue(), (2_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (9))
    );
    assert!(((sum_ref_1(LvalueRef::bind(&v),)) == (((((3) + (0)) + (9)) + (42)) + (5))));
    object!(h, Holder::constructor_1());
    CxxVector::resize((&mut h.values).bind_lvalue(), (2_usize));
    (*((CxxVector::element((&mut h.values).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
        as *mut i32)) = 6;
    CxxVector::push_back_rvalue(
        (&mut h.points).bind_lvalue(),
        (&mut (Point { x: 1, y: 2 })).bind_rvalue(),
    );
    (*((CxxVector::element((&mut h.points).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
        as *mut Point))
        .y = 5;
    assert!(
        ((*((CxxVector::element((&mut h.values).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (6))
    );
    assert!(
        ((Point::sum(LvalueRef::bind(
            &raw const (*((CxxVector::element((&mut h.points).bind_lvalue(), (0_usize))
                .bind_lvalue())
            .as_ptr() as *mut Point))
        ),)) == (6))
    );
    let mut hp: *mut Holder = (&mut h as *mut Holder);
    (*((CxxVector::element((&mut (*hp).values).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
        as *mut i32)) = ((*((CxxVector::element((&mut (*hp).values).bind_lvalue(), (1_usize))
        .bind_lvalue())
    .as_ptr() as *mut i32))
        + (1));
    (*((CxxVector::element((&mut (*hp).points).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
        as *mut Point))
        .x = (*((CxxVector::element((&mut (*hp).values).bind_lvalue(), (0_usize)).bind_lvalue())
        .as_ptr() as *mut i32));
    assert!(
        (((*((CxxVector::element((&mut h.values).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut i32))
            == (7))
            && (((*((CxxVector::element((&mut h.points).bind_lvalue(), (0_usize)).bind_lvalue())
                .as_ptr() as *mut Point))
                .x)
                == (7)))
    );
    let mut q: Point = (*((CxxVector::element((&mut h.points).bind_lvalue(), (0_usize))
        .bind_lvalue())
    .as_ptr() as *mut Point));
    q.x = 0;
    assert!(
        (((*((CxxVector::element((&mut h.points).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut Point))
            .x) == (7))
    );
    object!(grid, (CxxVector<CxxVector<i32>>), |grid| {
        DefaultConstructible::default_constructor((grid))
    });
    {
        temporary!(__tmp_0: CxxVector<i32> = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (&mut grid).bind_lvalue(),
            (temporary!(
                __tmp_0,
                Constructor::constructor(
                    (&raw mut __tmp_0),
                    ((3_usize), (&mut (0)).bind_lvalue_const())
                )
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_1: CxxVector<i32> = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (&mut grid).bind_lvalue(),
            (temporary!(
                __tmp_1,
                Constructor::constructor(
                    (&raw mut __tmp_1),
                    ((3_usize), (&mut (0)).bind_lvalue_const())
                )
            ))
            .bind_rvalue(),
        )
    };
    (*((CxxVector::element(
        ((CxxVector::element((&mut grid).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
            as *mut CxxVector<i32>)
            .bind_lvalue(),
        (2_usize),
    )
    .bind_lvalue())
    .as_ptr() as *mut i32)) = 8;
    assert!(
        (((*((CxxVector::element(
            ((CxxVector::element((&mut grid).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
                as *mut CxxVector<i32>)
                .bind_lvalue(),
            (2_usize)
        )
        .bind_lvalue())
        .as_ptr() as *mut i32))
            == (8))
            && ((*((CxxVector::element(
                ((CxxVector::element((&mut grid).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
                    as *mut CxxVector<i32>)
                    .bind_lvalue(),
                (2_usize)
            )
            .bind_lvalue())
            .as_ptr() as *mut i32))
                == (0)))
    );
    (*((CxxVector::element(
        ((CxxVector::element((&mut grid).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut CxxVector<i32>)
            .bind_lvalue(),
        (1_usize),
    )
    .bind_lvalue())
    .as_ptr() as *mut i32)) = (*((CxxVector::element(
        ((CxxVector::element((&mut grid).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
            as *mut CxxVector<i32>)
            .bind_lvalue(),
        (2_usize),
    )
    .bind_lvalue())
    .as_ptr() as *mut i32));
    (*((CxxVector::element(
        ((CxxVector::element((&mut grid).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
            as *mut CxxVector<i32>)
            .bind_lvalue(),
        (0_usize),
    )
    .bind_lvalue())
    .as_ptr() as *mut i32)) += (*((CxxVector::element(
        ((CxxVector::element((&mut grid).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
            as *mut CxxVector<i32>)
            .bind_lvalue(),
        (1_usize),
    )
    .bind_lvalue())
    .as_ptr() as *mut i32));
    assert!(
        (((*((CxxVector::element(
            ((CxxVector::element((&mut grid).bind_lvalue(), (0_usize)).bind_lvalue()).as_ptr()
                as *mut CxxVector<i32>)
                .bind_lvalue(),
            (1_usize)
        )
        .bind_lvalue())
        .as_ptr() as *mut i32))
            == (8))
            && ((*((CxxVector::element(
                ((CxxVector::element((&mut grid).bind_lvalue(), (1_usize)).bind_lvalue()).as_ptr()
                    as *mut CxxVector<i32>)
                    .bind_lvalue(),
                (0_usize)
            )
            .bind_lvalue())
            .as_ptr() as *mut i32))
                == (8)))
    );
    let mut a: [i32; 3] = ([4, 5, 6]);
    a[(1_usize)] = ((a[(0_usize)]) + (a[(2_usize)]));
    assert!(((a[(1_usize)]) == (10)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
