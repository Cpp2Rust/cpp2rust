#![feature(arbitrary_self_types, arbitrary_self_types_pointers)]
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
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_memberwise_in_declaration_order_Date {
    pub year: i32,
    pub month: i32,
    pub day: i32,
}
impl p1_memberwise_in_declaration_order_Date {
    pub unsafe fn operator_cmp(
        self: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<p1_memberwise_in_declaration_order_Date>>,
    ) -> libcc2rs::StrongOrdering {
        let this = (self.as_ptr() as *const p1_memberwise_in_declaration_order_Date);
        let _a0 = (_a0.as_ptr() as *const p1_memberwise_in_declaration_order_Date);
        {
            let mut cmp: libcc2rs::StrongOrdering =
                libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*this).year), &((*_a0).year)));
            if !(libcc2rs::is_eq((cmp))) {
                return cmp;
            }
        }
        {
            let mut cmp: libcc2rs::StrongOrdering = libcc2rs::StrongOrdering::from(
                std::cmp::Ord::cmp(&((*this).month), &((*_a0).month)),
            );
            if !(libcc2rs::is_eq((cmp))) {
                return cmp;
            }
        }
        {
            let mut cmp: libcc2rs::StrongOrdering =
                libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*this).day), &((*_a0).day)));
            if !(libcc2rs::is_eq((cmp))) {
                return cmp;
            }
        }
        return (libcc2rs::STRONG_ORDERING_EQUAL);
    }
    pub unsafe fn operator_eq(
        self: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<p1_memberwise_in_declaration_order_Date>>,
    ) -> bool {
        let this = (self.as_ptr() as *const p1_memberwise_in_declaration_order_Date);
        let _a0 = (_a0.as_ptr() as *const p1_memberwise_in_declaration_order_Date);
        return (((*this).year) == ((*_a0).year))
            && ((((*this).month) == ((*_a0).month)) && (((*this).day) == ((*_a0).day)));
    }
}
pub unsafe fn test_0() {
    let mut earlier: p1_memberwise_in_declaration_order_Date =
        p1_memberwise_in_declaration_order_Date {
            year: 2020,
            month: 5,
            day: 17,
        };
    let mut later_day: p1_memberwise_in_declaration_order_Date =
        p1_memberwise_in_declaration_order_Date {
            year: 2020,
            month: 5,
            day: 18,
        };
    let mut later_year: p1_memberwise_in_declaration_order_Date =
        p1_memberwise_in_declaration_order_Date {
            year: 2021,
            month: 1,
            day: 1,
        };
    assert!(
        (libcc2rs::is_lt(
            ((&raw const earlier)
                .bind_lvalue_const()
                .operator_cmp(LvalueRef::bind(&later_day),))
        ))
    );
    assert!(
        (libcc2rs::is_gt(
            ((&raw const later_year)
                .bind_lvalue_const()
                .operator_cmp(LvalueRef::bind(&later_day),))
        ))
    );
    assert!(
        (libcc2rs::is_eq(
            ({
                let _arg0: *const p1_memberwise_in_declaration_order_Date = &earlier;
                (&raw const earlier)
                    .bind_lvalue_const()
                    .operator_cmp(LvalueRef::bind(_arg0))
            })
        ))
    );
    assert!(
        (libcc2rs::is_lt(
            ((&raw const earlier)
                .bind_lvalue_const()
                .operator_cmp(LvalueRef::bind(&later_day),))
        ))
    );
    assert!(
        (libcc2rs::is_gt(
            ((&raw const later_year)
                .bind_lvalue_const()
                .operator_cmp(LvalueRef::bind(&earlier),))
        ))
    );
    assert!(
        (libcc2rs::is_lteq(
            ({
                let _arg0: *const p1_memberwise_in_declaration_order_Date = &earlier;
                (&raw const earlier)
                    .bind_lvalue_const()
                    .operator_cmp(LvalueRef::bind(_arg0))
            })
        ))
    );
    assert!(
        (libcc2rs::is_gteq(
            ((&raw const later_year)
                .bind_lvalue_const()
                .operator_cmp(LvalueRef::bind(&later_day),))
        ))
    );
    assert!(
        ({
            let _arg0: *const p1_memberwise_in_declaration_order_Date = &earlier;
            (&raw const earlier)
                .bind_lvalue_const()
                .operator_eq(LvalueRef::bind(_arg0))
        })
    );
    assert!(
        (!((&raw const earlier)
            .bind_lvalue_const()
            .operator_eq(LvalueRef::bind(&later_day),)))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p2_common_comparison_category_Reading {
    pub sensor: i32,
    pub value: f64,
}
impl p2_common_comparison_category_Reading {
    pub unsafe fn operator_cmp(
        self: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<p2_common_comparison_category_Reading>>,
    ) -> libcc2rs::PartialOrdering {
        let this = (self.as_ptr() as *const p2_common_comparison_category_Reading);
        let _a0 = (_a0.as_ptr() as *const p2_common_comparison_category_Reading);
        {
            let mut cmp: libcc2rs::PartialOrdering = libcc2rs::PartialOrdering::from(
                (libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
                    &((*this).sensor),
                    &((*_a0).sensor),
                ))),
            );
            if !(libcc2rs::is_eq((cmp))) {
                return cmp;
            }
        }
        {
            let mut cmp: libcc2rs::PartialOrdering = libcc2rs::PartialOrdering::from(
                std::cmp::PartialOrd::partial_cmp(&((*this).value), &((*_a0).value)),
            );
            if !(libcc2rs::is_eq((cmp))) {
                return cmp;
            }
        }
        return libcc2rs::PartialOrdering::from((libcc2rs::STRONG_ORDERING_EQUAL));
    }
    pub unsafe fn operator_eq(
        self: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<p2_common_comparison_category_Reading>>,
    ) -> bool {
        let this = (self.as_ptr() as *const p2_common_comparison_category_Reading);
        let _a0 = (_a0.as_ptr() as *const p2_common_comparison_category_Reading);
        return (((*this).sensor) == ((*_a0).sensor)) && (((*this).value) == ((*_a0).value));
    }
}
pub unsafe fn test_1() {
    let mut low: p2_common_comparison_category_Reading = p2_common_comparison_category_Reading {
        sensor: 1,
        value: 0.5_f64,
    };
    let mut high: p2_common_comparison_category_Reading = p2_common_comparison_category_Reading {
        sensor: 1,
        value: 2.5_f64,
    };
    let mut order: libcc2rs::PartialOrdering = (&raw const low)
        .bind_lvalue_const()
        .operator_cmp(LvalueRef::bind(&high));
    assert!((libcc2rs::is_lt((order))));
    assert!(
        (libcc2rs::is_lt(
            ((&raw const low)
                .bind_lvalue_const()
                .operator_cmp(LvalueRef::bind(&high),))
        ))
    );
    assert!(
        (libcc2rs::is_gt(
            ((&raw const high)
                .bind_lvalue_const()
                .operator_cmp(LvalueRef::bind(&low),))
        ))
    );
    assert!(
        (libcc2rs::is_lteq(
            ({
                let _arg0: *const p2_common_comparison_category_Reading = &low;
                (&raw const low)
                    .bind_lvalue_const()
                    .operator_cmp(LvalueRef::bind(_arg0))
            })
        ))
    );
    assert!(
        (libcc2rs::is_gteq(
            ((&raw const high)
                .bind_lvalue_const()
                .operator_cmp(LvalueRef::bind(&low),))
        ))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct weak_ordering_from_user_operator_Fraction {
    pub numerator: i32,
    pub denominator: i32,
}
impl weak_ordering_from_user_operator_Fraction {
    pub unsafe fn operator_cmp(
        self: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<weak_ordering_from_user_operator_Fraction>>,
    ) -> libcc2rs::WeakOrdering {
        let this = (self.as_ptr() as *const weak_ordering_from_user_operator_Fraction);
        let other = (other.as_ptr() as *const weak_ordering_from_user_operator_Fraction);
        return libcc2rs::WeakOrdering::from(
            (libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
                &(((*this).numerator) * ((*other).denominator)),
                &(((*other).numerator) * ((*this).denominator)),
            ))),
        );
    }
}
pub unsafe fn test_2() {
    let mut half: weak_ordering_from_user_operator_Fraction =
        weak_ordering_from_user_operator_Fraction {
            numerator: 1,
            denominator: 2,
        };
    let mut two_quarters: weak_ordering_from_user_operator_Fraction =
        weak_ordering_from_user_operator_Fraction {
            numerator: 2,
            denominator: 4,
        };
    let mut third: weak_ordering_from_user_operator_Fraction =
        weak_ordering_from_user_operator_Fraction {
            numerator: 1,
            denominator: 3,
        };
    assert!(
        (libcc2rs::is_eq(
            ((&raw const half)
                .bind_lvalue_const()
                .operator_cmp(LvalueRef::bind(&two_quarters),))
        ))
    );
    assert!(
        (libcc2rs::is_lt(
            ((&raw const third)
                .bind_lvalue_const()
                .operator_cmp(LvalueRef::bind(&half),))
        ))
    );
    assert!(
        (libcc2rs::is_lt(
            ((&raw const third)
                .bind_lvalue_const()
                .operator_cmp(LvalueRef::bind(&half),))
        ))
    );
    assert!(
        (libcc2rs::is_gt(
            ((&raw const half)
                .bind_lvalue_const()
                .operator_cmp(LvalueRef::bind(&third),))
        ))
    );
    assert!(
        (libcc2rs::is_lteq(
            ((&raw const half)
                .bind_lvalue_const()
                .operator_cmp(LvalueRef::bind(&two_quarters),))
        ))
    );
    assert!(
        (libcc2rs::is_gteq(
            ((&raw const half)
                .bind_lvalue_const()
                .operator_cmp(LvalueRef::bind(&two_quarters),))
        ))
    );
    assert!(
        (((*{
            let __a: *const _ = (&mut third);
            let __b: *const _ = (&mut half);
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                __b
            } else {
                __a
            }
        })
        .denominator)
            == (2))
    );
    assert!(
        (((*{
            let __a: *const _ = (&mut third);
            let __b: *const _ = (&mut half);
            if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                __b
            } else {
                __a
            }
        })
        .denominator)
            == (3))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct partial_ordering_from_user_operator_Interval {
    pub low: i32,
    pub high: i32,
}
impl partial_ordering_from_user_operator_Interval {
    pub unsafe fn operator_cmp(
        self: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<partial_ordering_from_user_operator_Interval>>,
    ) -> libcc2rs::PartialOrdering {
        let this = (self.as_ptr() as *const partial_ordering_from_user_operator_Interval);
        let other = (other.as_ptr() as *const partial_ordering_from_user_operator_Interval);
        if (((*this).high) < ((*other).low)) {
            return (libcc2rs::PARTIAL_ORDERING_LESS);
        }
        if (((*other).high) < ((*this).low)) {
            return (libcc2rs::PARTIAL_ORDERING_GREATER);
        }
        if (((*this).low) == ((*other).low)) && (((*this).high) == ((*other).high)) {
            return (libcc2rs::PARTIAL_ORDERING_EQUIVALENT);
        }
        return (libcc2rs::PARTIAL_ORDERING_UNORDERED);
    }
}
pub unsafe fn test_3() {
    let mut early: partial_ordering_from_user_operator_Interval =
        partial_ordering_from_user_operator_Interval { low: 1, high: 3 };
    let mut late: partial_ordering_from_user_operator_Interval =
        partial_ordering_from_user_operator_Interval { low: 5, high: 8 };
    let mut overlapping: partial_ordering_from_user_operator_Interval =
        partial_ordering_from_user_operator_Interval { low: 2, high: 6 };
    assert!(
        (libcc2rs::is_lt(
            ((&raw const early)
                .bind_lvalue_const()
                .operator_cmp(LvalueRef::bind(&late),))
        ))
    );
    assert!(
        (libcc2rs::is_gt(
            ((&raw const late)
                .bind_lvalue_const()
                .operator_cmp(LvalueRef::bind(&early),))
        ))
    );
    assert!(
        (libcc2rs::is_lteq(
            ({
                let _other: *const partial_ordering_from_user_operator_Interval = &early;
                (&raw const early)
                    .bind_lvalue_const()
                    .operator_cmp(LvalueRef::bind(_other))
            })
        ))
    );
    assert!(
        (!(libcc2rs::is_lt(
            ((&raw const early)
                .bind_lvalue_const()
                .operator_cmp(LvalueRef::bind(&overlapping),))
        )))
    );
    assert!(
        (!(libcc2rs::is_gt(
            ((&raw const early)
                .bind_lvalue_const()
                .operator_cmp(LvalueRef::bind(&overlapping),))
        )))
    );
    assert!(
        (!(libcc2rs::is_lteq(
            ((&raw const early)
                .bind_lvalue_const()
                .operator_cmp(LvalueRef::bind(&overlapping),))
        )))
    );
    assert!(
        (!(libcc2rs::is_gteq(
            ((&raw const early)
                .bind_lvalue_const()
                .operator_cmp(LvalueRef::bind(&overlapping),))
        )))
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                ((&raw const early)
                    .bind_lvalue_const()
                    .operator_cmp(LvalueRef::bind(&overlapping))),
            );
            let __b = libcc2rs::PartialOrdering::from((libcc2rs::PARTIAL_ORDERING_UNORDERED));
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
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
    test_3();
    return 0;
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for weak_ordering_from_user_operator_Fraction
{
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(libcc2rs::is_lt(
            ((&raw const (*a))
                .bind_lvalue_const()
                .operator_cmp(LvalueRef::bind(b))),
        ));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
