extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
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
        this: Ptr<Self>,
        _a0: Ptr<p1_memberwise_in_declaration_order_Date>,
    ) -> libcc2rs::StrongOrdering {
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
        return (*libcc2rs::strong_ordering_equal().upgrade().deref());
    }
    pub fn operator_eq(this: Ptr<Self>, _a0: Ptr<p1_memberwise_in_declaration_order_Date>) -> bool {
        return ({ this.with(|__s| __s.year) } == { _a0.with(|__s| __s.year) })
            && (({ this.with(|__s| __s.month) } == { _a0.with(|__s| __s.month) })
                && ({ this.with(|__s| __s.day) } == { _a0.with(|__s| __s.day) }));
    }
}
impl Cpp17EqualityComparable for p1_memberwise_in_declaration_order_Date {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<p1_memberwise_in_declaration_order_Date>>,
        __rhs: LvalueRef<Const<p1_memberwise_in_declaration_order_Date>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({
                p1_memberwise_in_declaration_order_Date::operator_eq(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        );
    }
    fn is_equal(
        __lhs: LvalueRef<Const<p1_memberwise_in_declaration_order_Date>>,
        __rhs: LvalueRef<Const<p1_memberwise_in_declaration_order_Date>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            p1_memberwise_in_declaration_order_Date::operator_eq((__lhs).clone(), (__rhs).clone())
        });
    }
}
impl WeaklyEqualityComparableWith for p1_memberwise_in_declaration_order_Date {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<p1_memberwise_in_declaration_order_Date>>,
        __rhs: LvalueRef<Const<p1_memberwise_in_declaration_order_Date>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            !({
                p1_memberwise_in_declaration_order_Date::operator_eq(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        );
    }
    fn is_not_equal(
        __lhs: LvalueRef<Const<p1_memberwise_in_declaration_order_Date>>,
        __rhs: LvalueRef<Const<p1_memberwise_in_declaration_order_Date>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return !({
            p1_memberwise_in_declaration_order_Date::operator_eq((__lhs).clone(), (__rhs).clone())
        });
    }
}
impl LessThanComparable for p1_memberwise_in_declaration_order_Date {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<p1_memberwise_in_declaration_order_Date>>,
        __rhs: LvalueRef<Const<p1_memberwise_in_declaration_order_Date>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({
                p1_memberwise_in_declaration_order_Date::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        ));
    }
    fn is_less(
        __lhs: LvalueRef<Const<p1_memberwise_in_declaration_order_Date>>,
        __rhs: LvalueRef<Const<p1_memberwise_in_declaration_order_Date>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(
            ({
                p1_memberwise_in_declaration_order_Date::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        );
    }
}
impl PartiallyOrderedWith for p1_memberwise_in_declaration_order_Date {
    type LessResult = bool;
    fn less(
        __return: Ptr<Self::LessResult>,
        __lhs: LvalueRef<Const<p1_memberwise_in_declaration_order_Date>>,
        __rhs: LvalueRef<Const<p1_memberwise_in_declaration_order_Date>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({
                p1_memberwise_in_declaration_order_Date::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        ));
    }
    fn is_less(
        __lhs: LvalueRef<Const<p1_memberwise_in_declaration_order_Date>>,
        __rhs: LvalueRef<Const<p1_memberwise_in_declaration_order_Date>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(
            ({
                p1_memberwise_in_declaration_order_Date::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        );
    }
    type GreaterResult = bool;
    fn greater(
        __return: Ptr<Self::GreaterResult>,
        __lhs: LvalueRef<Const<p1_memberwise_in_declaration_order_Date>>,
        __rhs: LvalueRef<Const<p1_memberwise_in_declaration_order_Date>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gt(
            ({
                p1_memberwise_in_declaration_order_Date::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        ));
    }
    fn is_greater(
        __lhs: LvalueRef<Const<p1_memberwise_in_declaration_order_Date>>,
        __rhs: LvalueRef<Const<p1_memberwise_in_declaration_order_Date>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gt(
            ({
                p1_memberwise_in_declaration_order_Date::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        );
    }
    type LessEqualResult = bool;
    fn less_equal(
        __return: Ptr<Self::LessEqualResult>,
        __lhs: LvalueRef<Const<p1_memberwise_in_declaration_order_Date>>,
        __rhs: LvalueRef<Const<p1_memberwise_in_declaration_order_Date>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lteq(
            ({
                p1_memberwise_in_declaration_order_Date::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        ));
    }
    fn is_less_equal(
        __lhs: LvalueRef<Const<p1_memberwise_in_declaration_order_Date>>,
        __rhs: LvalueRef<Const<p1_memberwise_in_declaration_order_Date>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lteq(
            ({
                p1_memberwise_in_declaration_order_Date::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        );
    }
    type GreaterEqualResult = bool;
    fn greater_equal(
        __return: Ptr<Self::GreaterEqualResult>,
        __lhs: LvalueRef<Const<p1_memberwise_in_declaration_order_Date>>,
        __rhs: LvalueRef<Const<p1_memberwise_in_declaration_order_Date>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gteq(
            ({
                p1_memberwise_in_declaration_order_Date::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        ));
    }
    fn is_greater_equal(
        __lhs: LvalueRef<Const<p1_memberwise_in_declaration_order_Date>>,
        __rhs: LvalueRef<Const<p1_memberwise_in_declaration_order_Date>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gteq(
            ({
                p1_memberwise_in_declaration_order_Date::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        );
    }
}
impl ThreeWayComparable for p1_memberwise_in_declaration_order_Date {
    type Category = libcc2rs::StrongOrdering;
    fn three_way(
        __lhs: LvalueRef<Const<p1_memberwise_in_declaration_order_Date>>,
        __rhs: LvalueRef<Const<p1_memberwise_in_declaration_order_Date>>,
    ) -> Self::Category {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            p1_memberwise_in_declaration_order_Date::operator_cmp((__lhs).clone(), (__rhs).clone())
        });
    }
}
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
    assert!(libcc2rs::is_lt(
        ({
            p1_memberwise_in_declaration_order_Date::operator_cmp(
                earlier.as_pointer(),
                later_day.as_pointer(),
            )
        })
    ));
    assert!(libcc2rs::is_gt(
        ({
            p1_memberwise_in_declaration_order_Date::operator_cmp(
                later_year.as_pointer(),
                later_day.as_pointer(),
            )
        })
    ));
    assert!(libcc2rs::is_eq(
        ({
            p1_memberwise_in_declaration_order_Date::operator_cmp(
                earlier.as_pointer(),
                earlier.as_pointer(),
            )
        })
    ));
    assert!(libcc2rs::is_lt(
        ({
            p1_memberwise_in_declaration_order_Date::operator_cmp(
                earlier.as_pointer(),
                later_day.as_pointer(),
            )
        })
    ));
    assert!(libcc2rs::is_gt(
        ({
            p1_memberwise_in_declaration_order_Date::operator_cmp(
                later_year.as_pointer(),
                earlier.as_pointer(),
            )
        })
    ));
    assert!(libcc2rs::is_lteq(
        ({
            p1_memberwise_in_declaration_order_Date::operator_cmp(
                earlier.as_pointer(),
                earlier.as_pointer(),
            )
        })
    ));
    assert!(libcc2rs::is_gteq(
        ({
            p1_memberwise_in_declaration_order_Date::operator_cmp(
                later_year.as_pointer(),
                later_day.as_pointer(),
            )
        })
    ));
    assert!(
        ({
            p1_memberwise_in_declaration_order_Date::operator_eq(
                earlier.as_pointer(),
                earlier.as_pointer(),
            )
        })
    );
    assert!(
        !({
            p1_memberwise_in_declaration_order_Date::operator_eq(
                earlier.as_pointer(),
                later_day.as_pointer(),
            )
        })
    );
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(16)]
pub struct p2_common_comparison_category_Reading {
    #[offset(0)]
    pub sensor: i32,
    #[offset(8)]
    pub value: f64,
}
impl p2_common_comparison_category_Reading {
    pub fn operator_cmp(
        this: Ptr<Self>,
        _a0: Ptr<p2_common_comparison_category_Reading>,
    ) -> libcc2rs::PartialOrdering {
        {
            let cmp: Value<libcc2rs::PartialOrdering> =
                Rc::new(RefCell::new(libcc2rs::PartialOrdering::from(
                    libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
                        &(this.with(|__s| __s.sensor)),
                        &(_a0.with(|__s| __s.sensor)),
                    )),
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
            ({ (*libcc2rs::strong_ordering_equal().upgrade().deref()) }),
        );
    }
    pub fn operator_eq(this: Ptr<Self>, _a0: Ptr<p2_common_comparison_category_Reading>) -> bool {
        return ({ this.with(|__s| __s.sensor) } == { _a0.with(|__s| __s.sensor) })
            && ({ this.with(|__s| __s.value) } == { _a0.with(|__s| __s.value) });
    }
}
impl Cpp17EqualityComparable for p2_common_comparison_category_Reading {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<p2_common_comparison_category_Reading>>,
        __rhs: LvalueRef<Const<p2_common_comparison_category_Reading>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({
                p2_common_comparison_category_Reading::operator_eq((__lhs).clone(), (__rhs).clone())
            }),
        );
    }
    fn is_equal(
        __lhs: LvalueRef<Const<p2_common_comparison_category_Reading>>,
        __rhs: LvalueRef<Const<p2_common_comparison_category_Reading>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            p2_common_comparison_category_Reading::operator_eq((__lhs).clone(), (__rhs).clone())
        });
    }
}
impl WeaklyEqualityComparableWith for p2_common_comparison_category_Reading {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<p2_common_comparison_category_Reading>>,
        __rhs: LvalueRef<Const<p2_common_comparison_category_Reading>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            !({
                p2_common_comparison_category_Reading::operator_eq((__lhs).clone(), (__rhs).clone())
            }),
        );
    }
    fn is_not_equal(
        __lhs: LvalueRef<Const<p2_common_comparison_category_Reading>>,
        __rhs: LvalueRef<Const<p2_common_comparison_category_Reading>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return !({
            p2_common_comparison_category_Reading::operator_eq((__lhs).clone(), (__rhs).clone())
        });
    }
}
impl LessThanComparable for p2_common_comparison_category_Reading {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<p2_common_comparison_category_Reading>>,
        __rhs: LvalueRef<Const<p2_common_comparison_category_Reading>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({
                p2_common_comparison_category_Reading::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        ));
    }
    fn is_less(
        __lhs: LvalueRef<Const<p2_common_comparison_category_Reading>>,
        __rhs: LvalueRef<Const<p2_common_comparison_category_Reading>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(
            ({
                p2_common_comparison_category_Reading::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        );
    }
}
impl PartiallyOrderedWith for p2_common_comparison_category_Reading {
    type LessResult = bool;
    fn less(
        __return: Ptr<Self::LessResult>,
        __lhs: LvalueRef<Const<p2_common_comparison_category_Reading>>,
        __rhs: LvalueRef<Const<p2_common_comparison_category_Reading>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({
                p2_common_comparison_category_Reading::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        ));
    }
    fn is_less(
        __lhs: LvalueRef<Const<p2_common_comparison_category_Reading>>,
        __rhs: LvalueRef<Const<p2_common_comparison_category_Reading>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(
            ({
                p2_common_comparison_category_Reading::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        );
    }
    type GreaterResult = bool;
    fn greater(
        __return: Ptr<Self::GreaterResult>,
        __lhs: LvalueRef<Const<p2_common_comparison_category_Reading>>,
        __rhs: LvalueRef<Const<p2_common_comparison_category_Reading>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gt(
            ({
                p2_common_comparison_category_Reading::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        ));
    }
    fn is_greater(
        __lhs: LvalueRef<Const<p2_common_comparison_category_Reading>>,
        __rhs: LvalueRef<Const<p2_common_comparison_category_Reading>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gt(
            ({
                p2_common_comparison_category_Reading::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        );
    }
    type LessEqualResult = bool;
    fn less_equal(
        __return: Ptr<Self::LessEqualResult>,
        __lhs: LvalueRef<Const<p2_common_comparison_category_Reading>>,
        __rhs: LvalueRef<Const<p2_common_comparison_category_Reading>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lteq(
            ({
                p2_common_comparison_category_Reading::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        ));
    }
    fn is_less_equal(
        __lhs: LvalueRef<Const<p2_common_comparison_category_Reading>>,
        __rhs: LvalueRef<Const<p2_common_comparison_category_Reading>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lteq(
            ({
                p2_common_comparison_category_Reading::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        );
    }
    type GreaterEqualResult = bool;
    fn greater_equal(
        __return: Ptr<Self::GreaterEqualResult>,
        __lhs: LvalueRef<Const<p2_common_comparison_category_Reading>>,
        __rhs: LvalueRef<Const<p2_common_comparison_category_Reading>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gteq(
            ({
                p2_common_comparison_category_Reading::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        ));
    }
    fn is_greater_equal(
        __lhs: LvalueRef<Const<p2_common_comparison_category_Reading>>,
        __rhs: LvalueRef<Const<p2_common_comparison_category_Reading>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gteq(
            ({
                p2_common_comparison_category_Reading::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        );
    }
}
impl ThreeWayComparable for p2_common_comparison_category_Reading {
    type Category = libcc2rs::PartialOrdering;
    fn three_way(
        __lhs: LvalueRef<Const<p2_common_comparison_category_Reading>>,
        __rhs: LvalueRef<Const<p2_common_comparison_category_Reading>>,
    ) -> Self::Category {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            p2_common_comparison_category_Reading::operator_cmp((__lhs).clone(), (__rhs).clone())
        });
    }
}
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
            p2_common_comparison_category_Reading::operator_cmp(low.as_pointer(), high.as_pointer())
        }),
    ));
    assert!(libcc2rs::is_lt(({ (*order.borrow()) })));
    assert!(libcc2rs::is_lt(
        ({
            p2_common_comparison_category_Reading::operator_cmp(low.as_pointer(), high.as_pointer())
        })
    ));
    assert!(libcc2rs::is_gt(
        ({
            p2_common_comparison_category_Reading::operator_cmp(high.as_pointer(), low.as_pointer())
        })
    ));
    assert!(libcc2rs::is_lteq(
        ({
            p2_common_comparison_category_Reading::operator_cmp(low.as_pointer(), low.as_pointer())
        })
    ));
    assert!(libcc2rs::is_gteq(
        ({
            p2_common_comparison_category_Reading::operator_cmp(high.as_pointer(), low.as_pointer())
        })
    ));
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(8)]
pub struct weak_ordering_from_user_operator_Fraction {
    #[offset(0)]
    pub numerator: i32,
    #[offset(4)]
    pub denominator: i32,
}
impl weak_ordering_from_user_operator_Fraction {
    pub fn operator_cmp(
        this: Ptr<Self>,
        other: Ptr<weak_ordering_from_user_operator_Fraction>,
    ) -> libcc2rs::WeakOrdering {
        return libcc2rs::WeakOrdering::from(libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &({ this.with(|__s| __s.numerator) } * { other.with(|__s| __s.denominator) }),
            &({ other.with(|__s| __s.numerator) } * { this.with(|__s| __s.denominator) }),
        )));
    }
}
impl LessThanComparable for weak_ordering_from_user_operator_Fraction {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<weak_ordering_from_user_operator_Fraction>>,
        __rhs: LvalueRef<Const<weak_ordering_from_user_operator_Fraction>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({
                weak_ordering_from_user_operator_Fraction::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        ));
    }
    fn is_less(
        __lhs: LvalueRef<Const<weak_ordering_from_user_operator_Fraction>>,
        __rhs: LvalueRef<Const<weak_ordering_from_user_operator_Fraction>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(
            ({
                weak_ordering_from_user_operator_Fraction::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        );
    }
}
impl PartiallyOrderedWith for weak_ordering_from_user_operator_Fraction {
    type LessResult = bool;
    fn less(
        __return: Ptr<Self::LessResult>,
        __lhs: LvalueRef<Const<weak_ordering_from_user_operator_Fraction>>,
        __rhs: LvalueRef<Const<weak_ordering_from_user_operator_Fraction>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({
                weak_ordering_from_user_operator_Fraction::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        ));
    }
    fn is_less(
        __lhs: LvalueRef<Const<weak_ordering_from_user_operator_Fraction>>,
        __rhs: LvalueRef<Const<weak_ordering_from_user_operator_Fraction>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(
            ({
                weak_ordering_from_user_operator_Fraction::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        );
    }
    type GreaterResult = bool;
    fn greater(
        __return: Ptr<Self::GreaterResult>,
        __lhs: LvalueRef<Const<weak_ordering_from_user_operator_Fraction>>,
        __rhs: LvalueRef<Const<weak_ordering_from_user_operator_Fraction>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gt(
            ({
                weak_ordering_from_user_operator_Fraction::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        ));
    }
    fn is_greater(
        __lhs: LvalueRef<Const<weak_ordering_from_user_operator_Fraction>>,
        __rhs: LvalueRef<Const<weak_ordering_from_user_operator_Fraction>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gt(
            ({
                weak_ordering_from_user_operator_Fraction::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        );
    }
    type LessEqualResult = bool;
    fn less_equal(
        __return: Ptr<Self::LessEqualResult>,
        __lhs: LvalueRef<Const<weak_ordering_from_user_operator_Fraction>>,
        __rhs: LvalueRef<Const<weak_ordering_from_user_operator_Fraction>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lteq(
            ({
                weak_ordering_from_user_operator_Fraction::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        ));
    }
    fn is_less_equal(
        __lhs: LvalueRef<Const<weak_ordering_from_user_operator_Fraction>>,
        __rhs: LvalueRef<Const<weak_ordering_from_user_operator_Fraction>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lteq(
            ({
                weak_ordering_from_user_operator_Fraction::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        );
    }
    type GreaterEqualResult = bool;
    fn greater_equal(
        __return: Ptr<Self::GreaterEqualResult>,
        __lhs: LvalueRef<Const<weak_ordering_from_user_operator_Fraction>>,
        __rhs: LvalueRef<Const<weak_ordering_from_user_operator_Fraction>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gteq(
            ({
                weak_ordering_from_user_operator_Fraction::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        ));
    }
    fn is_greater_equal(
        __lhs: LvalueRef<Const<weak_ordering_from_user_operator_Fraction>>,
        __rhs: LvalueRef<Const<weak_ordering_from_user_operator_Fraction>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gteq(
            ({
                weak_ordering_from_user_operator_Fraction::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        );
    }
}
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
    assert!(libcc2rs::is_eq(
        ({
            weak_ordering_from_user_operator_Fraction::operator_cmp(
                half.as_pointer(),
                two_quarters.as_pointer(),
            )
        })
    ));
    assert!(libcc2rs::is_lt(
        ({
            weak_ordering_from_user_operator_Fraction::operator_cmp(
                third.as_pointer(),
                half.as_pointer(),
            )
        })
    ));
    assert!(libcc2rs::is_lt(
        ({
            weak_ordering_from_user_operator_Fraction::operator_cmp(
                third.as_pointer(),
                half.as_pointer(),
            )
        })
    ));
    assert!(libcc2rs::is_gt(
        ({
            weak_ordering_from_user_operator_Fraction::operator_cmp(
                half.as_pointer(),
                third.as_pointer(),
            )
        })
    ));
    assert!(libcc2rs::is_lteq(
        ({
            weak_ordering_from_user_operator_Fraction::operator_cmp(
                half.as_pointer(),
                two_quarters.as_pointer(),
            )
        })
    ));
    assert!(libcc2rs::is_gteq(
        ({
            weak_ordering_from_user_operator_Fraction::operator_cmp(
                half.as_pointer(),
                two_quarters.as_pointer(),
            )
        })
    ));
    assert!(
        (if <weak_ordering_from_user_operator_Fraction as LessThanComparable>::is_less(
            LvalueRef::<Const<weak_ordering_from_user_operator_Fraction>>::bind(
                third.as_pointer().clone()
            ),
            LvalueRef::<Const<weak_ordering_from_user_operator_Fraction>>::bind(
                half.as_pointer().clone()
            ),
        ) {
            half.as_pointer()
        } else {
            third.as_pointer()
        }
        .with(|__s| __s.denominator)
            == 2)
    );
    assert!(
        (if <weak_ordering_from_user_operator_Fraction as LessThanComparable>::is_less(
            LvalueRef::<Const<weak_ordering_from_user_operator_Fraction>>::bind(
                half.as_pointer().clone()
            ),
            LvalueRef::<Const<weak_ordering_from_user_operator_Fraction>>::bind(
                third.as_pointer().clone()
            ),
        ) {
            half.as_pointer()
        } else {
            third.as_pointer()
        }
        .with(|__s| __s.denominator)
            == 3)
    );
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(8)]
pub struct partial_ordering_from_user_operator_Interval {
    #[offset(0)]
    pub low: i32,
    #[offset(4)]
    pub high: i32,
}
impl partial_ordering_from_user_operator_Interval {
    pub fn operator_cmp(
        this: Ptr<Self>,
        other: Ptr<partial_ordering_from_user_operator_Interval>,
    ) -> libcc2rs::PartialOrdering {
        if ({ this.with(|__s| __s.high) } < { other.with(|__s| __s.low) }) {
            return (*libcc2rs::partial_ordering_less().upgrade().deref());
        }
        if ({ other.with(|__s| __s.high) } < { this.with(|__s| __s.low) }) {
            return (*libcc2rs::partial_ordering_greater().upgrade().deref());
        }
        if ({ this.with(|__s| __s.low) } == { other.with(|__s| __s.low) })
            && ({ this.with(|__s| __s.high) } == { other.with(|__s| __s.high) })
        {
            return (*libcc2rs::partial_ordering_equivalent().upgrade().deref());
        }
        return (*libcc2rs::partial_ordering_unordered().upgrade().deref());
    }
}
impl LessThanComparable for partial_ordering_from_user_operator_Interval {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<partial_ordering_from_user_operator_Interval>>,
        __rhs: LvalueRef<Const<partial_ordering_from_user_operator_Interval>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({
                partial_ordering_from_user_operator_Interval::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        ));
    }
    fn is_less(
        __lhs: LvalueRef<Const<partial_ordering_from_user_operator_Interval>>,
        __rhs: LvalueRef<Const<partial_ordering_from_user_operator_Interval>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(
            ({
                partial_ordering_from_user_operator_Interval::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        );
    }
}
impl PartiallyOrderedWith for partial_ordering_from_user_operator_Interval {
    type LessResult = bool;
    fn less(
        __return: Ptr<Self::LessResult>,
        __lhs: LvalueRef<Const<partial_ordering_from_user_operator_Interval>>,
        __rhs: LvalueRef<Const<partial_ordering_from_user_operator_Interval>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({
                partial_ordering_from_user_operator_Interval::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        ));
    }
    fn is_less(
        __lhs: LvalueRef<Const<partial_ordering_from_user_operator_Interval>>,
        __rhs: LvalueRef<Const<partial_ordering_from_user_operator_Interval>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(
            ({
                partial_ordering_from_user_operator_Interval::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        );
    }
    type GreaterResult = bool;
    fn greater(
        __return: Ptr<Self::GreaterResult>,
        __lhs: LvalueRef<Const<partial_ordering_from_user_operator_Interval>>,
        __rhs: LvalueRef<Const<partial_ordering_from_user_operator_Interval>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gt(
            ({
                partial_ordering_from_user_operator_Interval::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        ));
    }
    fn is_greater(
        __lhs: LvalueRef<Const<partial_ordering_from_user_operator_Interval>>,
        __rhs: LvalueRef<Const<partial_ordering_from_user_operator_Interval>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gt(
            ({
                partial_ordering_from_user_operator_Interval::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        );
    }
    type LessEqualResult = bool;
    fn less_equal(
        __return: Ptr<Self::LessEqualResult>,
        __lhs: LvalueRef<Const<partial_ordering_from_user_operator_Interval>>,
        __rhs: LvalueRef<Const<partial_ordering_from_user_operator_Interval>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lteq(
            ({
                partial_ordering_from_user_operator_Interval::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        ));
    }
    fn is_less_equal(
        __lhs: LvalueRef<Const<partial_ordering_from_user_operator_Interval>>,
        __rhs: LvalueRef<Const<partial_ordering_from_user_operator_Interval>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lteq(
            ({
                partial_ordering_from_user_operator_Interval::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        );
    }
    type GreaterEqualResult = bool;
    fn greater_equal(
        __return: Ptr<Self::GreaterEqualResult>,
        __lhs: LvalueRef<Const<partial_ordering_from_user_operator_Interval>>,
        __rhs: LvalueRef<Const<partial_ordering_from_user_operator_Interval>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gteq(
            ({
                partial_ordering_from_user_operator_Interval::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        ));
    }
    fn is_greater_equal(
        __lhs: LvalueRef<Const<partial_ordering_from_user_operator_Interval>>,
        __rhs: LvalueRef<Const<partial_ordering_from_user_operator_Interval>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gteq(
            ({
                partial_ordering_from_user_operator_Interval::operator_cmp(
                    (__lhs).clone(),
                    (__rhs).clone(),
                )
            }),
        );
    }
}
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
    assert!(libcc2rs::is_lt(
        ({
            partial_ordering_from_user_operator_Interval::operator_cmp(
                early.as_pointer(),
                late.as_pointer(),
            )
        })
    ));
    assert!(libcc2rs::is_gt(
        ({
            partial_ordering_from_user_operator_Interval::operator_cmp(
                late.as_pointer(),
                early.as_pointer(),
            )
        })
    ));
    assert!(libcc2rs::is_lteq(
        ({
            partial_ordering_from_user_operator_Interval::operator_cmp(
                early.as_pointer(),
                early.as_pointer(),
            )
        })
    ));
    assert!(
        !(libcc2rs::is_lt(
            ({
                partial_ordering_from_user_operator_Interval::operator_cmp(
                    early.as_pointer(),
                    overlapping.as_pointer(),
                )
            })
        ))
    );
    assert!(
        !(libcc2rs::is_gt(
            ({
                partial_ordering_from_user_operator_Interval::operator_cmp(
                    early.as_pointer(),
                    overlapping.as_pointer(),
                )
            })
        ))
    );
    assert!(
        !(libcc2rs::is_lteq(
            ({
                partial_ordering_from_user_operator_Interval::operator_cmp(
                    early.as_pointer(),
                    overlapping.as_pointer(),
                )
            })
        ))
    );
    assert!(
        !(libcc2rs::is_gteq(
            ({
                partial_ordering_from_user_operator_Interval::operator_cmp(
                    early.as_pointer(),
                    overlapping.as_pointer(),
                )
            })
        ))
    );
    assert!({
        let __a = libcc2rs::PartialOrdering::from(
            ({
                partial_ordering_from_user_operator_Interval::operator_cmp(
                    early.as_pointer(),
                    overlapping.as_pointer(),
                )
            }),
        );
        let __b = libcc2rs::PartialOrdering::from(
            ({ (*libcc2rs::partial_ordering_unordered().upgrade().deref()) }),
        );
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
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
