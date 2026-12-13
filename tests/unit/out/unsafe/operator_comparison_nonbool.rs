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
    pub unsafe fn operator_cmp(this: *const Self, o: *const Custom) -> Result {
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
    pub unsafe fn operator_cmp(this: *const Self, o: *const Mixed) -> Result {
        return Result {
            r: (((*this).v) - ((*o).v)),
        };
    }
    pub unsafe fn operator_lt(this: *const Self, o: *const Mixed) -> i32 {
        return if (((*this).v) < ((*o).v)) { 8 } else { 0 };
    }
    pub unsafe fn operator_eq(this: *const Self, o: *const Mixed) -> i32 {
        return if (((*this).v) == ((*o).v)) { 9 } else { 0 };
    }
}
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
    pub unsafe fn to_bool(this: *const Self) -> bool {
        return (*this).value;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Boolish {
    pub v: i32,
}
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
    pub unsafe fn to_bool(this: *const Self) -> bool {
        return (*this).value;
    }
}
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
    pub unsafe fn operator_eq(this: *const Self, _a0: *const RefInt) -> *mut RefBool {
        return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ref_true_8));
    }
}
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
        temporary!(__tmp_0: *mut X = ZeroInitialization::zero_init());
        temporary!(__tmp_1: *mut X = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_0 = xs.as_mut_ptr()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_1 = xs.as_mut_ptr().offset((3) as isize)))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut X {
                ({
                    let mut __r: <*mut X as Subscripting<isize>>::SubscriptingResult =
                        ZeroInitialization::zero_init();
                    Subscripting::subscripting(
                        &raw mut __r,
                        __first.bind_lvalue_const(),
                        (&__i).bind_lvalue_const(),
                    );
                    __r
                })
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
        (((xs[(0) as usize].v) == (1)) && ((xs[(1) as usize].v) == (2)))
            && ((xs[(2) as usize].v) == (3))
    );
    let mut p: Custom = Custom { v: 5 };
    let mut q: Custom = Custom { v: 2 };
    let mut r: Result = Custom::operator_cmp(&raw const p, &q);
    assert!(((r.r) == (3)));
    let mut m: Mixed = Mixed { v: 4 };
    let mut n: Mixed = Mixed { v: 4 };
    assert!(((Mixed::operator_eq(&raw const m, &n,)) == (9)));
    assert!((((Mixed::operator_cmp(&raw const m, &n,)).r) == (0)));
    let mut ms: [Mixed; 3] = [Mixed { v: 6 }, Mixed { v: 4 }, Mixed { v: 5 }];
    {
        temporary!(__tmp_2: *mut Mixed = ZeroInitialization::zero_init());
        temporary!(__tmp_3: *mut Mixed = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_2 = ms.as_mut_ptr()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_3 = ms.as_mut_ptr().offset((3) as isize)))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut Mixed {
                ({
                    let mut __r: <*mut Mixed as Subscripting<isize>>::SubscriptingResult =
                        ZeroInitialization::zero_init();
                    Subscripting::subscripting(
                        &raw mut __r,
                        __first.bind_lvalue_const(),
                        (&__i).bind_lvalue_const(),
                    );
                    __r
                })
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
        (((ms[(0) as usize].v) == (4)) && ((ms[(1) as usize].v) == (5)))
            && ((ms[(2) as usize].v) == (6))
    );
    assert!(
        (({
            let _o: *const Mixed = &ms[(1) as usize];
            Mixed::operator_lt(&raw const ms[(0) as usize], _o)
        }) == (8))
    );
    let mut b1: Boolish = Boolish { v: 1 };
    let mut b2: Boolish = Boolish { v: 2 };
    {
        temporary!(__tmp_4: MyBool = ZeroInitialization::zero_init());
        assert!(MyBool::to_bool(
            &(*(temporary!(
                __tmp_4 = ({
                    let _a: Boolish = b1;
                    operator_eq_6(_a, Boolish { v: 1 })
                })
            ))),
        ))
    };
    {
        temporary!(__tmp_5: MyBool = ZeroInitialization::zero_init());
        assert!(
            !(MyBool::to_bool(
                &(*(temporary!(
                    __tmp_5 = ({
                        let _a: Boolish = b2;
                        operator_lt_7(_a, b1)
                    })
                ))),
            ))
        )
    };
    let mut lt: MyBool = ({
        let _a: Boolish = b1;
        operator_lt_7(_a, b2)
    });
    assert!(lt.value);
    let mut bs: [Boolish; 3] = [Boolish { v: 3 }, Boolish { v: 1 }, Boolish { v: 2 }];
    {
        temporary!(__tmp_6: *mut Boolish = ZeroInitialization::zero_init());
        temporary!(__tmp_7: *mut Boolish = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_6 = bs.as_mut_ptr()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_7 = bs.as_mut_ptr().offset((3) as isize)))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut Boolish {
                ({
                    let mut __r: <*mut Boolish as Subscripting<isize>>::SubscriptingResult =
                        ZeroInitialization::zero_init();
                    Subscripting::subscripting(
                        &raw mut __r,
                        __first.bind_lvalue_const(),
                        (&__i).bind_lvalue_const(),
                    );
                    __r
                })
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
        (((bs[(0) as usize].v) == (1)) && ((bs[(1) as usize].v) == (2)))
            && ((bs[(2) as usize].v) == (3))
    );
    let mut ri1: RefInt = RefInt { v: 1 };
    let mut ri2: RefInt = RefInt { v: 2 };
    assert!(RefBool::to_bool(
        &raw const (*RefInt::operator_eq(&raw const ri1, &ri2,)),
    ));
    let mut ris: [RefInt; 2] = [RefInt { v: 1 }, RefInt { v: 2 }];
    {
        temporary!(__tmp_8: *mut RefInt = ZeroInitialization::zero_init());
        temporary!(__tmp_9: *mut RefInt = ZeroInitialization::zero_init());
        assert!(
            (({
                let mut __v: *mut RefInt = ZeroInitialization::zero_init();
                {
                    let __it = (temporary!(__tmp_8 = ris.as_mut_ptr()))
                        .bind_parameter_object()
                        .as_ptr();
                    let __last = (temporary!(__tmp_9 = ris.as_mut_ptr().offset((2) as isize)))
                        .bind_parameter_object()
                        .as_ptr();
                    while NotEqualComparable::is_not_equal(
                        __it.bind_lvalue_const(),
                        __last.bind_lvalue_const(),
                    ) && !<RefInt as Cpp17EqualityComparable<_, _>>::is_equal(
                        {
                            let mut __r: <*mut RefInt as Indirection>::IndirectionResult =
                                ZeroInitialization::zero_init();
                            Indirection::indirection(&raw mut __r, __it.bind_lvalue_const());
                            __r
                        },
                        (&ri2).bind_lvalue_const(),
                    ) {
                        let mut __r: <*mut RefInt as PrefixIncrement>::PrefixIncrementResult =
                            ZeroInitialization::zero_init();
                        PrefixIncrement::prefix_increment(&raw mut __r, __it.bind_lvalue());
                    }
                    MoveConstructible::move_constructor((&raw mut __v), __it.bind_rvalue());
                };
                __v
            }) == (ris.as_mut_ptr()))
        )
    };
    return 0;
}
impl LessThanComparable<X, LvalueRef<Const<X>>, LvalueRef<Const<X>>> for X {
    type Result = i32;
    unsafe fn less(__return: *mut i32, a: LvalueRef<Const<X>>, b: LvalueRef<Const<X>>) {
        let a = (a.as_ptr() as *const X);
        let b = (b.as_ptr() as *const X);
        __return.write(
            ({
                let _a: X = (*a);
                operator_lt_2(_a, (*b))
            }),
        );
    }
    unsafe fn is_less(a: LvalueRef<Const<X>>, b: LvalueRef<Const<X>>) -> bool {
        let a = (a.as_ptr() as *const X);
        let b = (b.as_ptr() as *const X);
        {
            temporary!(__tmp_10: i32 = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_10 = ({
                            let _a: X = (*a);
                            operator_lt_2(_a, (*b))
                        })
                    );
                    <i32 as ConvertibleTo<_>>::convert(&raw mut __v, RvalueRef::bind(&mut __tmp_10))
                });
                __v
            }
        }
    }
}
impl LessThanComparable<Mixed, LvalueRef<Const<Mixed>>, LvalueRef<Const<Mixed>>> for Mixed {
    type Result = i32;
    unsafe fn less(__return: *mut i32, a: LvalueRef<Const<Mixed>>, b: LvalueRef<Const<Mixed>>) {
        let a = (a.as_ptr() as *const Mixed);
        let b = (b.as_ptr() as *const Mixed);
        __return.write(Mixed::operator_lt(&raw const (*a), b));
    }
    unsafe fn is_less(a: LvalueRef<Const<Mixed>>, b: LvalueRef<Const<Mixed>>) -> bool {
        let a = (a.as_ptr() as *const Mixed);
        let b = (b.as_ptr() as *const Mixed);
        {
            temporary!(__tmp_11: i32 = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(__tmp_11 = Mixed::operator_lt(&raw const (*a), b,));
                    <i32 as ConvertibleTo<_>>::convert(&raw mut __v, RvalueRef::bind(&mut __tmp_11))
                });
                __v
            }
        }
    }
}
impl LessThanComparable<Boolish, LvalueRef<Const<Boolish>>, LvalueRef<Const<Boolish>>> for Boolish {
    type Result = MyBool;
    unsafe fn less(
        __return: *mut MyBool,
        a: LvalueRef<Const<Boolish>>,
        b: LvalueRef<Const<Boolish>>,
    ) {
        let a = (a.as_ptr() as *const Boolish);
        let b = (b.as_ptr() as *const Boolish);
        __return.write(
            ({
                let _a: Boolish = (*a);
                operator_lt_7(_a, (*b))
            }),
        );
    }
    unsafe fn is_less(a: LvalueRef<Const<Boolish>>, b: LvalueRef<Const<Boolish>>) -> bool {
        let a = (a.as_ptr() as *const Boolish);
        let b = (b.as_ptr() as *const Boolish);
        {
            temporary!(__tmp_12: MyBool = ZeroInitialization::zero_init());
            {
                let mut __v: bool = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_12 = ({
                            let _a: Boolish = (*a);
                            operator_lt_7(_a, (*b))
                        })
                    );
                    <MyBool as ConvertibleTo<_>>::convert(
                        &raw mut __v,
                        RvalueRef::bind(&mut __tmp_12),
                    )
                });
                __v
            }
        }
    }
}
impl Cpp17EqualityComparable<RefInt, LvalueRef<RefInt>, LvalueRef<Const<RefInt>>> for RefInt {
    type EqualResult = LvalueRef<RefBool>;
    unsafe fn equal(
        __return: *mut LvalueRef<RefBool>,
        a: LvalueRef<RefInt>,
        b: LvalueRef<Const<RefInt>>,
    ) {
        let a = (a.as_ptr() as *mut RefInt);
        let b = (b.as_ptr() as *const RefInt);
        __return.write(LvalueRef::bind(
            &mut (*RefInt::operator_eq(&raw const (*a), b)),
        ));
    }
    unsafe fn is_equal(a: LvalueRef<RefInt>, b: LvalueRef<Const<RefInt>>) -> bool {
        let a = (a.as_ptr() as *mut RefInt);
        let b = (b.as_ptr() as *const RefInt);
        {
            let mut __v: bool = ZeroInitialization::zero_init();
            <RefBool as ConvertibleTo<_>>::convert(
                &raw mut __v,
                RvalueRef::bind(&mut (*RefInt::operator_eq(&raw const (*a), b))),
            );
            __v
        }
    }
}
impl ConvertibleTo<bool> for MyBool {
    unsafe fn convert(__return: *mut bool, from: RvalueRef<MyBool>) {
        let from = (from.as_ptr() as *mut MyBool);
        __return.write(MyBool::to_bool(&(*from)));
    }
}
impl ConvertibleTo<bool> for RefBool {
    unsafe fn convert(__return: *mut bool, from: RvalueRef<RefBool>) {
        let from = (from.as_ptr() as *mut RefBool);
        __return.write(RefBool::to_bool(&(*from)));
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const ref_true_8);
}
