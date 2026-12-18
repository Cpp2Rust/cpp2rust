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
pub struct X {
    pub v: i32,
}
operators!(
    X,
    equal = |__return, __lhs, __rhs| -> i32 {
        __return.write(
            ({
                let _a: X = (*__lhs);
                operator_eq_0(_a, (*__rhs))
            }),
        );
    },
    is_equal = |__lhs, __rhs| {
        (({
            let _a: X = (*__lhs);
            operator_eq_0(_a, (*__rhs))
        }) != 0)
    },
    not_equal = |__return, __lhs, __rhs| -> i32 {
        __return.write(
            ({
                let _a: X = (*__lhs);
                operator_ne_1(_a, (*__rhs))
            }),
        );
    },
    is_not_equal = |__lhs, __rhs| {
        (({
            let _a: X = (*__lhs);
            operator_ne_1(_a, (*__rhs))
        }) != 0)
    },
    less = |__return, __lhs, __rhs| -> i32 {
        __return.write(
            ({
                let _a: X = (*__lhs);
                operator_lt_2(_a, (*__rhs))
            }),
        );
    },
    is_less = |__lhs, __rhs| {
        (({
            let _a: X = (*__lhs);
            operator_lt_2(_a, (*__rhs))
        }) != 0)
    },
    greater = |__return, __lhs, __rhs| -> i32 {
        __return.write(
            ({
                let _a: X = (*__lhs);
                operator_gt_3(_a, (*__rhs))
            }),
        );
    },
    is_greater = |__lhs, __rhs| {
        (({
            let _a: X = (*__lhs);
            operator_gt_3(_a, (*__rhs))
        }) != 0)
    },
    less_equal = |__return, __lhs, __rhs| -> i32 {
        __return.write(
            ({
                let _a: X = (*__lhs);
                operator_le_4(_a, (*__rhs))
            }),
        );
    },
    is_less_equal = |__lhs, __rhs| {
        (({
            let _a: X = (*__lhs);
            operator_le_4(_a, (*__rhs))
        }) != 0)
    },
    greater_equal = |__return, __lhs, __rhs| -> i32 {
        __return.write(
            ({
                let _a: X = (*__lhs);
                operator_ge_5(_a, (*__rhs))
            }),
        );
    },
    is_greater_equal = |__lhs, __rhs| {
        (({
            let _a: X = (*__lhs);
            operator_ge_5(_a, (*__rhs))
        }) != 0)
    },
);
pub unsafe fn operator_eq_0(mut a: X, mut b: X) -> i32 {
    return if ((a.v) == (b.v)) { 2 } else { 0 };
}
pub unsafe fn operator_ne_1(mut a: X, mut b: X) -> i32 {
    return if ((a.v) != (b.v)) { 3 } else { 0 };
}
pub unsafe fn operator_lt_2(mut a: X, mut b: X) -> i32 {
    return if ((a.v) < (b.v)) { 4 } else { 0 };
}
pub unsafe fn operator_gt_3(mut a: X, mut b: X) -> i32 {
    return if ((a.v) > (b.v)) { 5 } else { 0 };
}
pub unsafe fn operator_le_4(mut a: X, mut b: X) -> i32 {
    return if ((a.v) <= (b.v)) { 6 } else { 0 };
}
pub unsafe fn operator_ge_5(mut a: X, mut b: X) -> i32 {
    return if ((a.v) >= (b.v)) { 7 } else { 0 };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Result {
    pub r: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Custom {
    pub v: i32,
}
impl Custom {
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<Custom>>,
    ) -> Result {
        let this = (this.as_ptr() as *const Custom);
        let o = (o.as_ptr() as *const Custom);
        return Result {
            r: (((*this).v) - ((*o).v)),
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Mixed {
    pub v: i32,
}
impl Mixed {
    pub unsafe fn operator_cmp(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Mixed>>) -> Result {
        let this = (this.as_ptr() as *const Mixed);
        let o = (o.as_ptr() as *const Mixed);
        return Result {
            r: (((*this).v) - ((*o).v)),
        };
    }
    pub unsafe fn operator_lt(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Mixed>>) -> i32 {
        let this = (this.as_ptr() as *const Mixed);
        let o = (o.as_ptr() as *const Mixed);
        return if (((*this).v) < ((*o).v)) { 8 } else { 0 };
    }
    pub unsafe fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Mixed>>) -> i32 {
        let this = (this.as_ptr() as *const Mixed);
        let o = (o.as_ptr() as *const Mixed);
        return if (((*this).v) == ((*o).v)) { 9 } else { 0 };
    }
}
operators!(
    Mixed,
    equal = |__return, __lhs, __rhs| -> i32 {
        __return.write(Mixed::operator_eq(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        ));
    },
    is_equal = |__lhs, __rhs| {
        (Mixed::operator_eq(LvalueRef::bind(&raw const (*__lhs)), LvalueRef::bind(__rhs)) != 0)
    },
    less = |__return, __lhs, __rhs| -> i32 {
        __return.write(Mixed::operator_lt(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        ));
    },
    is_less = |__lhs, __rhs| {
        (Mixed::operator_lt(LvalueRef::bind(&raw const (*__lhs)), LvalueRef::bind(__rhs)) != 0)
    },
);
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, bool)]
pub struct MyBool {
    pub value: bool,
}
impl MyBool {
    pub unsafe fn constructor_1(this: *mut Self, mut v: bool) {
        (&raw mut (*this).value).write(v);
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const MyBool);
        return (*this).value;
    }
}
operators!(
    MyBool,
    is_equal = |__lhs, __rhs| {
        ((MyBool::to_bool(LvalueRef::bind(&raw const (*__lhs))) as i32)
            == (MyBool::to_bool(LvalueRef::bind(&raw const (*__rhs))) as i32))
    },
    is_not_equal = |__lhs, __rhs| {
        ((MyBool::to_bool(LvalueRef::bind(&raw const (*__lhs))) as i32)
            != (MyBool::to_bool(LvalueRef::bind(&raw const (*__rhs))) as i32))
    },
    is_less = |__lhs, __rhs| {
        ((MyBool::to_bool(LvalueRef::bind(&raw const (*__lhs))) as i32)
            < (MyBool::to_bool(LvalueRef::bind(&raw const (*__rhs))) as i32))
    },
    is_greater = |__lhs, __rhs| {
        ((MyBool::to_bool(LvalueRef::bind(&raw const (*__lhs))) as i32)
            > (MyBool::to_bool(LvalueRef::bind(&raw const (*__rhs))) as i32))
    },
    is_less_equal = |__lhs, __rhs| {
        ((MyBool::to_bool(LvalueRef::bind(&raw const (*__lhs))) as i32)
            <= (MyBool::to_bool(LvalueRef::bind(&raw const (*__rhs))) as i32))
    },
    is_greater_equal = |__lhs, __rhs| {
        ((MyBool::to_bool(LvalueRef::bind(&raw const (*__lhs))) as i32)
            >= (MyBool::to_bool(LvalueRef::bind(&raw const (*__rhs))) as i32))
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(MyBool::to_bool(LvalueRef::bind(&raw const (*__lhs))) as i32),
            &(MyBool::to_bool(LvalueRef::bind(&raw const (*__rhs))) as i32),
        ))
    },
);
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Boolish {
    pub v: i32,
}
operators!(
    Boolish,
    equal = |__return, __lhs, __rhs| -> MyBool {
        __return.write(
            ({
                let _a: Boolish = (*__lhs);
                operator_eq_6(_a, (*__rhs))
            }),
        );
    },
    is_equal = |__lhs, __rhs| {
        {
            temporary!(__tmp_0: MyBool = ZeroInitialization::zero_init());
            MyBool::to_bool(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_0 = ({
                        let _a: Boolish = (*__lhs);
                        operator_eq_6(_a, (*__rhs))
                    })
                ))),
            ))
        }
    },
    less = |__return, __lhs, __rhs| -> MyBool {
        __return.write(
            ({
                let _a: Boolish = (*__lhs);
                operator_lt_7(_a, (*__rhs))
            }),
        );
    },
    is_less = |__lhs, __rhs| {
        {
            temporary!(__tmp_1: MyBool = ZeroInitialization::zero_init());
            MyBool::to_bool(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_1 = ({
                        let _a: Boolish = (*__lhs);
                        operator_lt_7(_a, (*__rhs))
                    })
                ))),
            ))
        }
    },
);
pub unsafe fn operator_eq_6(mut a: Boolish, mut b: Boolish) -> MyBool {
    return {
        let mut __v: MyBool = ZeroInitialization::zero_init();
        MyBool::constructor_1(&raw mut __v, ((a.v) == (b.v)));
        __v
    };
}
pub unsafe fn operator_lt_7(mut a: Boolish, mut b: Boolish) -> MyBool {
    return {
        let mut __v: MyBool = ZeroInitialization::zero_init();
        MyBool::constructor_1(&raw mut __v, ((a.v) < (b.v)));
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, DefaultInitializable, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, bool)]
pub struct RefBool {
    pub value: bool,
}
impl RefBool {
    pub unsafe fn constructor_1(this: *mut Self, mut v: bool) {
        (&raw mut (*this).value).write(v);
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const RefBool);
        return (*this).value;
    }
}
operators!(
    RefBool,
    is_equal = |__lhs, __rhs| {
        ((RefBool::to_bool(LvalueRef::bind(&raw const (*__lhs))) as i32)
            == (RefBool::to_bool(LvalueRef::bind(&raw const (*__rhs))) as i32))
    },
    is_not_equal = |__lhs, __rhs| {
        ((RefBool::to_bool(LvalueRef::bind(&raw const (*__lhs))) as i32)
            != (RefBool::to_bool(LvalueRef::bind(&raw const (*__rhs))) as i32))
    },
    is_less = |__lhs, __rhs| {
        ((RefBool::to_bool(LvalueRef::bind(&raw const (*__lhs))) as i32)
            < (RefBool::to_bool(LvalueRef::bind(&raw const (*__rhs))) as i32))
    },
    is_greater = |__lhs, __rhs| {
        ((RefBool::to_bool(LvalueRef::bind(&raw const (*__lhs))) as i32)
            > (RefBool::to_bool(LvalueRef::bind(&raw const (*__rhs))) as i32))
    },
    is_less_equal = |__lhs, __rhs| {
        ((RefBool::to_bool(LvalueRef::bind(&raw const (*__lhs))) as i32)
            <= (RefBool::to_bool(LvalueRef::bind(&raw const (*__rhs))) as i32))
    },
    is_greater_equal = |__lhs, __rhs| {
        ((RefBool::to_bool(LvalueRef::bind(&raw const (*__lhs))) as i32)
            >= (RefBool::to_bool(LvalueRef::bind(&raw const (*__rhs))) as i32))
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(RefBool::to_bool(LvalueRef::bind(&raw const (*__lhs))) as i32),
            &(RefBool::to_bool(LvalueRef::bind(&raw const (*__rhs))) as i32),
        ))
    },
);
pub static mut ref_true_8: std::cell::LazyCell<RefBool> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: RefBool = ZeroInitialization::zero_init();
        RefBool::constructor_1(&raw mut __v, true);
        __v
    }
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct RefInt {
    pub v: i32,
}
impl RefInt {
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<RefInt>>,
    ) -> LvalueRef<RefBool> {
        let this = (this.as_ptr() as *const RefInt);
        let _a0 = (_a0.as_ptr() as *const RefInt);
        return LvalueRef::bind(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ref_true_8)));
    }
}
operators!(
    RefInt,
    equal = |__return, __lhs, __rhs| -> LvalueRef<RefBool> {
        __return.write(LvalueRef::bind(
            &mut (*((RefInt::operator_eq(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            ))
            .as_ptr() as *mut RefBool)),
        ));
    },
    is_equal = |__lhs, __rhs| {
        RefBool::to_bool(LvalueRef::bind(
            &raw const (*((RefInt::operator_eq(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            ))
            .as_ptr() as *mut RefBool)),
        ))
    },
);
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: X = X { v: 1 };
    let mut b: X = X { v: 2 };
    let mut c: X = X { v: 1 };
    assert!(
        (({
            let _a: X = a;
            operator_eq_0(_a, c)
        }) == (2))
    );
    assert!(
        (({
            let _a: X = a;
            operator_eq_0(_a, b)
        }) == (0))
    );
    assert!(
        (({
            let _a: X = a;
            operator_ne_1(_a, b)
        }) == (3))
    );
    assert!(
        (({
            let _a: X = a;
            operator_lt_2(_a, b)
        }) == (4))
    );
    assert!(
        (({
            let _a: X = b;
            operator_gt_3(_a, a)
        }) == (5))
    );
    assert!(
        (({
            let _a: X = a;
            operator_le_4(_a, c)
        }) == (6))
    );
    assert!(
        (({
            let _a: X = a;
            operator_ge_5(_a, c)
        }) == (7))
    );
    let mut xs: [X; 3] = [X { v: 3 }, X { v: 1 }, X { v: 2 }];
    {
        temporary!(__tmp_2: *mut X = ZeroInitialization::zero_init());
        temporary!(__tmp_3: *mut X = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_2 = xs.as_mut_ptr()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_3 = xs.as_mut_ptr().offset((3) as isize)))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut X {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const X;
                let __b = __at(__y) as *const X;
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
        ((((xs[(0) as usize].v) == (1)) && ((xs[(1) as usize].v) == (2)))
            && ((xs[(2) as usize].v) == (3)))
    );
    let mut p: Custom = Custom { v: 5 };
    let mut q: Custom = Custom { v: 2 };
    let mut r: Result = Custom::operator_cmp(LvalueRef::bind(&raw const p), LvalueRef::bind(&q));
    assert!(((r.r) == (3)));
    let mut m: Mixed = Mixed { v: 4 };
    let mut n: Mixed = Mixed { v: 4 };
    assert!(((Mixed::operator_eq(LvalueRef::bind(&raw const m), LvalueRef::bind(&n),)) == (9)));
    assert!(
        (((Mixed::operator_cmp(LvalueRef::bind(&raw const m), LvalueRef::bind(&n),)).r) == (0))
    );
    let mut ms: [Mixed; 3] = [Mixed { v: 6 }, Mixed { v: 4 }, Mixed { v: 5 }];
    {
        temporary!(__tmp_4: *mut Mixed = ZeroInitialization::zero_init());
        temporary!(__tmp_5: *mut Mixed = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_4 = ms.as_mut_ptr()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_5 = ms.as_mut_ptr().offset((3) as isize)))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut Mixed {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const Mixed;
                let __b = __at(__y) as *const Mixed;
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
        ((((ms[(0) as usize].v) == (4)) && ((ms[(1) as usize].v) == (5)))
            && ((ms[(2) as usize].v) == (6)))
    );
    assert!(
        (({
            let _o: *const Mixed = &ms[(1) as usize];
            Mixed::operator_lt(
                LvalueRef::bind(&raw const ms[(0) as usize]),
                LvalueRef::bind(_o),
            )
        }) == (8))
    );
    let mut b1: Boolish = Boolish { v: 1 };
    let mut b2: Boolish = Boolish { v: 2 };
    {
        temporary!(__tmp_6: MyBool = ZeroInitialization::zero_init());
        assert!(
            (MyBool::to_bool(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_6 = ({
                        let _a: Boolish = b1;
                        operator_eq_6(_a, Boolish { v: 1 })
                    })
                )))
            ),))
        )
    };
    {
        temporary!(__tmp_7: MyBool = ZeroInitialization::zero_init());
        assert!(
            (!(MyBool::to_bool(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_7 = ({
                        let _a: Boolish = b2;
                        operator_lt_7(_a, b1)
                    })
                )))
            ),)))
        )
    };
    let mut lt: MyBool = ({
        let _a: Boolish = b1;
        operator_lt_7(_a, b2)
    });
    assert!((lt.value));
    let mut bs: [Boolish; 3] = [Boolish { v: 3 }, Boolish { v: 1 }, Boolish { v: 2 }];
    {
        temporary!(__tmp_8: *mut Boolish = ZeroInitialization::zero_init());
        temporary!(__tmp_9: *mut Boolish = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_8 = bs.as_mut_ptr()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_9 = bs.as_mut_ptr().offset((3) as isize)))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut Boolish {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const Boolish;
                let __b = __at(__y) as *const Boolish;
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
        ((((bs[(0) as usize].v) == (1)) && ((bs[(1) as usize].v) == (2)))
            && ((bs[(2) as usize].v) == (3)))
    );
    let mut ri1: RefInt = RefInt { v: 1 };
    let mut ri2: RefInt = RefInt { v: 2 };
    assert!(
        (RefBool::to_bool(LvalueRef::bind(
            &raw const (*((RefInt::operator_eq(
                LvalueRef::bind(&raw const ri1),
                LvalueRef::bind(&ri2),
            ))
            .as_ptr() as *mut RefBool))
        ),))
    );
    let mut ris: [RefInt; 2] = [RefInt { v: 1 }, RefInt { v: 2 }];
    {
        temporary!(__tmp_10: *mut RefInt = ZeroInitialization::zero_init());
        temporary!(__tmp_11: *mut RefInt = ZeroInitialization::zero_init());
        assert!(
            (({
                let mut __v: *mut RefInt = ZeroInitialization::zero_init();
                {
                    let __it = (temporary!(__tmp_10 = ris.as_mut_ptr()))
                        .bind_parameter_object()
                        .as_ptr();
                    let __last = (temporary!(__tmp_11 = ris.as_mut_ptr().offset((2) as isize)))
                        .bind_parameter_object()
                        .as_ptr();
                    while NotEqualComparable::is_not_equal(
                        __it.bind_lvalue_const(),
                        __last.bind_lvalue_const(),
                    ) && !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection(__it.bind_lvalue_const())
                            .as_ptr()
                            .bind_lvalue_const(),
                        (&(ri2)).bind_lvalue_const(),
                    ) {
                        PrefixIncrement::prefix_increment(__it.bind_lvalue());
                    }
                    MoveConstructible::move_constructor((&raw mut __v), __it.bind_rvalue());
                };
                __v
            }) == (ris.as_mut_ptr()))
        )
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const ref_true_8);
}
