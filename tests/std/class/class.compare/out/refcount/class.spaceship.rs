extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(12)]
pub struct p1_memberwise_in_declaration_order_Date {
    #[offset(0)]
    pub year: i32,
    #[offset(4)]
    pub month: i32,
    #[offset(8)]
    pub day: i32,
}
impl p1_memberwise_in_declaration_order_Date {
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<p1_memberwise_in_declaration_order_Date>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_pointer();
        let _a0 = _a0.as_pointer();
        {
            let cmp: Value<libcc2rs::StrongOrdering> =
                Rc::new(RefCell::new(libcc2rs::StrongOrdering::from(
                    std::cmp::Ord::cmp(&(this.with(|__s| __s.year)), &(_a0.with(|__s| __s.year))),
                )));
            if !(libcc2rs::is_eq(({ (*cmp.borrow()) }))) {
                return (*cmp.borrow_mut());
            }
        }
        {
            let cmp: Value<libcc2rs::StrongOrdering> =
                Rc::new(RefCell::new(libcc2rs::StrongOrdering::from(
                    std::cmp::Ord::cmp(&(this.with(|__s| __s.month)), &(_a0.with(|__s| __s.month))),
                )));
            if !(libcc2rs::is_eq(({ (*cmp.borrow()) }))) {
                return (*cmp.borrow_mut());
            }
        }
        {
            let cmp: Value<libcc2rs::StrongOrdering> =
                Rc::new(RefCell::new(libcc2rs::StrongOrdering::from(
                    std::cmp::Ord::cmp(&(this.with(|__s| __s.day)), &(_a0.with(|__s| __s.day))),
                )));
            if !(libcc2rs::is_eq(({ (*cmp.borrow()) }))) {
                return (*cmp.borrow_mut());
            }
        }
        return (*(libcc2rs::strong_ordering_equal().bind_lvalue_const())
            .as_pointer()
            .upgrade()
            .deref());
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<p1_memberwise_in_declaration_order_Date>>,
    ) -> bool {
        let this = this.as_pointer();
        let _a0 = _a0.as_pointer();
        return ({ this.with(|__s| __s.year) } == { _a0.with(|__s| __s.year) })
            && (({ this.with(|__s| __s.month) } == { _a0.with(|__s| __s.month) })
                && ({ this.with(|__s| __s.day) } == { _a0.with(|__s| __s.day) }));
    }
}
operators!(
    p1_memberwise_in_declaration_order_Date,
    is_equal = |__lhs, __rhs| {
        ({
            p1_memberwise_in_declaration_order_Date::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            p1_memberwise_in_declaration_order_Date::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(
            ({
                p1_memberwise_in_declaration_order_Date::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(
            ({
                p1_memberwise_in_declaration_order_Date::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            ({
                p1_memberwise_in_declaration_order_Date::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(
            ({
                p1_memberwise_in_declaration_order_Date::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    three_way = |__lhs, __rhs| -> libcc2rs::StrongOrdering {
        ({
            p1_memberwise_in_declaration_order_Date::operator_cmp(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
pub fn test_0() {
    let earlier: Value<p1_memberwise_in_declaration_order_Date> =
        Rc::new(RefCell::new(p1_memberwise_in_declaration_order_Date {
            year: 2020,
            month: 5,
            day: 17,
        }));
    let later_day: Value<p1_memberwise_in_declaration_order_Date> =
        Rc::new(RefCell::new(p1_memberwise_in_declaration_order_Date {
            year: 2020,
            month: 5,
            day: 18,
        }));
    let later_year: Value<p1_memberwise_in_declaration_order_Date> =
        Rc::new(RefCell::new(p1_memberwise_in_declaration_order_Date {
            year: 2021,
            month: 1,
            day: 1,
        }));
    assert!(
        (libcc2rs::is_lt(
            ({
                p1_memberwise_in_declaration_order_Date::operator_cmp(
                    LvalueRef::bind(earlier.as_pointer()),
                    LvalueRef::bind(later_day.as_pointer()),
                )
            })
        ))
    );
    assert!(
        (libcc2rs::is_gt(
            ({
                p1_memberwise_in_declaration_order_Date::operator_cmp(
                    LvalueRef::bind(later_year.as_pointer()),
                    LvalueRef::bind(later_day.as_pointer()),
                )
            })
        ))
    );
    assert!(
        (libcc2rs::is_eq(
            ({
                p1_memberwise_in_declaration_order_Date::operator_cmp(
                    LvalueRef::bind(earlier.as_pointer()),
                    LvalueRef::bind(earlier.as_pointer()),
                )
            })
        ))
    );
    assert!(
        (libcc2rs::is_lt(
            ({
                p1_memberwise_in_declaration_order_Date::operator_cmp(
                    LvalueRef::bind(earlier.as_pointer()),
                    LvalueRef::bind(later_day.as_pointer()),
                )
            })
        ))
    );
    assert!(
        (libcc2rs::is_gt(
            ({
                p1_memberwise_in_declaration_order_Date::operator_cmp(
                    LvalueRef::bind(later_year.as_pointer()),
                    LvalueRef::bind(earlier.as_pointer()),
                )
            })
        ))
    );
    assert!(
        (libcc2rs::is_lteq(
            ({
                p1_memberwise_in_declaration_order_Date::operator_cmp(
                    LvalueRef::bind(earlier.as_pointer()),
                    LvalueRef::bind(earlier.as_pointer()),
                )
            })
        ))
    );
    assert!(
        (libcc2rs::is_gteq(
            ({
                p1_memberwise_in_declaration_order_Date::operator_cmp(
                    LvalueRef::bind(later_year.as_pointer()),
                    LvalueRef::bind(later_day.as_pointer()),
                )
            })
        ))
    );
    assert!(
        ({
            p1_memberwise_in_declaration_order_Date::operator_eq(
                LvalueRef::bind(earlier.as_pointer()),
                LvalueRef::bind(earlier.as_pointer()),
            )
        })
    );
    assert!(
        (!({
            p1_memberwise_in_declaration_order_Date::operator_eq(
                LvalueRef::bind(earlier.as_pointer()),
                LvalueRef::bind(later_day.as_pointer()),
            )
        }))
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct p2_common_comparison_category_Reading {
    #[offset(0)]
    pub sensor: i32,
    #[offset(8)]
    pub value: f64,
}
impl p2_common_comparison_category_Reading {
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<p2_common_comparison_category_Reading>>,
    ) -> libcc2rs::PartialOrdering {
        let this = this.as_pointer();
        let _a0 = _a0.as_pointer();
        {
            let cmp: Value<libcc2rs::PartialOrdering> =
                Rc::new(RefCell::new(libcc2rs::PartialOrdering::from(
                    (libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
                        &(this.with(|__s| __s.sensor)),
                        &(_a0.with(|__s| __s.sensor)),
                    ))),
                )));
            if !(libcc2rs::is_eq(({ (*cmp.borrow()) }))) {
                return (*cmp.borrow_mut());
            }
        }
        {
            let cmp: Value<libcc2rs::PartialOrdering> = Rc::new(RefCell::new(
                libcc2rs::PartialOrdering::from(std::cmp::PartialOrd::partial_cmp(
                    &(this.with(|__s| __s.value)),
                    &(_a0.with(|__s| __s.value)),
                )),
            ));
            if !(libcc2rs::is_eq(({ (*cmp.borrow()) }))) {
                return (*cmp.borrow_mut());
            }
        }
        return libcc2rs::PartialOrdering::from(
            ({
                (*(libcc2rs::strong_ordering_equal().bind_lvalue_const())
                    .as_pointer()
                    .upgrade()
                    .deref())
            }),
        );
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<p2_common_comparison_category_Reading>>,
    ) -> bool {
        let this = this.as_pointer();
        let _a0 = _a0.as_pointer();
        return ({ this.with(|__s| __s.sensor) } == { _a0.with(|__s| __s.sensor) })
            && ({ this.with(|__s| __s.value) } == { _a0.with(|__s| __s.value) });
    }
}
operators!(
    p2_common_comparison_category_Reading,
    is_equal = |__lhs, __rhs| {
        ({
            p2_common_comparison_category_Reading::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_not_equal = |__lhs, __rhs| {
        !({
            p2_common_comparison_category_Reading::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(
            ({
                p2_common_comparison_category_Reading::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(
            ({
                p2_common_comparison_category_Reading::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            ({
                p2_common_comparison_category_Reading::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(
            ({
                p2_common_comparison_category_Reading::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    three_way = |__lhs, __rhs| -> libcc2rs::PartialOrdering {
        ({
            p2_common_comparison_category_Reading::operator_cmp(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
pub fn test_1() {
    let low: Value<p2_common_comparison_category_Reading> =
        Rc::new(RefCell::new(p2_common_comparison_category_Reading {
            sensor: 1,
            value: 0.5_f64,
        }));
    let high: Value<p2_common_comparison_category_Reading> =
        Rc::new(RefCell::new(p2_common_comparison_category_Reading {
            sensor: 1,
            value: 2.5_f64,
        }));
    let order: Value<libcc2rs::PartialOrdering> = Rc::new(RefCell::new(
        ({
            p2_common_comparison_category_Reading::operator_cmp(
                LvalueRef::bind(low.as_pointer()),
                LvalueRef::bind(high.as_pointer()),
            )
        }),
    ));
    assert!((libcc2rs::is_lt(({ (*order.borrow()) }))));
    assert!(
        (libcc2rs::is_lt(
            ({
                p2_common_comparison_category_Reading::operator_cmp(
                    LvalueRef::bind(low.as_pointer()),
                    LvalueRef::bind(high.as_pointer()),
                )
            })
        ))
    );
    assert!(
        (libcc2rs::is_gt(
            ({
                p2_common_comparison_category_Reading::operator_cmp(
                    LvalueRef::bind(high.as_pointer()),
                    LvalueRef::bind(low.as_pointer()),
                )
            })
        ))
    );
    assert!(
        (libcc2rs::is_lteq(
            ({
                p2_common_comparison_category_Reading::operator_cmp(
                    LvalueRef::bind(low.as_pointer()),
                    LvalueRef::bind(low.as_pointer()),
                )
            })
        ))
    );
    assert!(
        (libcc2rs::is_gteq(
            ({
                p2_common_comparison_category_Reading::operator_cmp(
                    LvalueRef::bind(high.as_pointer()),
                    LvalueRef::bind(low.as_pointer()),
                )
            })
        ))
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct weak_ordering_from_user_operator_Fraction {
    #[offset(0)]
    pub numerator: i32,
    #[offset(4)]
    pub denominator: i32,
}
impl weak_ordering_from_user_operator_Fraction {
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<weak_ordering_from_user_operator_Fraction>>,
    ) -> libcc2rs::WeakOrdering {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return libcc2rs::WeakOrdering::from(
            (libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
                &({ this.with(|__s| __s.numerator) } * { other.with(|__s| __s.denominator) }),
                &({ other.with(|__s| __s.numerator) } * { this.with(|__s| __s.denominator) }),
            ))),
        );
    }
}
operators!(
    weak_ordering_from_user_operator_Fraction,
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(
            ({
                weak_ordering_from_user_operator_Fraction::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(
            ({
                weak_ordering_from_user_operator_Fraction::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            ({
                weak_ordering_from_user_operator_Fraction::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(
            ({
                weak_ordering_from_user_operator_Fraction::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
);
pub fn test_2() {
    let half: Value<weak_ordering_from_user_operator_Fraction> =
        Rc::new(RefCell::new(weak_ordering_from_user_operator_Fraction {
            numerator: 1,
            denominator: 2,
        }));
    let two_quarters: Value<weak_ordering_from_user_operator_Fraction> =
        Rc::new(RefCell::new(weak_ordering_from_user_operator_Fraction {
            numerator: 2,
            denominator: 4,
        }));
    let third: Value<weak_ordering_from_user_operator_Fraction> =
        Rc::new(RefCell::new(weak_ordering_from_user_operator_Fraction {
            numerator: 1,
            denominator: 3,
        }));
    assert!(
        (libcc2rs::is_eq(
            ({
                weak_ordering_from_user_operator_Fraction::operator_cmp(
                    LvalueRef::bind(half.as_pointer()),
                    LvalueRef::bind(two_quarters.as_pointer()),
                )
            })
        ))
    );
    assert!(
        (libcc2rs::is_lt(
            ({
                weak_ordering_from_user_operator_Fraction::operator_cmp(
                    LvalueRef::bind(third.as_pointer()),
                    LvalueRef::bind(half.as_pointer()),
                )
            })
        ))
    );
    assert!(
        (libcc2rs::is_lt(
            ({
                weak_ordering_from_user_operator_Fraction::operator_cmp(
                    LvalueRef::bind(third.as_pointer()),
                    LvalueRef::bind(half.as_pointer()),
                )
            })
        ))
    );
    assert!(
        (libcc2rs::is_gt(
            ({
                weak_ordering_from_user_operator_Fraction::operator_cmp(
                    LvalueRef::bind(half.as_pointer()),
                    LvalueRef::bind(third.as_pointer()),
                )
            })
        ))
    );
    assert!(
        (libcc2rs::is_lteq(
            ({
                weak_ordering_from_user_operator_Fraction::operator_cmp(
                    LvalueRef::bind(half.as_pointer()),
                    LvalueRef::bind(two_quarters.as_pointer()),
                )
            })
        ))
    );
    assert!(
        (libcc2rs::is_gteq(
            ({
                weak_ordering_from_user_operator_Fraction::operator_cmp(
                    LvalueRef::bind(half.as_pointer()),
                    LvalueRef::bind(two_quarters.as_pointer()),
                )
            })
        ))
    );
    assert!(
        ((if LessThanComparable::is_less(
            (third.as_pointer()).clone().bind_lvalue_const(),
            (half.as_pointer()).clone().bind_lvalue_const(),
        ) {
            (half.as_pointer()).bind_lvalue_const()
        } else {
            (third.as_pointer()).bind_lvalue_const()
        })
        .as_pointer()
        .with(|__s| __s.denominator)
            == 2)
    );
    assert!(
        ((if LessThanComparable::is_less(
            (half.as_pointer()).clone().bind_lvalue_const(),
            (third.as_pointer()).clone().bind_lvalue_const(),
        ) {
            (half.as_pointer()).bind_lvalue_const()
        } else {
            (third.as_pointer()).bind_lvalue_const()
        })
        .as_pointer()
        .with(|__s| __s.denominator)
            == 3)
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct partial_ordering_from_user_operator_Interval {
    #[offset(0)]
    pub low: i32,
    #[offset(4)]
    pub high: i32,
}
impl partial_ordering_from_user_operator_Interval {
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<partial_ordering_from_user_operator_Interval>>,
    ) -> libcc2rs::PartialOrdering {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if ({ this.with(|__s| __s.high) } < { other.with(|__s| __s.low) }) {
            return (*(libcc2rs::partial_ordering_less().bind_lvalue_const())
                .as_pointer()
                .upgrade()
                .deref());
        }
        if ({ other.with(|__s| __s.high) } < { this.with(|__s| __s.low) }) {
            return (*(libcc2rs::partial_ordering_greater().bind_lvalue_const())
                .as_pointer()
                .upgrade()
                .deref());
        }
        if ({ this.with(|__s| __s.low) } == { other.with(|__s| __s.low) })
            && ({ this.with(|__s| __s.high) } == { other.with(|__s| __s.high) })
        {
            return (*(libcc2rs::partial_ordering_equivalent().bind_lvalue_const())
                .as_pointer()
                .upgrade()
                .deref());
        }
        return (*(libcc2rs::partial_ordering_unordered().bind_lvalue_const())
            .as_pointer()
            .upgrade()
            .deref());
    }
}
operators!(
    partial_ordering_from_user_operator_Interval,
    is_less = |__lhs, __rhs| {
        libcc2rs::is_lt(
            ({
                partial_ordering_from_user_operator_Interval::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater = |__lhs, __rhs| {
        libcc2rs::is_gt(
            ({
                partial_ordering_from_user_operator_Interval::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_less_equal = |__lhs, __rhs| {
        libcc2rs::is_lteq(
            ({
                partial_ordering_from_user_operator_Interval::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
    is_greater_equal = |__lhs, __rhs| {
        libcc2rs::is_gteq(
            ({
                partial_ordering_from_user_operator_Interval::operator_cmp(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        )
    },
);
pub fn test_3() {
    let early: Value<partial_ordering_from_user_operator_Interval> =
        Rc::new(RefCell::new(partial_ordering_from_user_operator_Interval {
            low: 1,
            high: 3,
        }));
    let late: Value<partial_ordering_from_user_operator_Interval> =
        Rc::new(RefCell::new(partial_ordering_from_user_operator_Interval {
            low: 5,
            high: 8,
        }));
    let overlapping: Value<partial_ordering_from_user_operator_Interval> =
        Rc::new(RefCell::new(partial_ordering_from_user_operator_Interval {
            low: 2,
            high: 6,
        }));
    assert!(
        (libcc2rs::is_lt(
            ({
                partial_ordering_from_user_operator_Interval::operator_cmp(
                    LvalueRef::bind(early.as_pointer()),
                    LvalueRef::bind(late.as_pointer()),
                )
            })
        ))
    );
    assert!(
        (libcc2rs::is_gt(
            ({
                partial_ordering_from_user_operator_Interval::operator_cmp(
                    LvalueRef::bind(late.as_pointer()),
                    LvalueRef::bind(early.as_pointer()),
                )
            })
        ))
    );
    assert!(
        (libcc2rs::is_lteq(
            ({
                partial_ordering_from_user_operator_Interval::operator_cmp(
                    LvalueRef::bind(early.as_pointer()),
                    LvalueRef::bind(early.as_pointer()),
                )
            })
        ))
    );
    assert!(
        (!(libcc2rs::is_lt(
            ({
                partial_ordering_from_user_operator_Interval::operator_cmp(
                    LvalueRef::bind(early.as_pointer()),
                    LvalueRef::bind(overlapping.as_pointer()),
                )
            })
        )))
    );
    assert!(
        (!(libcc2rs::is_gt(
            ({
                partial_ordering_from_user_operator_Interval::operator_cmp(
                    LvalueRef::bind(early.as_pointer()),
                    LvalueRef::bind(overlapping.as_pointer()),
                )
            })
        )))
    );
    assert!(
        (!(libcc2rs::is_lteq(
            ({
                partial_ordering_from_user_operator_Interval::operator_cmp(
                    LvalueRef::bind(early.as_pointer()),
                    LvalueRef::bind(overlapping.as_pointer()),
                )
            })
        )))
    );
    assert!(
        (!(libcc2rs::is_gteq(
            ({
                partial_ordering_from_user_operator_Interval::operator_cmp(
                    LvalueRef::bind(early.as_pointer()),
                    LvalueRef::bind(overlapping.as_pointer()),
                )
            })
        )))
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                ({
                    partial_ordering_from_user_operator_Interval::operator_cmp(
                        LvalueRef::bind(early.as_pointer()),
                        LvalueRef::bind(overlapping.as_pointer()),
                    )
                }),
            );
            let __b = libcc2rs::PartialOrdering::from(
                ({
                    (*(libcc2rs::partial_ordering_unordered().bind_lvalue_const())
                        .as_pointer()
                        .upgrade()
                        .deref())
                }),
            );
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_1() });
    ({ test_2() });
    ({ test_3() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
