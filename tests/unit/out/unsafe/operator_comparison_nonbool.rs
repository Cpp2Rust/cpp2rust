extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct X {
    pub v: i32,
}
impl Cpp17EqualityComparableUnsafe for X {
    comparison_unsafe!(
        Cpp17EqualityComparableUnsafe,
        equal,
        is_equal,
        EqualResult = i32,
        X,
        |__return, __lhs, __rhs| {
            __return.write(
                (unsafe {
                    let _a: X = (*__lhs);
                    operator_eq_0(_a, (*__rhs))
                }),
            );
        },
        |__lhs, __rhs| {
            ((unsafe {
                let _a: X = (*__lhs);
                operator_eq_0(_a, (*__rhs))
            }) != 0)
        }
    );
}
impl WeaklyEqualityComparableWithUnsafe for X {
    comparison_unsafe!(
        WeaklyEqualityComparableWithUnsafe,
        not_equal,
        is_not_equal,
        NotEqualResult = i32,
        X,
        |__return, __lhs, __rhs| {
            __return.write(
                (unsafe {
                    let _a: X = (*__lhs);
                    operator_ne_1(_a, (*__rhs))
                }),
            );
        },
        |__lhs, __rhs| {
            ((unsafe {
                let _a: X = (*__lhs);
                operator_ne_1(_a, (*__rhs))
            }) != 0)
        }
    );
}
impl LessThanComparableUnsafe for X {
    comparison_unsafe!(
        LessThanComparableUnsafe,
        less,
        is_less,
        Result = i32,
        X,
        |__return, __lhs, __rhs| {
            __return.write(
                (unsafe {
                    let _a: X = (*__lhs);
                    operator_lt_2(_a, (*__rhs))
                }),
            );
        },
        |__lhs, __rhs| {
            ((unsafe {
                let _a: X = (*__lhs);
                operator_lt_2(_a, (*__rhs))
            }) != 0)
        }
    );
}
impl PartiallyOrderedWithUnsafe for X {
    comparison_unsafe!(
        PartiallyOrderedWithUnsafe,
        less,
        is_less,
        LessResult = i32,
        X,
        |__return, __lhs, __rhs| {
            __return.write(
                (unsafe {
                    let _a: X = (*__lhs);
                    operator_lt_2(_a, (*__rhs))
                }),
            );
        },
        |__lhs, __rhs| {
            ((unsafe {
                let _a: X = (*__lhs);
                operator_lt_2(_a, (*__rhs))
            }) != 0)
        }
    );
    comparison_unsafe!(
        PartiallyOrderedWithUnsafe,
        greater,
        is_greater,
        GreaterResult = i32,
        X,
        |__return, __lhs, __rhs| {
            __return.write(
                (unsafe {
                    let _a: X = (*__lhs);
                    operator_gt_3(_a, (*__rhs))
                }),
            );
        },
        |__lhs, __rhs| {
            ((unsafe {
                let _a: X = (*__lhs);
                operator_gt_3(_a, (*__rhs))
            }) != 0)
        }
    );
    comparison_unsafe!(
        PartiallyOrderedWithUnsafe,
        less_equal,
        is_less_equal,
        LessEqualResult = i32,
        X,
        |__return, __lhs, __rhs| {
            __return.write(
                (unsafe {
                    let _a: X = (*__lhs);
                    operator_le_4(_a, (*__rhs))
                }),
            );
        },
        |__lhs, __rhs| {
            ((unsafe {
                let _a: X = (*__lhs);
                operator_le_4(_a, (*__rhs))
            }) != 0)
        }
    );
    comparison_unsafe!(
        PartiallyOrderedWithUnsafe,
        greater_equal,
        is_greater_equal,
        GreaterEqualResult = i32,
        X,
        |__return, __lhs, __rhs| {
            __return.write(
                (unsafe {
                    let _a: X = (*__lhs);
                    operator_ge_5(_a, (*__rhs))
                }),
            );
        },
        |__lhs, __rhs| {
            ((unsafe {
                let _a: X = (*__lhs);
                operator_ge_5(_a, (*__rhs))
            }) != 0)
        }
    );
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
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct Result {
    pub r: i32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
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
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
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
impl Cpp17EqualityComparableUnsafe for Mixed {
    comparison_unsafe!(
        Cpp17EqualityComparableUnsafe,
        equal,
        is_equal,
        EqualResult = i32,
        Mixed,
        |__return, __lhs, __rhs| {
            __return.write((unsafe { Mixed::operator_eq(&raw const (*__lhs), __rhs) }));
        },
        |__lhs, __rhs| { ((unsafe { Mixed::operator_eq(&raw const (*__lhs), __rhs,) }) != 0) }
    );
}
impl LessThanComparableUnsafe for Mixed {
    comparison_unsafe!(
        LessThanComparableUnsafe,
        less,
        is_less,
        Result = i32,
        Mixed,
        |__return, __lhs, __rhs| {
            __return.write((unsafe { Mixed::operator_lt(&raw const (*__lhs), __rhs) }));
        },
        |__lhs, __rhs| { ((unsafe { Mixed::operator_lt(&raw const (*__lhs), __rhs,) }) != 0) }
    );
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[constructor(constructor_1, explicit, bool)]
#[conversion_function(to_bool, LvalueRefUnsafe<Const<MyBool >>, bool )]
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
impl Cpp17EqualityComparableUnsafe for MyBool {
    comparison_unsafe!(
        Cpp17EqualityComparableUnsafe,
        equal,
        is_equal,
        EqualResult = bool,
        MyBool,
        |__lhs, __rhs| {
            (((unsafe { MyBool::to_bool(&raw const (*__lhs)) }) as i32)
                == ((unsafe { MyBool::to_bool(&raw const (*__rhs)) }) as i32))
        }
    );
}
impl WeaklyEqualityComparableWithUnsafe for MyBool {
    comparison_unsafe!(
        WeaklyEqualityComparableWithUnsafe,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        MyBool,
        |__lhs, __rhs| {
            (((unsafe { MyBool::to_bool(&raw const (*__lhs)) }) as i32)
                != ((unsafe { MyBool::to_bool(&raw const (*__rhs)) }) as i32))
        }
    );
}
impl LessThanComparableUnsafe for MyBool {
    comparison_unsafe!(
        LessThanComparableUnsafe,
        less,
        is_less,
        Result = bool,
        MyBool,
        |__lhs, __rhs| {
            (((unsafe { MyBool::to_bool(&raw const (*__lhs)) }) as i32)
                < ((unsafe { MyBool::to_bool(&raw const (*__rhs)) }) as i32))
        }
    );
}
impl PartiallyOrderedWithUnsafe for MyBool {
    comparison_unsafe!(
        PartiallyOrderedWithUnsafe,
        less,
        is_less,
        LessResult = bool,
        MyBool,
        |__lhs, __rhs| {
            (((unsafe { MyBool::to_bool(&raw const (*__lhs)) }) as i32)
                < ((unsafe { MyBool::to_bool(&raw const (*__rhs)) }) as i32))
        }
    );
    comparison_unsafe!(
        PartiallyOrderedWithUnsafe,
        greater,
        is_greater,
        GreaterResult = bool,
        MyBool,
        |__lhs, __rhs| {
            (((unsafe { MyBool::to_bool(&raw const (*__lhs)) }) as i32)
                > ((unsafe { MyBool::to_bool(&raw const (*__rhs)) }) as i32))
        }
    );
    comparison_unsafe!(
        PartiallyOrderedWithUnsafe,
        less_equal,
        is_less_equal,
        LessEqualResult = bool,
        MyBool,
        |__lhs, __rhs| {
            (((unsafe { MyBool::to_bool(&raw const (*__lhs)) }) as i32)
                <= ((unsafe { MyBool::to_bool(&raw const (*__rhs)) }) as i32))
        }
    );
    comparison_unsafe!(
        PartiallyOrderedWithUnsafe,
        greater_equal,
        is_greater_equal,
        GreaterEqualResult = bool,
        MyBool,
        |__lhs, __rhs| {
            (((unsafe { MyBool::to_bool(&raw const (*__lhs)) }) as i32)
                >= ((unsafe { MyBool::to_bool(&raw const (*__rhs)) }) as i32))
        }
    );
}
impl ThreeWayComparableUnsafe for MyBool {
    comparison_unsafe!(
        ThreeWayComparableUnsafe,
        three_way,
        Category = libcc2rs::StrongOrdering,
        |__lhs, __rhs| {
            libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
                &((unsafe { MyBool::to_bool(&raw const (*__lhs)) }) as i32),
                &((unsafe { MyBool::to_bool(&raw const (*__rhs)) }) as i32),
            ))
        }
    );
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct Boolish {
    pub v: i32,
}
impl Cpp17EqualityComparableUnsafe for Boolish {
    comparison_unsafe!(
        Cpp17EqualityComparableUnsafe,
        equal,
        is_equal,
        EqualResult = MyBool,
        Boolish,
        |__return, __lhs, __rhs| {
            __return.write(
                (unsafe {
                    let _a: Boolish = (*__lhs);
                    operator_eq_6(_a, (*__rhs))
                }),
            );
        },
        |__lhs, __rhs| {
            (unsafe {
                MyBool::to_bool(
                    &(unsafe {
                        let _a: Boolish = (*__lhs);
                        operator_eq_6(_a, (*__rhs))
                    }),
                )
            })
        }
    );
}
impl LessThanComparableUnsafe for Boolish {
    comparison_unsafe!(
        LessThanComparableUnsafe,
        less,
        is_less,
        Result = MyBool,
        Boolish,
        |__return, __lhs, __rhs| {
            __return.write(
                (unsafe {
                    let _a: Boolish = (*__lhs);
                    operator_lt_7(_a, (*__rhs))
                }),
            );
        },
        |__lhs, __rhs| {
            (unsafe {
                MyBool::to_bool(
                    &(unsafe {
                        let _a: Boolish = (*__lhs);
                        operator_lt_7(_a, (*__rhs))
                    }),
                )
            })
        }
    );
}
pub unsafe fn operator_eq_6(mut a: Boolish, mut b: Boolish) -> MyBool {
    return {
        let mut __v: MyBool = ZeroInitializationUnsafe::zero_init();
        MyBool::constructor_1(&raw mut __v, ((a.v) == (b.v)));
        __v
    };
}
pub unsafe fn operator_lt_7(mut a: Boolish, mut b: Boolish) -> MyBool {
    return {
        let mut __v: MyBool = ZeroInitializationUnsafe::zero_init();
        MyBool::constructor_1(&raw mut __v, ((a.v) < (b.v)));
        __v
    };
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    MemberwiseUnsafe,
    MoveAssignableUnsafe,
    Default,
)]
#[memberwise(copy_assign)]
#[derive(ConversionsUnsafe)]
#[constructor(constructor_1, explicit, bool)]
#[conversion_function(to_bool, LvalueRefUnsafe<Const<RefBool >>, bool )]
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
impl Cpp17EqualityComparableUnsafe for RefBool {
    comparison_unsafe!(
        Cpp17EqualityComparableUnsafe,
        equal,
        is_equal,
        EqualResult = bool,
        RefBool,
        |__lhs, __rhs| {
            (((unsafe { RefBool::to_bool(&raw const (*__lhs)) }) as i32)
                == ((unsafe { RefBool::to_bool(&raw const (*__rhs)) }) as i32))
        }
    );
}
impl WeaklyEqualityComparableWithUnsafe for RefBool {
    comparison_unsafe!(
        WeaklyEqualityComparableWithUnsafe,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        RefBool,
        |__lhs, __rhs| {
            (((unsafe { RefBool::to_bool(&raw const (*__lhs)) }) as i32)
                != ((unsafe { RefBool::to_bool(&raw const (*__rhs)) }) as i32))
        }
    );
}
impl LessThanComparableUnsafe for RefBool {
    comparison_unsafe!(
        LessThanComparableUnsafe,
        less,
        is_less,
        Result = bool,
        RefBool,
        |__lhs, __rhs| {
            (((unsafe { RefBool::to_bool(&raw const (*__lhs)) }) as i32)
                < ((unsafe { RefBool::to_bool(&raw const (*__rhs)) }) as i32))
        }
    );
}
impl PartiallyOrderedWithUnsafe for RefBool {
    comparison_unsafe!(
        PartiallyOrderedWithUnsafe,
        less,
        is_less,
        LessResult = bool,
        RefBool,
        |__lhs, __rhs| {
            (((unsafe { RefBool::to_bool(&raw const (*__lhs)) }) as i32)
                < ((unsafe { RefBool::to_bool(&raw const (*__rhs)) }) as i32))
        }
    );
    comparison_unsafe!(
        PartiallyOrderedWithUnsafe,
        greater,
        is_greater,
        GreaterResult = bool,
        RefBool,
        |__lhs, __rhs| {
            (((unsafe { RefBool::to_bool(&raw const (*__lhs)) }) as i32)
                > ((unsafe { RefBool::to_bool(&raw const (*__rhs)) }) as i32))
        }
    );
    comparison_unsafe!(
        PartiallyOrderedWithUnsafe,
        less_equal,
        is_less_equal,
        LessEqualResult = bool,
        RefBool,
        |__lhs, __rhs| {
            (((unsafe { RefBool::to_bool(&raw const (*__lhs)) }) as i32)
                <= ((unsafe { RefBool::to_bool(&raw const (*__rhs)) }) as i32))
        }
    );
    comparison_unsafe!(
        PartiallyOrderedWithUnsafe,
        greater_equal,
        is_greater_equal,
        GreaterEqualResult = bool,
        RefBool,
        |__lhs, __rhs| {
            (((unsafe { RefBool::to_bool(&raw const (*__lhs)) }) as i32)
                >= ((unsafe { RefBool::to_bool(&raw const (*__rhs)) }) as i32))
        }
    );
}
impl ThreeWayComparableUnsafe for RefBool {
    comparison_unsafe!(
        ThreeWayComparableUnsafe,
        three_way,
        Category = libcc2rs::StrongOrdering,
        |__lhs, __rhs| {
            libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
                &((unsafe { RefBool::to_bool(&raw const (*__lhs)) }) as i32),
                &((unsafe { RefBool::to_bool(&raw const (*__rhs)) }) as i32),
            ))
        }
    );
}
pub static mut ref_true_8: std::cell::LazyCell<RefBool> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: RefBool = ZeroInitializationUnsafe::zero_init();
        RefBool::constructor_1(&raw mut __v, true);
        __v
    }
});
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct RefInt {
    pub v: i32,
}
impl RefInt {
    pub unsafe fn operator_eq(this: *const Self, _a0: *const RefInt) -> *mut RefBool {
        return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ref_true_8));
    }
}
impl Cpp17EqualityComparableUnsafe for RefInt {
    comparison_unsafe! ( Cpp17EqualityComparableUnsafe , equal , is_equal , EqualResult = LvalueRefUnsafe<RefBool > , RefInt , |__return, __lhs, __rhs| { __return .write ( LvalueRefUnsafe ::bind ( & mut ( * ( unsafe { RefInt :: operator_eq ( &raw const ( * __lhs ) , __rhs , ) } ) ) ) ) ;
} , |__lhs, __rhs| { ( unsafe { RefBool :: to_bool ( &raw const ( * ( unsafe { RefInt :: operator_eq ( &raw const ( * __lhs ) , __rhs , ) } ) ) , ) } ) } );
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
        ((unsafe {
            let _a: X = a;
            operator_eq_0(_a, c)
        }) == (2))
    );
    assert!(
        ((unsafe {
            let _a: X = a;
            operator_eq_0(_a, b)
        }) == (0))
    );
    assert!(
        ((unsafe {
            let _a: X = a;
            operator_ne_1(_a, b)
        }) == (3))
    );
    assert!(
        ((unsafe {
            let _a: X = a;
            operator_lt_2(_a, b)
        }) == (4))
    );
    assert!(
        ((unsafe {
            let _a: X = b;
            operator_gt_3(_a, a)
        }) == (5))
    );
    assert!(
        ((unsafe {
            let _a: X = a;
            operator_le_4(_a, c)
        }) == (6))
    );
    assert!(
        ((unsafe {
            let _a: X = a;
            operator_ge_5(_a, c)
        }) == (7))
    );
    let mut xs: [X; 3] = [X { v: 3 }, X { v: 1 }, X { v: 2 }];
    {
        let mut __tmp_0 = { xs.as_mut_ptr() };
        let __n = xs.as_mut_ptr().offset((3) as isize).iter_distance(&__tmp_0);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __tmp_0.iter_at(__x) as *const X;
            let __b = __tmp_0.iter_at(__y) as *const X;
            if <X as LessThanComparableUnsafe>::is_less(
                LvalueRefUnsafe::<Const<X>>::bind(__a),
                LvalueRefUnsafe::<Const<X>>::bind(__b),
            ) {
                std::cmp::Ordering::Less
            } else if <X as LessThanComparableUnsafe>::is_less(
                LvalueRefUnsafe::<Const<X>>::bind(__b),
                LvalueRefUnsafe::<Const<X>>::bind(__a),
            ) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        let __values: Vec<_> = __order
            .iter()
            .map(|&__i| std::ptr::read(__tmp_0.iter_at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__tmp_0.iter_at(__i), __v);
        }
    };
    assert!(
        (((xs[(0) as usize].v) == (1)) && ((xs[(1) as usize].v) == (2)))
            && ((xs[(2) as usize].v) == (3))
    );
    let mut p: Custom = Custom { v: 5 };
    let mut q: Custom = Custom { v: 2 };
    let mut r: Result = (unsafe { Custom::operator_cmp(&raw const p, &q) });
    assert!(((r.r) == (3)));
    let mut m: Mixed = Mixed { v: 4 };
    let mut n: Mixed = Mixed { v: 4 };
    assert!(((unsafe { Mixed::operator_eq(&raw const m, &n,) }) == (9)));
    assert!((((unsafe { Mixed::operator_cmp(&raw const m, &n,) }).r) == (0)));
    let mut ms: [Mixed; 3] = [Mixed { v: 6 }, Mixed { v: 4 }, Mixed { v: 5 }];
    {
        let mut __tmp_1 = { ms.as_mut_ptr() };
        let __n = ms.as_mut_ptr().offset((3) as isize).iter_distance(&__tmp_1);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __tmp_1.iter_at(__x) as *const Mixed;
            let __b = __tmp_1.iter_at(__y) as *const Mixed;
            if <Mixed as LessThanComparableUnsafe>::is_less(
                LvalueRefUnsafe::<Const<Mixed>>::bind(__a),
                LvalueRefUnsafe::<Const<Mixed>>::bind(__b),
            ) {
                std::cmp::Ordering::Less
            } else if <Mixed as LessThanComparableUnsafe>::is_less(
                LvalueRefUnsafe::<Const<Mixed>>::bind(__b),
                LvalueRefUnsafe::<Const<Mixed>>::bind(__a),
            ) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        let __values: Vec<_> = __order
            .iter()
            .map(|&__i| std::ptr::read(__tmp_1.iter_at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__tmp_1.iter_at(__i), __v);
        }
    };
    assert!(
        (((ms[(0) as usize].v) == (4)) && ((ms[(1) as usize].v) == (5)))
            && ((ms[(2) as usize].v) == (6))
    );
    assert!(
        ((unsafe {
            let _o: *const Mixed = &ms[(1) as usize];
            Mixed::operator_lt(&raw const ms[(0) as usize], _o)
        }) == (8))
    );
    let mut b1: Boolish = Boolish { v: 1 };
    let mut b2: Boolish = Boolish { v: 2 };
    assert!(
        (unsafe {
            MyBool::to_bool(
                &(unsafe {
                    let _a: Boolish = b1;
                    operator_eq_6(_a, Boolish { v: 1 })
                }),
            )
        })
    );
    assert!(
        !(unsafe {
            MyBool::to_bool(
                &(unsafe {
                    let _a: Boolish = b2;
                    operator_lt_7(_a, b1)
                }),
            )
        })
    );
    let mut lt: MyBool = (unsafe {
        let _a: Boolish = b1;
        operator_lt_7(_a, b2)
    });
    assert!(lt.value);
    let mut bs: [Boolish; 3] = [Boolish { v: 3 }, Boolish { v: 1 }, Boolish { v: 2 }];
    {
        let mut __tmp_2 = { bs.as_mut_ptr() };
        let __n = bs.as_mut_ptr().offset((3) as isize).iter_distance(&__tmp_2);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __tmp_2.iter_at(__x) as *const Boolish;
            let __b = __tmp_2.iter_at(__y) as *const Boolish;
            if <Boolish as LessThanComparableUnsafe>::is_less(
                LvalueRefUnsafe::<Const<Boolish>>::bind(__a),
                LvalueRefUnsafe::<Const<Boolish>>::bind(__b),
            ) {
                std::cmp::Ordering::Less
            } else if <Boolish as LessThanComparableUnsafe>::is_less(
                LvalueRefUnsafe::<Const<Boolish>>::bind(__b),
                LvalueRefUnsafe::<Const<Boolish>>::bind(__a),
            ) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        let __values: Vec<_> = __order
            .iter()
            .map(|&__i| std::ptr::read(__tmp_2.iter_at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__tmp_2.iter_at(__i), __v);
        }
    };
    assert!(
        (((bs[(0) as usize].v) == (1)) && ((bs[(1) as usize].v) == (2)))
            && ((bs[(2) as usize].v) == (3))
    );
    let mut ri1: RefInt = RefInt { v: 1 };
    let mut ri2: RefInt = RefInt { v: 2 };
    assert!(
        (unsafe {
            RefBool::to_bool(&raw const (*(unsafe { RefInt::operator_eq(&raw const ri1, &ri2) })))
        })
    );
    let mut ris: [RefInt; 2] = [RefInt { v: 1 }, RefInt { v: 2 }];
    assert!(
        (({
            let mut __tmp_3 = { ris.as_mut_ptr().offset((2) as isize) };
            let mut __it = ris.as_mut_ptr();
            while <*mut RefInt as WeaklyEqualityComparableWithUnsafe>::is_not_equal(
                LvalueRefUnsafe::<Const<*mut RefInt>>::bind(&__it),
                LvalueRefUnsafe::<Const<*mut RefInt>>::bind(&__tmp_3),
            ) && !<RefInt as Cpp17EqualityComparableUnsafe<RefInt>>::is_equal(
                LvalueRefUnsafe::<Const<RefInt>>::bind(__it.iter_deref()),
                LvalueRefUnsafe::<Const<RefInt>>::bind(&ri2),
            ) {
                __it.iter_inc();
            }
            __it
        }) == (ris.as_mut_ptr()))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const ref_true_8);
}
