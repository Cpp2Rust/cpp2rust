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
pub struct p1_memberwise_in_declaration_order_Date {
    pub year: i32,
    pub month: i32,
    pub day: i32,
}
impl p1_memberwise_in_declaration_order_Date {
    pub unsafe fn operator_cmp(
        this: *const Self,
        _a0: *const p1_memberwise_in_declaration_order_Date,
    ) -> libcc2rs::StrongOrdering {
        {
            let mut cmp: libcc2rs::StrongOrdering =
                libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*this).year), &((*_a0).year)));
            if !(libcc2rs::is_eq(cmp)) {
                return cmp;
            }
        }
        {
            let mut cmp: libcc2rs::StrongOrdering = libcc2rs::StrongOrdering::from(
                std::cmp::Ord::cmp(&((*this).month), &((*_a0).month)),
            );
            if !(libcc2rs::is_eq(cmp)) {
                return cmp;
            }
        }
        {
            let mut cmp: libcc2rs::StrongOrdering =
                libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*this).day), &((*_a0).day)));
            if !(libcc2rs::is_eq(cmp)) {
                return cmp;
            }
        }
        return libcc2rs::STRONG_ORDERING_EQUAL;
    }
    pub unsafe fn operator_eq(
        this: *const Self,
        _a0: *const p1_memberwise_in_declaration_order_Date,
    ) -> bool {
        return (((*this).year) == ((*_a0).year))
            && ((((*this).month) == ((*_a0).month)) && (((*this).day) == ((*_a0).day)));
    }
}
impl Cpp17EqualityComparableUnsafe for p1_memberwise_in_declaration_order_Date {
    comparison_unsafe!(
        Cpp17EqualityComparableUnsafe,
        equal,
        is_equal,
        EqualResult = bool,
        p1_memberwise_in_declaration_order_Date,
        |__lhs, __rhs| {
            (unsafe {
                p1_memberwise_in_declaration_order_Date::operator_eq(&raw const (*__lhs), __rhs)
            })
        }
    );
}
impl WeaklyEqualityComparableWithUnsafe for p1_memberwise_in_declaration_order_Date {
    comparison_unsafe!(
        WeaklyEqualityComparableWithUnsafe,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        p1_memberwise_in_declaration_order_Date,
        |__lhs, __rhs| {
            !(unsafe {
                p1_memberwise_in_declaration_order_Date::operator_eq(&raw const (*__lhs), __rhs)
            })
        }
    );
}
impl LessThanComparableUnsafe for p1_memberwise_in_declaration_order_Date {
    comparison_unsafe!(
        LessThanComparableUnsafe,
        less,
        is_less,
        Result = bool,
        p1_memberwise_in_declaration_order_Date,
        |__lhs, __rhs| {
            libcc2rs::is_lt(
                (unsafe {
                    p1_memberwise_in_declaration_order_Date::operator_cmp(
                        &raw const (*__lhs),
                        __rhs,
                    )
                }),
            )
        }
    );
}
impl PartiallyOrderedWithUnsafe for p1_memberwise_in_declaration_order_Date {
    comparison_unsafe!(
        PartiallyOrderedWithUnsafe,
        less,
        is_less,
        LessResult = bool,
        p1_memberwise_in_declaration_order_Date,
        |__lhs, __rhs| {
            libcc2rs::is_lt(
                (unsafe {
                    p1_memberwise_in_declaration_order_Date::operator_cmp(
                        &raw const (*__lhs),
                        __rhs,
                    )
                }),
            )
        }
    );
    comparison_unsafe!(
        PartiallyOrderedWithUnsafe,
        greater,
        is_greater,
        GreaterResult = bool,
        p1_memberwise_in_declaration_order_Date,
        |__lhs, __rhs| {
            libcc2rs::is_gt(
                (unsafe {
                    p1_memberwise_in_declaration_order_Date::operator_cmp(
                        &raw const (*__lhs),
                        __rhs,
                    )
                }),
            )
        }
    );
    comparison_unsafe!(
        PartiallyOrderedWithUnsafe,
        less_equal,
        is_less_equal,
        LessEqualResult = bool,
        p1_memberwise_in_declaration_order_Date,
        |__lhs, __rhs| {
            libcc2rs::is_lteq(
                (unsafe {
                    p1_memberwise_in_declaration_order_Date::operator_cmp(
                        &raw const (*__lhs),
                        __rhs,
                    )
                }),
            )
        }
    );
    comparison_unsafe!(
        PartiallyOrderedWithUnsafe,
        greater_equal,
        is_greater_equal,
        GreaterEqualResult = bool,
        p1_memberwise_in_declaration_order_Date,
        |__lhs, __rhs| {
            libcc2rs::is_gteq(
                (unsafe {
                    p1_memberwise_in_declaration_order_Date::operator_cmp(
                        &raw const (*__lhs),
                        __rhs,
                    )
                }),
            )
        }
    );
}
impl ThreeWayComparableUnsafe for p1_memberwise_in_declaration_order_Date {
    comparison_unsafe!(
        ThreeWayComparableUnsafe,
        three_way,
        Category = libcc2rs::StrongOrdering,
        |__lhs, __rhs| {
            (unsafe {
                p1_memberwise_in_declaration_order_Date::operator_cmp(&raw const (*__lhs), __rhs)
            })
        }
    );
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
    assert!(libcc2rs::is_lt(
        (unsafe {
            p1_memberwise_in_declaration_order_Date::operator_cmp(&raw const earlier, &later_day)
        })
    ));
    assert!(libcc2rs::is_gt(
        (unsafe {
            p1_memberwise_in_declaration_order_Date::operator_cmp(&raw const later_year, &later_day)
        })
    ));
    assert!(libcc2rs::is_eq(
        (unsafe {
            let _arg0: *const p1_memberwise_in_declaration_order_Date = &earlier;
            p1_memberwise_in_declaration_order_Date::operator_cmp(&raw const earlier, _arg0)
        })
    ));
    assert!(libcc2rs::is_lt(
        (unsafe {
            p1_memberwise_in_declaration_order_Date::operator_cmp(&raw const earlier, &later_day)
        })
    ));
    assert!(libcc2rs::is_gt(
        (unsafe {
            p1_memberwise_in_declaration_order_Date::operator_cmp(&raw const later_year, &earlier)
        })
    ));
    assert!(libcc2rs::is_lteq(
        (unsafe {
            let _arg0: *const p1_memberwise_in_declaration_order_Date = &earlier;
            p1_memberwise_in_declaration_order_Date::operator_cmp(&raw const earlier, _arg0)
        })
    ));
    assert!(libcc2rs::is_gteq(
        (unsafe {
            p1_memberwise_in_declaration_order_Date::operator_cmp(&raw const later_year, &later_day)
        })
    ));
    assert!(
        (unsafe {
            let _arg0: *const p1_memberwise_in_declaration_order_Date = &earlier;
            p1_memberwise_in_declaration_order_Date::operator_eq(&raw const earlier, _arg0)
        })
    );
    assert!(
        !(unsafe {
            p1_memberwise_in_declaration_order_Date::operator_eq(&raw const earlier, &later_day)
        })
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
pub struct p2_common_comparison_category_Reading {
    pub sensor: i32,
    pub value: f64,
}
impl p2_common_comparison_category_Reading {
    pub unsafe fn operator_cmp(
        this: *const Self,
        _a0: *const p2_common_comparison_category_Reading,
    ) -> libcc2rs::PartialOrdering {
        {
            let mut cmp: libcc2rs::PartialOrdering =
                libcc2rs::PartialOrdering::from(libcc2rs::StrongOrdering::from(
                    std::cmp::Ord::cmp(&((*this).sensor), &((*_a0).sensor)),
                ));
            if !(libcc2rs::is_eq(cmp)) {
                return cmp;
            }
        }
        {
            let mut cmp: libcc2rs::PartialOrdering = libcc2rs::PartialOrdering::from(
                std::cmp::PartialOrd::partial_cmp(&((*this).value), &((*_a0).value)),
            );
            if !(libcc2rs::is_eq(cmp)) {
                return cmp;
            }
        }
        return libcc2rs::PartialOrdering::from(libcc2rs::STRONG_ORDERING_EQUAL);
    }
    pub unsafe fn operator_eq(
        this: *const Self,
        _a0: *const p2_common_comparison_category_Reading,
    ) -> bool {
        return (((*this).sensor) == ((*_a0).sensor)) && (((*this).value) == ((*_a0).value));
    }
}
impl Cpp17EqualityComparableUnsafe for p2_common_comparison_category_Reading {
    comparison_unsafe!(
        Cpp17EqualityComparableUnsafe,
        equal,
        is_equal,
        EqualResult = bool,
        p2_common_comparison_category_Reading,
        |__lhs, __rhs| {
            (unsafe {
                p2_common_comparison_category_Reading::operator_eq(&raw const (*__lhs), __rhs)
            })
        }
    );
}
impl WeaklyEqualityComparableWithUnsafe for p2_common_comparison_category_Reading {
    comparison_unsafe!(
        WeaklyEqualityComparableWithUnsafe,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        p2_common_comparison_category_Reading,
        |__lhs, __rhs| {
            !(unsafe {
                p2_common_comparison_category_Reading::operator_eq(&raw const (*__lhs), __rhs)
            })
        }
    );
}
impl LessThanComparableUnsafe for p2_common_comparison_category_Reading {
    comparison_unsafe!(
        LessThanComparableUnsafe,
        less,
        is_less,
        Result = bool,
        p2_common_comparison_category_Reading,
        |__lhs, __rhs| {
            libcc2rs::is_lt(
                (unsafe {
                    p2_common_comparison_category_Reading::operator_cmp(&raw const (*__lhs), __rhs)
                }),
            )
        }
    );
}
impl PartiallyOrderedWithUnsafe for p2_common_comparison_category_Reading {
    comparison_unsafe!(
        PartiallyOrderedWithUnsafe,
        less,
        is_less,
        LessResult = bool,
        p2_common_comparison_category_Reading,
        |__lhs, __rhs| {
            libcc2rs::is_lt(
                (unsafe {
                    p2_common_comparison_category_Reading::operator_cmp(&raw const (*__lhs), __rhs)
                }),
            )
        }
    );
    comparison_unsafe!(
        PartiallyOrderedWithUnsafe,
        greater,
        is_greater,
        GreaterResult = bool,
        p2_common_comparison_category_Reading,
        |__lhs, __rhs| {
            libcc2rs::is_gt(
                (unsafe {
                    p2_common_comparison_category_Reading::operator_cmp(&raw const (*__lhs), __rhs)
                }),
            )
        }
    );
    comparison_unsafe!(
        PartiallyOrderedWithUnsafe,
        less_equal,
        is_less_equal,
        LessEqualResult = bool,
        p2_common_comparison_category_Reading,
        |__lhs, __rhs| {
            libcc2rs::is_lteq(
                (unsafe {
                    p2_common_comparison_category_Reading::operator_cmp(&raw const (*__lhs), __rhs)
                }),
            )
        }
    );
    comparison_unsafe!(
        PartiallyOrderedWithUnsafe,
        greater_equal,
        is_greater_equal,
        GreaterEqualResult = bool,
        p2_common_comparison_category_Reading,
        |__lhs, __rhs| {
            libcc2rs::is_gteq(
                (unsafe {
                    p2_common_comparison_category_Reading::operator_cmp(&raw const (*__lhs), __rhs)
                }),
            )
        }
    );
}
impl ThreeWayComparableUnsafe for p2_common_comparison_category_Reading {
    comparison_unsafe!(
        ThreeWayComparableUnsafe,
        three_way,
        Category = libcc2rs::PartialOrdering,
        |__lhs, __rhs| {
            (unsafe {
                p2_common_comparison_category_Reading::operator_cmp(&raw const (*__lhs), __rhs)
            })
        }
    );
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
    let mut order: libcc2rs::PartialOrdering =
        (unsafe { p2_common_comparison_category_Reading::operator_cmp(&raw const low, &high) });
    assert!(libcc2rs::is_lt(order));
    assert!(libcc2rs::is_lt(
        (unsafe { p2_common_comparison_category_Reading::operator_cmp(&raw const low, &high,) })
    ));
    assert!(libcc2rs::is_gt(
        (unsafe { p2_common_comparison_category_Reading::operator_cmp(&raw const high, &low,) })
    ));
    assert!(libcc2rs::is_lteq(
        (unsafe {
            let _arg0: *const p2_common_comparison_category_Reading = &low;
            p2_common_comparison_category_Reading::operator_cmp(&raw const low, _arg0)
        })
    ));
    assert!(libcc2rs::is_gteq(
        (unsafe { p2_common_comparison_category_Reading::operator_cmp(&raw const high, &low,) })
    ));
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
pub struct weak_ordering_from_user_operator_Fraction {
    pub numerator: i32,
    pub denominator: i32,
}
impl weak_ordering_from_user_operator_Fraction {
    pub unsafe fn operator_cmp(
        this: *const Self,
        other: *const weak_ordering_from_user_operator_Fraction,
    ) -> libcc2rs::WeakOrdering {
        return libcc2rs::WeakOrdering::from(libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(((*this).numerator) * ((*other).denominator)),
            &(((*other).numerator) * ((*this).denominator)),
        )));
    }
}
impl LessThanComparableUnsafe for weak_ordering_from_user_operator_Fraction {
    comparison_unsafe!(
        LessThanComparableUnsafe,
        less,
        is_less,
        Result = bool,
        weak_ordering_from_user_operator_Fraction,
        |__lhs, __rhs| {
            libcc2rs::is_lt(
                (unsafe {
                    weak_ordering_from_user_operator_Fraction::operator_cmp(
                        &raw const (*__lhs),
                        __rhs,
                    )
                }),
            )
        }
    );
}
impl PartiallyOrderedWithUnsafe for weak_ordering_from_user_operator_Fraction {
    comparison_unsafe!(
        PartiallyOrderedWithUnsafe,
        less,
        is_less,
        LessResult = bool,
        weak_ordering_from_user_operator_Fraction,
        |__lhs, __rhs| {
            libcc2rs::is_lt(
                (unsafe {
                    weak_ordering_from_user_operator_Fraction::operator_cmp(
                        &raw const (*__lhs),
                        __rhs,
                    )
                }),
            )
        }
    );
    comparison_unsafe!(
        PartiallyOrderedWithUnsafe,
        greater,
        is_greater,
        GreaterResult = bool,
        weak_ordering_from_user_operator_Fraction,
        |__lhs, __rhs| {
            libcc2rs::is_gt(
                (unsafe {
                    weak_ordering_from_user_operator_Fraction::operator_cmp(
                        &raw const (*__lhs),
                        __rhs,
                    )
                }),
            )
        }
    );
    comparison_unsafe!(
        PartiallyOrderedWithUnsafe,
        less_equal,
        is_less_equal,
        LessEqualResult = bool,
        weak_ordering_from_user_operator_Fraction,
        |__lhs, __rhs| {
            libcc2rs::is_lteq(
                (unsafe {
                    weak_ordering_from_user_operator_Fraction::operator_cmp(
                        &raw const (*__lhs),
                        __rhs,
                    )
                }),
            )
        }
    );
    comparison_unsafe!(
        PartiallyOrderedWithUnsafe,
        greater_equal,
        is_greater_equal,
        GreaterEqualResult = bool,
        weak_ordering_from_user_operator_Fraction,
        |__lhs, __rhs| {
            libcc2rs::is_gteq(
                (unsafe {
                    weak_ordering_from_user_operator_Fraction::operator_cmp(
                        &raw const (*__lhs),
                        __rhs,
                    )
                }),
            )
        }
    );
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
    assert!(libcc2rs::is_eq(
        (unsafe {
            weak_ordering_from_user_operator_Fraction::operator_cmp(&raw const half, &two_quarters)
        })
    ));
    assert!(libcc2rs::is_lt(
        (unsafe {
            weak_ordering_from_user_operator_Fraction::operator_cmp(&raw const third, &half)
        })
    ));
    assert!(libcc2rs::is_lt(
        (unsafe {
            weak_ordering_from_user_operator_Fraction::operator_cmp(&raw const third, &half)
        })
    ));
    assert!(libcc2rs::is_gt(
        (unsafe {
            weak_ordering_from_user_operator_Fraction::operator_cmp(&raw const half, &third)
        })
    ));
    assert!(libcc2rs::is_lteq(
        (unsafe {
            weak_ordering_from_user_operator_Fraction::operator_cmp(&raw const half, &two_quarters)
        })
    ));
    assert!(libcc2rs::is_gteq(
        (unsafe {
            weak_ordering_from_user_operator_Fraction::operator_cmp(&raw const half, &two_quarters)
        })
    ));
    assert!(
        (((*{
            let __a: *const _ = &mut third;
            let __b: *const _ = &mut half;
            if <weak_ordering_from_user_operator_Fraction as LessThanComparableUnsafe>::is_less(
                LvalueRefUnsafe::<Const<weak_ordering_from_user_operator_Fraction>>::bind(__a),
                LvalueRefUnsafe::<Const<weak_ordering_from_user_operator_Fraction>>::bind(__b),
            ) {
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
            let __a: *const _ = &mut third;
            let __b: *const _ = &mut half;
            if <weak_ordering_from_user_operator_Fraction as LessThanComparableUnsafe>::is_less(
                LvalueRefUnsafe::<Const<weak_ordering_from_user_operator_Fraction>>::bind(__b),
                LvalueRefUnsafe::<Const<weak_ordering_from_user_operator_Fraction>>::bind(__a),
            ) {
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
pub struct partial_ordering_from_user_operator_Interval {
    pub low: i32,
    pub high: i32,
}
impl partial_ordering_from_user_operator_Interval {
    pub unsafe fn operator_cmp(
        this: *const Self,
        other: *const partial_ordering_from_user_operator_Interval,
    ) -> libcc2rs::PartialOrdering {
        if (((*this).high) < ((*other).low)) {
            return libcc2rs::PARTIAL_ORDERING_LESS;
        }
        if (((*other).high) < ((*this).low)) {
            return libcc2rs::PARTIAL_ORDERING_GREATER;
        }
        if (((*this).low) == ((*other).low)) && (((*this).high) == ((*other).high)) {
            return libcc2rs::PARTIAL_ORDERING_EQUIVALENT;
        }
        return libcc2rs::PARTIAL_ORDERING_UNORDERED;
    }
}
impl LessThanComparableUnsafe for partial_ordering_from_user_operator_Interval {
    comparison_unsafe!(
        LessThanComparableUnsafe,
        less,
        is_less,
        Result = bool,
        partial_ordering_from_user_operator_Interval,
        |__lhs, __rhs| {
            libcc2rs::is_lt(
                (unsafe {
                    partial_ordering_from_user_operator_Interval::operator_cmp(
                        &raw const (*__lhs),
                        __rhs,
                    )
                }),
            )
        }
    );
}
impl PartiallyOrderedWithUnsafe for partial_ordering_from_user_operator_Interval {
    comparison_unsafe!(
        PartiallyOrderedWithUnsafe,
        less,
        is_less,
        LessResult = bool,
        partial_ordering_from_user_operator_Interval,
        |__lhs, __rhs| {
            libcc2rs::is_lt(
                (unsafe {
                    partial_ordering_from_user_operator_Interval::operator_cmp(
                        &raw const (*__lhs),
                        __rhs,
                    )
                }),
            )
        }
    );
    comparison_unsafe!(
        PartiallyOrderedWithUnsafe,
        greater,
        is_greater,
        GreaterResult = bool,
        partial_ordering_from_user_operator_Interval,
        |__lhs, __rhs| {
            libcc2rs::is_gt(
                (unsafe {
                    partial_ordering_from_user_operator_Interval::operator_cmp(
                        &raw const (*__lhs),
                        __rhs,
                    )
                }),
            )
        }
    );
    comparison_unsafe!(
        PartiallyOrderedWithUnsafe,
        less_equal,
        is_less_equal,
        LessEqualResult = bool,
        partial_ordering_from_user_operator_Interval,
        |__lhs, __rhs| {
            libcc2rs::is_lteq(
                (unsafe {
                    partial_ordering_from_user_operator_Interval::operator_cmp(
                        &raw const (*__lhs),
                        __rhs,
                    )
                }),
            )
        }
    );
    comparison_unsafe!(
        PartiallyOrderedWithUnsafe,
        greater_equal,
        is_greater_equal,
        GreaterEqualResult = bool,
        partial_ordering_from_user_operator_Interval,
        |__lhs, __rhs| {
            libcc2rs::is_gteq(
                (unsafe {
                    partial_ordering_from_user_operator_Interval::operator_cmp(
                        &raw const (*__lhs),
                        __rhs,
                    )
                }),
            )
        }
    );
}
pub unsafe fn test_3() {
    let mut early: partial_ordering_from_user_operator_Interval =
        partial_ordering_from_user_operator_Interval { low: 1, high: 3 };
    let mut late: partial_ordering_from_user_operator_Interval =
        partial_ordering_from_user_operator_Interval { low: 5, high: 8 };
    let mut overlapping: partial_ordering_from_user_operator_Interval =
        partial_ordering_from_user_operator_Interval { low: 2, high: 6 };
    assert!(libcc2rs::is_lt(
        (unsafe {
            partial_ordering_from_user_operator_Interval::operator_cmp(&raw const early, &late)
        })
    ));
    assert!(libcc2rs::is_gt(
        (unsafe {
            partial_ordering_from_user_operator_Interval::operator_cmp(&raw const late, &early)
        })
    ));
    assert!(libcc2rs::is_lteq(
        (unsafe {
            let _other: *const partial_ordering_from_user_operator_Interval = &early;
            partial_ordering_from_user_operator_Interval::operator_cmp(&raw const early, _other)
        })
    ));
    assert!(
        !(libcc2rs::is_lt(
            (unsafe {
                partial_ordering_from_user_operator_Interval::operator_cmp(
                    &raw const early,
                    &overlapping,
                )
            })
        ))
    );
    assert!(
        !(libcc2rs::is_gt(
            (unsafe {
                partial_ordering_from_user_operator_Interval::operator_cmp(
                    &raw const early,
                    &overlapping,
                )
            })
        ))
    );
    assert!(
        !(libcc2rs::is_lteq(
            (unsafe {
                partial_ordering_from_user_operator_Interval::operator_cmp(
                    &raw const early,
                    &overlapping,
                )
            })
        ))
    );
    assert!(
        !(libcc2rs::is_gteq(
            (unsafe {
                partial_ordering_from_user_operator_Interval::operator_cmp(
                    &raw const early,
                    &overlapping,
                )
            })
        ))
    );
    assert!({
        let __a = libcc2rs::PartialOrdering::from(
            (unsafe {
                partial_ordering_from_user_operator_Interval::operator_cmp(
                    &raw const early,
                    &overlapping,
                )
            }),
        );
        let __b = libcc2rs::PartialOrdering::from(libcc2rs::PARTIAL_ORDERING_UNORDERED);
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    (unsafe { test_0() });
    (unsafe { test_1() });
    (unsafe { test_2() });
    (unsafe { test_3() });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
