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
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_memberwise_in_declaration_order_Date {
    pub year: i32,
    pub month: i32,
    pub day: i32,
}
impl p1_memberwise_in_declaration_order_Date {
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<p1_memberwise_in_declaration_order_Date>>,
    ) -> libcc2rs::StrongOrdering {
        let this = (this.as_ptr() as *const p1_memberwise_in_declaration_order_Date);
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
        return (*(((&raw const libcc2rs::STRONG_ORDERING_EQUAL).bind_lvalue_const()).as_ptr()
            as *const libcc2rs::StrongOrdering));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<p1_memberwise_in_declaration_order_Date>>,
    ) -> bool {
        let this = (this.as_ptr() as *const p1_memberwise_in_declaration_order_Date);
        let _a0 = (_a0.as_ptr() as *const p1_memberwise_in_declaration_order_Date);
        return (((*this).year) == ((*_a0).year))
            && ((((*this).month) == ((*_a0).month)) && (((*this).day) == ((*_a0).day)));
    }
}
operators!(
    p1_memberwise_in_declaration_order_Date,
    is_equal = |__lhs, __rhs| {
        p1_memberwise_in_declaration_order_Date::operator_eq(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        )
    },
    is_not_equal = |__lhs, __rhs| {
        !(p1_memberwise_in_declaration_order_Date::operator_eq(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        ))
    },
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(
            (p1_memberwise_in_declaration_order_Date::operator_cmp(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            )),
        )
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(
            (p1_memberwise_in_declaration_order_Date::operator_cmp(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            )),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            (p1_memberwise_in_declaration_order_Date::operator_cmp(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            )),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(
            (p1_memberwise_in_declaration_order_Date::operator_cmp(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            )),
        )
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        p1_memberwise_in_declaration_order_Date::operator_cmp(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        )
    },
);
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
            (p1_memberwise_in_declaration_order_Date::operator_cmp(
                LvalueRef::bind(&raw const earlier),
                LvalueRef::bind(&later_day),
            ))
        ))
    );
    assert!(
        (libcc2rs::is_gt(
            (p1_memberwise_in_declaration_order_Date::operator_cmp(
                LvalueRef::bind(&raw const later_year),
                LvalueRef::bind(&later_day),
            ))
        ))
    );
    assert!(
        (libcc2rs::is_eq(
            ({
                let _arg0: *const p1_memberwise_in_declaration_order_Date = &earlier;
                p1_memberwise_in_declaration_order_Date::operator_cmp(
                    LvalueRef::bind(&raw const earlier),
                    LvalueRef::bind(_arg0),
                )
            })
        ))
    );
    assert!(
        (libcc2rs::is_lt(
            (p1_memberwise_in_declaration_order_Date::operator_cmp(
                LvalueRef::bind(&raw const earlier),
                LvalueRef::bind(&later_day),
            ))
        ))
    );
    assert!(
        (libcc2rs::is_gt(
            (p1_memberwise_in_declaration_order_Date::operator_cmp(
                LvalueRef::bind(&raw const later_year),
                LvalueRef::bind(&earlier),
            ))
        ))
    );
    assert!(
        (libcc2rs::is_lteq(
            ({
                let _arg0: *const p1_memberwise_in_declaration_order_Date = &earlier;
                p1_memberwise_in_declaration_order_Date::operator_cmp(
                    LvalueRef::bind(&raw const earlier),
                    LvalueRef::bind(_arg0),
                )
            })
        ))
    );
    assert!(
        (libcc2rs::is_gteq(
            (p1_memberwise_in_declaration_order_Date::operator_cmp(
                LvalueRef::bind(&raw const later_year),
                LvalueRef::bind(&later_day),
            ))
        ))
    );
    assert!(
        ({
            let _arg0: *const p1_memberwise_in_declaration_order_Date = &earlier;
            p1_memberwise_in_declaration_order_Date::operator_eq(
                LvalueRef::bind(&raw const earlier),
                LvalueRef::bind(_arg0),
            )
        })
    );
    assert!(
        (!(p1_memberwise_in_declaration_order_Date::operator_eq(
            LvalueRef::bind(&raw const earlier),
            LvalueRef::bind(&later_day),
        )))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p2_common_comparison_category_Reading {
    pub sensor: i32,
    pub value: f64,
}
impl p2_common_comparison_category_Reading {
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<p2_common_comparison_category_Reading>>,
    ) -> libcc2rs::PartialOrdering {
        let this = (this.as_ptr() as *const p2_common_comparison_category_Reading);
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
        return libcc2rs::PartialOrdering::from(
            (*(((&raw const libcc2rs::STRONG_ORDERING_EQUAL).bind_lvalue_const()).as_ptr()
                as *const libcc2rs::StrongOrdering)),
        );
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<p2_common_comparison_category_Reading>>,
    ) -> bool {
        let this = (this.as_ptr() as *const p2_common_comparison_category_Reading);
        let _a0 = (_a0.as_ptr() as *const p2_common_comparison_category_Reading);
        return (((*this).sensor) == ((*_a0).sensor)) && (((*this).value) == ((*_a0).value));
    }
}
operators!(
    p2_common_comparison_category_Reading,
    is_equal = |__lhs, __rhs| {
        p2_common_comparison_category_Reading::operator_eq(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        )
    },
    is_not_equal = |__lhs, __rhs| {
        !(p2_common_comparison_category_Reading::operator_eq(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        ))
    },
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(
            (p2_common_comparison_category_Reading::operator_cmp(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            )),
        )
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(
            (p2_common_comparison_category_Reading::operator_cmp(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            )),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            (p2_common_comparison_category_Reading::operator_cmp(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            )),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(
            (p2_common_comparison_category_Reading::operator_cmp(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            )),
        )
    },
    three_way = |__lhs, __rhs| -> libcc2rs::PartialOrdering {
        p2_common_comparison_category_Reading::operator_cmp(
            LvalueRef::bind(&raw const (*__lhs)),
            LvalueRef::bind(__rhs),
        )
    },
);
pub unsafe fn test_1() {
    let mut low: p2_common_comparison_category_Reading = p2_common_comparison_category_Reading {
        sensor: 1,
        value: 0.5_f64,
    };
    let mut high: p2_common_comparison_category_Reading = p2_common_comparison_category_Reading {
        sensor: 1,
        value: 2.5_f64,
    };
    let mut order: libcc2rs::PartialOrdering = p2_common_comparison_category_Reading::operator_cmp(
        LvalueRef::bind(&raw const low),
        LvalueRef::bind(&high),
    );
    assert!((libcc2rs::is_lt((order))));
    assert!(
        (libcc2rs::is_lt(
            (p2_common_comparison_category_Reading::operator_cmp(
                LvalueRef::bind(&raw const low),
                LvalueRef::bind(&high),
            ))
        ))
    );
    assert!(
        (libcc2rs::is_gt(
            (p2_common_comparison_category_Reading::operator_cmp(
                LvalueRef::bind(&raw const high),
                LvalueRef::bind(&low),
            ))
        ))
    );
    assert!(
        (libcc2rs::is_lteq(
            ({
                let _arg0: *const p2_common_comparison_category_Reading = &low;
                p2_common_comparison_category_Reading::operator_cmp(
                    LvalueRef::bind(&raw const low),
                    LvalueRef::bind(_arg0),
                )
            })
        ))
    );
    assert!(
        (libcc2rs::is_gteq(
            (p2_common_comparison_category_Reading::operator_cmp(
                LvalueRef::bind(&raw const high),
                LvalueRef::bind(&low),
            ))
        ))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct weak_ordering_from_user_operator_Fraction {
    pub numerator: i32,
    pub denominator: i32,
}
impl weak_ordering_from_user_operator_Fraction {
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<weak_ordering_from_user_operator_Fraction>>,
    ) -> libcc2rs::WeakOrdering {
        let this = (this.as_ptr() as *const weak_ordering_from_user_operator_Fraction);
        let other = (other.as_ptr() as *const weak_ordering_from_user_operator_Fraction);
        return libcc2rs::WeakOrdering::from(
            (libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
                &(((*this).numerator) * ((*other).denominator)),
                &(((*other).numerator) * ((*this).denominator)),
            ))),
        );
    }
}
operators!(
    weak_ordering_from_user_operator_Fraction,
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(
            (weak_ordering_from_user_operator_Fraction::operator_cmp(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            )),
        )
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(
            (weak_ordering_from_user_operator_Fraction::operator_cmp(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            )),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            (weak_ordering_from_user_operator_Fraction::operator_cmp(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            )),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(
            (weak_ordering_from_user_operator_Fraction::operator_cmp(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            )),
        )
    },
);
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
            (weak_ordering_from_user_operator_Fraction::operator_cmp(
                LvalueRef::bind(&raw const half),
                LvalueRef::bind(&two_quarters),
            ))
        ))
    );
    assert!(
        (libcc2rs::is_lt(
            (weak_ordering_from_user_operator_Fraction::operator_cmp(
                LvalueRef::bind(&raw const third),
                LvalueRef::bind(&half),
            ))
        ))
    );
    assert!(
        (libcc2rs::is_lt(
            (weak_ordering_from_user_operator_Fraction::operator_cmp(
                LvalueRef::bind(&raw const third),
                LvalueRef::bind(&half),
            ))
        ))
    );
    assert!(
        (libcc2rs::is_gt(
            (weak_ordering_from_user_operator_Fraction::operator_cmp(
                LvalueRef::bind(&raw const half),
                LvalueRef::bind(&third),
            ))
        ))
    );
    assert!(
        (libcc2rs::is_lteq(
            (weak_ordering_from_user_operator_Fraction::operator_cmp(
                LvalueRef::bind(&raw const half),
                LvalueRef::bind(&two_quarters),
            ))
        ))
    );
    assert!(
        (libcc2rs::is_gteq(
            (weak_ordering_from_user_operator_Fraction::operator_cmp(
                LvalueRef::bind(&raw const half),
                LvalueRef::bind(&two_quarters),
            ))
        ))
    );
    assert!(
        (((*(({
            let __a: *const _ = (&mut third);
            let __b: *const _ = (&mut half);
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                __b.bind_lvalue_const()
            } else {
                __a.bind_lvalue_const()
            }
        })
        .as_ptr() as *const weak_ordering_from_user_operator_Fraction))
            .denominator)
            == (2))
    );
    assert!(
        (((*(({
            let __a: *const _ = (&mut third);
            let __b: *const _ = (&mut half);
            if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                __b.bind_lvalue_const()
            } else {
                __a.bind_lvalue_const()
            }
        })
        .as_ptr() as *const weak_ordering_from_user_operator_Fraction))
            .denominator)
            == (3))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct partial_ordering_from_user_operator_Interval {
    pub low: i32,
    pub high: i32,
}
impl partial_ordering_from_user_operator_Interval {
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<partial_ordering_from_user_operator_Interval>>,
    ) -> libcc2rs::PartialOrdering {
        let this = (this.as_ptr() as *const partial_ordering_from_user_operator_Interval);
        let other = (other.as_ptr() as *const partial_ordering_from_user_operator_Interval);
        if (((*this).high) < ((*other).low)) {
            return (*(((&raw const libcc2rs::PARTIAL_ORDERING_LESS).bind_lvalue_const()).as_ptr()
                as *const libcc2rs::PartialOrdering));
        }
        if (((*other).high) < ((*this).low)) {
            return (*(((&raw const libcc2rs::PARTIAL_ORDERING_GREATER).bind_lvalue_const()).as_ptr()
                as *const libcc2rs::PartialOrdering));
        }
        if (((*this).low) == ((*other).low)) && (((*this).high) == ((*other).high)) {
            return (*(((&raw const libcc2rs::PARTIAL_ORDERING_EQUIVALENT).bind_lvalue_const())
                .as_ptr() as *const libcc2rs::PartialOrdering));
        }
        return (*(((&raw const libcc2rs::PARTIAL_ORDERING_UNORDERED).bind_lvalue_const()).as_ptr()
            as *const libcc2rs::PartialOrdering));
    }
}
operators!(
    partial_ordering_from_user_operator_Interval,
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(
            (partial_ordering_from_user_operator_Interval::operator_cmp(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            )),
        )
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(
            (partial_ordering_from_user_operator_Interval::operator_cmp(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            )),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            (partial_ordering_from_user_operator_Interval::operator_cmp(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            )),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(
            (partial_ordering_from_user_operator_Interval::operator_cmp(
                LvalueRef::bind(&raw const (*__lhs)),
                LvalueRef::bind(__rhs),
            )),
        )
    },
);
pub unsafe fn test_3() {
    let mut early: partial_ordering_from_user_operator_Interval =
        partial_ordering_from_user_operator_Interval { low: 1, high: 3 };
    let mut late: partial_ordering_from_user_operator_Interval =
        partial_ordering_from_user_operator_Interval { low: 5, high: 8 };
    let mut overlapping: partial_ordering_from_user_operator_Interval =
        partial_ordering_from_user_operator_Interval { low: 2, high: 6 };
    assert!(
        (libcc2rs::is_lt(
            (partial_ordering_from_user_operator_Interval::operator_cmp(
                LvalueRef::bind(&raw const early),
                LvalueRef::bind(&late),
            ))
        ))
    );
    assert!(
        (libcc2rs::is_gt(
            (partial_ordering_from_user_operator_Interval::operator_cmp(
                LvalueRef::bind(&raw const late),
                LvalueRef::bind(&early),
            ))
        ))
    );
    assert!(
        (libcc2rs::is_lteq(
            ({
                let _other: *const partial_ordering_from_user_operator_Interval = &early;
                partial_ordering_from_user_operator_Interval::operator_cmp(
                    LvalueRef::bind(&raw const early),
                    LvalueRef::bind(_other),
                )
            })
        ))
    );
    assert!(
        (!(libcc2rs::is_lt(
            (partial_ordering_from_user_operator_Interval::operator_cmp(
                LvalueRef::bind(&raw const early),
                LvalueRef::bind(&overlapping),
            ))
        )))
    );
    assert!(
        (!(libcc2rs::is_gt(
            (partial_ordering_from_user_operator_Interval::operator_cmp(
                LvalueRef::bind(&raw const early),
                LvalueRef::bind(&overlapping),
            ))
        )))
    );
    assert!(
        (!(libcc2rs::is_lteq(
            (partial_ordering_from_user_operator_Interval::operator_cmp(
                LvalueRef::bind(&raw const early),
                LvalueRef::bind(&overlapping),
            ))
        )))
    );
    assert!(
        (!(libcc2rs::is_gteq(
            (partial_ordering_from_user_operator_Interval::operator_cmp(
                LvalueRef::bind(&raw const early),
                LvalueRef::bind(&overlapping),
            ))
        )))
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                (partial_ordering_from_user_operator_Interval::operator_cmp(
                    LvalueRef::bind(&raw const early),
                    LvalueRef::bind(&overlapping),
                )),
            );
            let __b = libcc2rs::PartialOrdering::from(
                (*(((&raw const libcc2rs::PARTIAL_ORDERING_UNORDERED).bind_lvalue_const()).as_ptr()
                    as *const libcc2rs::PartialOrdering)),
            );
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
pub unsafe fn __cpp2rust_init_globals() {}
