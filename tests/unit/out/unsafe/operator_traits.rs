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
pub struct Lt {
    pub v: i32,
}
impl Lt {
    pub unsafe fn operator_lt(this: *const Self, o: *const Lt) -> bool {
        return (((*this).v) < ((*o).v));
    }
}
operators!(
    Lt,
    is_less = |__lhs, __rhs| { Lt::operator_lt(&raw const (*__lhs), __rhs,) },
);
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
pub struct Eq {
    pub v: i32,
}
impl Eq {
    pub unsafe fn operator_eq(this: *const Self, o: *const Eq) -> bool {
        return (((*this).v) == ((*o).v));
    }
}
operators!(
    Eq,
    is_equal = |__lhs, __rhs| { Eq::operator_eq(&raw const (*__lhs), __rhs,) },
    is_not_equal = |__lhs, __rhs| { !(Eq::operator_eq(&raw const (*__lhs), __rhs,)) },
);
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
pub struct Cmp {
    pub v: i32,
}
impl Cmp {
    pub unsafe fn operator_cmp(this: *const Self, o: *const Cmp) -> libcc2rs::StrongOrdering {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*this).v), &((*o).v)));
    }
    pub unsafe fn operator_eq(this: *const Self, o: *const Cmp) -> bool {
        return (((*this).v) == ((*o).v));
    }
}
operators!(
    Cmp,
    is_equal = |__lhs, __rhs| { Cmp::operator_eq(&raw const (*__lhs), __rhs,) },
    is_not_equal = |__lhs, __rhs| { !(Cmp::operator_eq(&raw const (*__lhs), __rhs,)) },
    is_less = |__lhs, __rhs| { libcc2rs::is_lt(Cmp::operator_cmp(&raw const (*__lhs), __rhs,)) },
    is_greater = |__lhs, __rhs| { libcc2rs::is_gt(Cmp::operator_cmp(&raw const (*__lhs), __rhs,)) },
    is_less_equal =
        |__lhs, __rhs| { libcc2rs::is_lteq(Cmp::operator_cmp(&raw const (*__lhs), __rhs,)) },
    is_greater_equal =
        |__lhs, __rhs| { libcc2rs::is_gteq(Cmp::operator_cmp(&raw const (*__lhs), __rhs,)) },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        Cmp::operator_cmp(&raw const (*__lhs), __rhs)
    },
);
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
pub struct Free {
    pub v: i32,
}
operators!(
    Free,
    is_equal = |__lhs, __rhs| {
        ({
            let _a: *const Free = __lhs;
            operator_eq_0(_a, __rhs)
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            let _a: *const Free = __lhs;
            operator_eq_0(_a, __rhs)
        })
    },
    is_less = |__lhs, __rhs| {
        ({
            let _a: *const Free = __lhs;
            operator_lt_1(_a, __rhs)
        })
    },
);
pub unsafe fn operator_lt_1(a: *const Free, b: *const Free) -> bool {
    return (((*a).v) < ((*b).v));
}
pub unsafe fn operator_eq_0(a: *const Free, b: *const Free) -> bool {
    return (((*a).v) == ((*b).v));
}
pub unsafe fn operator_eq_2(a: *const Wrapped_int_, b: *const Wrapped_int_) -> bool {
    return (((*a).v) == ((*b).v));
}
pub unsafe fn operator_lt_3(a: *const Wrapped_int_, b: *const Wrapped_int_) -> bool {
    return (((*a).v) < ((*b).v));
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
pub struct Wrapped_int_ {
    pub v: i32,
}
operators!(
    Wrapped_int_,
    is_equal = |__lhs, __rhs| {
        ({
            let _a: *const Wrapped_int_ = __lhs;
            operator_eq_2(_a, __rhs)
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            let _a: *const Wrapped_int_ = __lhs;
            operator_eq_2(_a, __rhs)
        })
    },
    is_less = |__lhs, __rhs| {
        ({
            let _a: *const Wrapped_int_ = __lhs;
            operator_lt_3(_a, __rhs)
        })
    },
);
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut w: Wrapped_int_ = Wrapped_int_ { v: 2 };
    assert!(((w.v) == (2)));
    let mut lts: UnsafeCxxVector<Lt> = {
        let mut __v: UnsafeCxxVector<Lt, UnsafeCxxStdAllocator<Lt>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            (
                (&mut { UnsafeCxxInitializerList::new([Lt { v: 3 }, Lt { v: 1 }, Lt { v: 2 }]) })
                    .bind_parameter_object(),
            ),
        );
        __v
    };
    {
        let mut __tmp_0 = { UnsafeCxxVector::begin((&mut lts).bind_lvalue()) };
        object!(__distance, isize, |__this| Subtraction::subtraction(
            __this,
            (&UnsafeCxxVector::end((&mut lts).bind_lvalue())).bind_lvalue_const(),
            (&__tmp_0).bind_lvalue_const()
        ));
        let __n: isize = move_constructed(&raw mut __distance);
        let __at = |__i: isize| -> *mut Lt {
            Subscripting::subscripting((&__tmp_0).bind_lvalue_const(), (&__i).bind_lvalue_const())
                .as_ptr()
        };
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __at(__x) as *const Lt;
            let __b = __at(__y) as *const Lt;
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                std::cmp::Ordering::Less
            } else if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
            {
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
    };
    assert!(
        ((((*UnsafeCxxVector::element((&mut lts).bind_lvalue(), 0_usize)).v) == (1))
            && (((*UnsafeCxxVector::element((&mut lts).bind_lvalue(), 1_usize)).v) == (2)))
            && (((*UnsafeCxxVector::element((&mut lts).bind_lvalue(), 2_usize)).v) == (3))
    );
    let mut eqs: UnsafeCxxVector<Eq> = {
        let mut __v: UnsafeCxxVector<Eq, UnsafeCxxStdAllocator<Eq>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            (
                (&mut { UnsafeCxxInitializerList::new([Eq { v: 1 }, Eq { v: 2 }, Eq { v: 3 }]) })
                    .bind_parameter_object(),
            ),
        );
        __v
    };
    let mut two: Eq = Eq { v: 2 };
    let mut nine: Eq = Eq { v: 9 };
    assert!(
        (((*Indirection::indirection(
            (&mut {
                {
                    let mut __tmp_1 = { UnsafeCxxVector::begin((&mut eqs).bind_lvalue()) };
                    let mut __tmp_2 = { UnsafeCxxVector::end((&mut eqs).bind_lvalue()) };
                    let mut __it = (__tmp_1).clone();
                    while NotEqualComparable::is_not_equal(
                        (&__it).bind_lvalue_const(),
                        (&__tmp_2).bind_lvalue_const(),
                    ) && !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection((&__it).bind_lvalue_const())
                            .as_ptr()
                            .bind_lvalue_const(),
                        (&two).bind_lvalue_const(),
                    ) {
                        PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                    }
                    __it
                }
            })
                .bind_lvalue_const()
        )
        .as_ptr())
        .v) == (2))
    );
    assert!(Cpp17EqualityComparable::is_equal(
        (&mut {
            {
                let mut __tmp_4 = { UnsafeCxxVector::begin((&mut eqs).bind_lvalue()) };
                let mut __tmp_5 = { UnsafeCxxVector::end((&mut eqs).bind_lvalue()) };
                let mut __it = (__tmp_4).clone();
                while NotEqualComparable::is_not_equal(
                    (&__it).bind_lvalue_const(),
                    (&__tmp_5).bind_lvalue_const(),
                ) && !Cpp17EqualityComparable::is_equal(
                    Indirection::indirection((&__it).bind_lvalue_const())
                        .as_ptr()
                        .bind_lvalue_const(),
                    (&nine).bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                }
                __it
            }
        })
            .bind_lvalue_const(),
        (&mut { UnsafeCxxVector::end((&mut eqs).bind_lvalue()) }).bind_lvalue_const()
    ));
    let mut cmps: UnsafeCxxVector<Cmp> =
        {
            let mut __v: UnsafeCxxVector<Cmp, UnsafeCxxStdAllocator<Cmp>> =
                ZeroInitialization::zero_init();
            Constructor::constructor(
                &raw mut __v,
                ((&mut {
                    UnsafeCxxInitializerList::new([Cmp { v: 3 }, Cmp { v: 1 }, Cmp { v: 2 }])
                })
                    .bind_parameter_object(),),
            );
            __v
        };
    {
        let mut __tmp_7 = { UnsafeCxxVector::begin((&mut cmps).bind_lvalue()) };
        object!(__distance, isize, |__this| Subtraction::subtraction(
            __this,
            (&UnsafeCxxVector::end((&mut cmps).bind_lvalue())).bind_lvalue_const(),
            (&__tmp_7).bind_lvalue_const()
        ));
        let __n: isize = move_constructed(&raw mut __distance);
        let __at = |__i: isize| -> *mut Cmp {
            Subscripting::subscripting((&__tmp_7).bind_lvalue_const(), (&__i).bind_lvalue_const())
                .as_ptr()
        };
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __at(__x) as *const Cmp;
            let __b = __at(__y) as *const Cmp;
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                std::cmp::Ordering::Less
            } else if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
            {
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
    };
    assert!(
        (((*UnsafeCxxVector::element((&mut cmps).bind_lvalue(), 0_usize)).v) == (1))
            && (((*UnsafeCxxVector::element((&mut cmps).bind_lvalue(), 2_usize)).v) == (3))
    );
    let mut three: Cmp = Cmp { v: 3 };
    assert!(
        (((*Indirection::indirection(
            (&mut {
                {
                    let mut __tmp_8 = { UnsafeCxxVector::begin((&mut cmps).bind_lvalue()) };
                    let mut __tmp_9 = { UnsafeCxxVector::end((&mut cmps).bind_lvalue()) };
                    let mut __it = (__tmp_8).clone();
                    while NotEqualComparable::is_not_equal(
                        (&__it).bind_lvalue_const(),
                        (&__tmp_9).bind_lvalue_const(),
                    ) && !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection((&__it).bind_lvalue_const())
                            .as_ptr()
                            .bind_lvalue_const(),
                        (&three).bind_lvalue_const(),
                    ) {
                        PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                    }
                    __it
                }
            })
                .bind_lvalue_const()
        )
        .as_ptr())
        .v) == (3))
    );
    let mut frees: UnsafeCxxVector<Free> = {
        let mut __v: UnsafeCxxVector<Free, UnsafeCxxStdAllocator<Free>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            (
                (&mut { UnsafeCxxInitializerList::new([Free { v: 2 }, Free { v: 1 }]) })
                    .bind_parameter_object(),
            ),
        );
        __v
    };
    {
        let mut __tmp_10 = { UnsafeCxxVector::begin((&mut frees).bind_lvalue()) };
        object!(__distance, isize, |__this| Subtraction::subtraction(
            __this,
            (&UnsafeCxxVector::end((&mut frees).bind_lvalue())).bind_lvalue_const(),
            (&__tmp_10).bind_lvalue_const()
        ));
        let __n: isize = move_constructed(&raw mut __distance);
        let __at = |__i: isize| -> *mut Free {
            Subscripting::subscripting((&__tmp_10).bind_lvalue_const(), (&__i).bind_lvalue_const())
                .as_ptr()
        };
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __at(__x) as *const Free;
            let __b = __at(__y) as *const Free;
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                std::cmp::Ordering::Less
            } else if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
            {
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
    };
    assert!((((*UnsafeCxxVector::element((&mut frees).bind_lvalue(), 0_usize)).v) == (1)));
    let mut ftwo: Free = Free { v: 2 };
    assert!(
        (((*Indirection::indirection(
            (&mut {
                {
                    let mut __tmp_11 = { UnsafeCxxVector::begin((&mut frees).bind_lvalue()) };
                    let mut __tmp_12 = { UnsafeCxxVector::end((&mut frees).bind_lvalue()) };
                    let mut __it = (__tmp_11).clone();
                    while NotEqualComparable::is_not_equal(
                        (&__it).bind_lvalue_const(),
                        (&__tmp_12).bind_lvalue_const(),
                    ) && !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection((&__it).bind_lvalue_const())
                            .as_ptr()
                            .bind_lvalue_const(),
                        (&ftwo).bind_lvalue_const(),
                    ) {
                        PrefixIncrement::prefix_increment((&raw mut __it).bind_lvalue());
                    }
                    __it
                }
            })
                .bind_lvalue_const()
        )
        .as_ptr())
        .v) == (2))
    );
    let mut m: UnsafeMap<Lt, (Lt, i32)> = UnsafeMap::new();
    {
        let mut __tmp_13: Lt;
        (*{
            __tmp_13 = Lt { v: 2 };
            &raw mut (*m.subscript_move((&mut __tmp_13), |__k| cpp_move!(__k), || 0_i32))
        }) = 20
    };
    {
        let mut __tmp_14: Lt;
        (*{
            __tmp_14 = Lt { v: 1 };
            &raw mut (*m.subscript_move((&mut __tmp_14), |__k| cpp_move!(__k), || 0_i32))
        }) = 10
    };
    assert!(
        (((*Indirection::indirection((&mut { m.begin() }).bind_lvalue_const()).as_ptr()).1)
            == (10))
    );
    {
        let mut __tmp_15: Lt;
        assert!(
            ((*{
                __tmp_15 = Lt { v: 2 };
                &raw mut (*m.subscript_move((&mut __tmp_15), |__k| cpp_move!(__k), || 0_i32))
            }) == (20))
        )
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
