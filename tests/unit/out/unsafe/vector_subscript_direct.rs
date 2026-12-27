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
#[is_copy_constructible]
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
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Holder {
    pub values: CxxVector<i32>,
    pub points: CxxVector<Point>,
}
impl Holder {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Holder>) {
        let _a0 = (_a0.as_ptr() as *mut Holder);
        Constructor::construct(
            (&raw mut (*this).values),
            ((&mut (*_a0).values).bind_rvalue(),),
        );
        Constructor::construct(
            (&raw mut (*this).points),
            ((&mut (*_a0).points).bind_rvalue(),),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct((&raw mut (*this).values), ());
        Constructor::construct((&raw mut (*this).points), ());
    }
}
pub unsafe fn push_and_index_0(v: LvalueRef<CxxVector<i32>>) -> i32 {
    let v = (v.as_ptr() as *mut CxxVector<i32>);
    CxxVector::push_back((v).bind_lvalue(), (42));
    return ((((*v).size()) as i32) - (1));
}
pub unsafe fn sum_ref_1(v: LvalueRef<Const<CxxVector<i32>>>) -> i32 {
    let v = (v.as_ptr() as *const CxxVector<i32>);
    let mut s: i32 = 0;
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < ((*v).size())) {
            'for_body: {
                s += (*(*v).element((i)));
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
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    (*(v).element((0_usize))) = 10;
    assert!(((*(v).element((0_usize))) == (10)));
    (*(v).element((1_usize))) += 5;
    (*(v).element((2_usize))).postfix_inc();
    assert!((((*(v).element((1_usize))) == (7)) && ((*(v).element((2_usize))) == (4))));
    (*(v).element((0_usize))) = (*(v).element((1_usize)));
    assert!(((*(v).element((0_usize))) == (7)));
    (*(v).element((1_usize))) = 0;
    assert!(
        ((*match ({ ((*(v).element((1_usize))) as usize) },) {
            (mut __tmp_0,) => {
                &mut *(v).element((__tmp_0))
            }
        }) == (7))
    );
    let mut i: i32 = 0;
    (*(v).element((i.postfix_inc() as usize))) = 3;
    assert!((((i) == (1)) && ((*(v).element((0_usize))) == (3))));
    assert!(
        ((*match ({ (push_and_index_0(LvalueRef::bind(&mut v),) as usize) },) {
            (mut __tmp_1,) => {
                &mut *(v).element((__tmp_1))
            }
        }) == (42))
    );
    (*match ({ (push_and_index_0(LvalueRef::bind(&mut v)) as usize) },) {
        (mut __tmp_2,) => &mut *(v).element((__tmp_2)),
    }) = 5;
    assert!(((((v).size()) == (5_usize)) && ((*(v).element((4_usize))) == (5))));
    let mut p: *mut i32 = (&mut (*(v).element((2_usize))) as *mut i32);
    (*p) = 9;
    assert!(((*(v).element((2_usize))) == (9)));
    assert!(((sum_ref_1(LvalueRef::bind(&v),)) == (((((3) + (0)) + (9)) + (42)) + (5))));
    object!(h, Holder::constructor_1());
    CxxVector::resize((&mut h.values).bind_lvalue(), (2_usize));
    (*(h.values).element((1_usize))) = 6;
    CxxVector::push_back((&mut h.points).bind_lvalue(), (Point { x: 1, y: 2 }));
    (*(h.points).element((0_usize))).y = 5;
    assert!(((*(h.values).element((1_usize))) == (6)));
    assert!(((Point::sum(LvalueRef::bind(&raw const (*(h.points).element((0_usize)))),)) == (6)));
    let mut hp: *mut Holder = (&mut h as *mut Holder);
    (*((*hp).values).element((0_usize))) = ((*((*hp).values).element((1_usize))) + (1));
    (*((*hp).points).element((0_usize))).x = (*((*hp).values).element((0_usize)));
    assert!(
        (((*(h.values).element((0_usize))) == (7))
            && (((*(h.points).element((0_usize))).x) == (7)))
    );
    let mut q: Point = (*(h.points).element((0_usize)));
    q.x = 0;
    assert!((((*(h.points).element((0_usize))).x) == (7)));
    object!(grid, (CxxVector<CxxVector<i32>>), |grid| {
        Constructor::construct((grid), ())
    });
    {
        temporary!(__tmp_3: CxxVector<i32> = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut grid).bind_lvalue(),
            (temporary!(
                __tmp_3,
                Constructor::construct(
                    (&raw mut __tmp_3),
                    ((3_usize), (&mut (0)).bind_lvalue_const())
                )
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_4: CxxVector<i32> = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut grid).bind_lvalue(),
            (temporary!(
                __tmp_4,
                Constructor::construct(
                    (&raw mut __tmp_4),
                    ((3_usize), (&mut (0)).bind_lvalue_const())
                )
            ))
            .bind_rvalue(),
        )
    };
    (*(*(grid).element((1_usize))).element((2_usize))) = 8;
    assert!(
        (((*(*(grid).element((1_usize))).element((2_usize))) == (8))
            && ((*(*(grid).element((0_usize))).element((2_usize))) == (0)))
    );
    (*(*(grid).element((0_usize))).element((1_usize))) =
        (*(*(grid).element((1_usize))).element((2_usize)));
    (*(*(grid).element((1_usize))).element((0_usize))) +=
        (*(*(grid).element((0_usize))).element((1_usize)));
    assert!(
        (((*(*(grid).element((0_usize))).element((1_usize))) == (8))
            && ((*(*(grid).element((1_usize))).element((0_usize))) == (8)))
    );
    let mut a: [i32; 3] = ([4, 5, 6]);
    a[(1_usize)] = ((a[(0_usize)]) + (a[(2_usize)]));
    assert!(((a[(1_usize)]) == (10)));
    return 0;
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Point {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Point {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
