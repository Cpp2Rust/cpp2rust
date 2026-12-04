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
#[byte_size(8)]
pub struct p1_defaulted_three_way_Version {
    #[offset(0)]
    pub major: i32,
    #[offset(4)]
    pub minor: i32,
}
impl p1_defaulted_three_way_Version {
    pub fn operator_cmp(
        this: Ptr<Self>,
        _a0: Ptr<p1_defaulted_three_way_Version>,
    ) -> libcc2rs::StrongOrdering {
        {
            let cmp: Value<libcc2rs::StrongOrdering> =
                Rc::new(RefCell::new(libcc2rs::StrongOrdering::from(
                    std::cmp::Ord::cmp(&(this.with(|__s| __s.major)), &(_a0.with(|__s| __s.major))),
                )));
            if !(libcc2rs::is_eq(({ (*cmp.borrow()) }))) {
                return (*cmp.borrow_mut());
            }
        }
        {
            let cmp: Value<libcc2rs::StrongOrdering> =
                Rc::new(RefCell::new(libcc2rs::StrongOrdering::from(
                    std::cmp::Ord::cmp(&(this.with(|__s| __s.minor)), &(_a0.with(|__s| __s.minor))),
                )));
            if !(libcc2rs::is_eq(({ (*cmp.borrow()) }))) {
                return (*cmp.borrow_mut());
            }
        }
        return (*libcc2rs::strong_ordering_equal().upgrade().deref());
    }
    pub fn operator_eq(this: Ptr<Self>, _a0: Ptr<p1_defaulted_three_way_Version>) -> bool {
        return ({ this.with(|__s| __s.major) } == { _a0.with(|__s| __s.major) })
            && ({ this.with(|__s| __s.minor) } == { _a0.with(|__s| __s.minor) });
    }
}
impl Cpp17EqualityComparable for p1_defaulted_three_way_Version {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<p1_defaulted_three_way_Version>>,
        __rhs: LvalueRef<Const<p1_defaulted_three_way_Version>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ p1_defaulted_three_way_Version::operator_eq((__lhs).clone(), (__rhs).clone()) }),
        );
    }
    fn is_equal(
        __lhs: LvalueRef<Const<p1_defaulted_three_way_Version>>,
        __rhs: LvalueRef<Const<p1_defaulted_three_way_Version>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ p1_defaulted_three_way_Version::operator_eq((__lhs).clone(), (__rhs).clone()) });
    }
}
impl WeaklyEqualityComparableWith for p1_defaulted_three_way_Version {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<p1_defaulted_three_way_Version>>,
        __rhs: LvalueRef<Const<p1_defaulted_three_way_Version>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            !({ p1_defaulted_three_way_Version::operator_eq((__lhs).clone(), (__rhs).clone()) }),
        );
    }
    fn is_not_equal(
        __lhs: LvalueRef<Const<p1_defaulted_three_way_Version>>,
        __rhs: LvalueRef<Const<p1_defaulted_three_way_Version>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return !({
            p1_defaulted_three_way_Version::operator_eq((__lhs).clone(), (__rhs).clone())
        });
    }
}
impl LessThanComparable for p1_defaulted_three_way_Version {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<p1_defaulted_three_way_Version>>,
        __rhs: LvalueRef<Const<p1_defaulted_three_way_Version>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({ p1_defaulted_three_way_Version::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_less(
        __lhs: LvalueRef<Const<p1_defaulted_three_way_Version>>,
        __rhs: LvalueRef<Const<p1_defaulted_three_way_Version>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(
            ({ p1_defaulted_three_way_Version::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        );
    }
}
impl PartiallyOrderedWith for p1_defaulted_three_way_Version {
    type LessResult = bool;
    fn less(
        __return: Ptr<Self::LessResult>,
        __lhs: LvalueRef<Const<p1_defaulted_three_way_Version>>,
        __rhs: LvalueRef<Const<p1_defaulted_three_way_Version>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({ p1_defaulted_three_way_Version::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_less(
        __lhs: LvalueRef<Const<p1_defaulted_three_way_Version>>,
        __rhs: LvalueRef<Const<p1_defaulted_three_way_Version>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(
            ({ p1_defaulted_three_way_Version::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        );
    }
    type GreaterResult = bool;
    fn greater(
        __return: Ptr<Self::GreaterResult>,
        __lhs: LvalueRef<Const<p1_defaulted_three_way_Version>>,
        __rhs: LvalueRef<Const<p1_defaulted_three_way_Version>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gt(
            ({ p1_defaulted_three_way_Version::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_greater(
        __lhs: LvalueRef<Const<p1_defaulted_three_way_Version>>,
        __rhs: LvalueRef<Const<p1_defaulted_three_way_Version>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gt(
            ({ p1_defaulted_three_way_Version::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        );
    }
    type LessEqualResult = bool;
    fn less_equal(
        __return: Ptr<Self::LessEqualResult>,
        __lhs: LvalueRef<Const<p1_defaulted_three_way_Version>>,
        __rhs: LvalueRef<Const<p1_defaulted_three_way_Version>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lteq(
            ({ p1_defaulted_three_way_Version::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_less_equal(
        __lhs: LvalueRef<Const<p1_defaulted_three_way_Version>>,
        __rhs: LvalueRef<Const<p1_defaulted_three_way_Version>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lteq(
            ({ p1_defaulted_three_way_Version::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        );
    }
    type GreaterEqualResult = bool;
    fn greater_equal(
        __return: Ptr<Self::GreaterEqualResult>,
        __lhs: LvalueRef<Const<p1_defaulted_three_way_Version>>,
        __rhs: LvalueRef<Const<p1_defaulted_three_way_Version>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gteq(
            ({ p1_defaulted_three_way_Version::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_greater_equal(
        __lhs: LvalueRef<Const<p1_defaulted_three_way_Version>>,
        __rhs: LvalueRef<Const<p1_defaulted_three_way_Version>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gteq(
            ({ p1_defaulted_three_way_Version::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        );
    }
}
impl ThreeWayComparable for p1_defaulted_three_way_Version {
    type Category = libcc2rs::StrongOrdering;
    fn three_way(
        __lhs: LvalueRef<Const<p1_defaulted_three_way_Version>>,
        __rhs: LvalueRef<Const<p1_defaulted_three_way_Version>>,
    ) -> Self::Category {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            p1_defaulted_three_way_Version::operator_cmp((__lhs).clone(), (__rhs).clone())
        });
    }
}
const _: () = assert!(true, "std::three_way_comparable<Version>");
const _: () = assert!(
    true,
    "std::three_way_comparable<Version, std::strong_ordering>"
);
pub fn test_0() {
    let old_version: Value<p1_defaulted_three_way_Version> =
        Rc::new(RefCell::new(p1_defaulted_three_way_Version {
            major: 1,
            minor: 9,
        }));
    let new_version: Value<p1_defaulted_three_way_Version> =
        Rc::new(RefCell::new(p1_defaulted_three_way_Version {
            major: 2,
            minor: 0,
        }));
    let order: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(
        ({
            p1_defaulted_three_way_Version::operator_cmp(
                old_version.as_pointer(),
                new_version.as_pointer(),
            )
        }),
    ));
    assert!(libcc2rs::is_lt(({ (*order.borrow()) })));
    assert!(libcc2rs::is_gt(
        ({
            p1_defaulted_three_way_Version::operator_cmp(
                new_version.as_pointer(),
                old_version.as_pointer(),
            )
        })
    ));
    assert!(libcc2rs::is_eq(
        ({
            p1_defaulted_three_way_Version::operator_cmp(
                old_version.as_pointer(),
                old_version.as_pointer(),
            )
        })
    ));
    assert!(
        ({
            p1_defaulted_three_way_Version::operator_eq(
                old_version.as_pointer(),
                old_version.as_pointer(),
            )
        })
    );
    assert!(libcc2rs::is_lt(
        ({
            p1_defaulted_three_way_Version::operator_cmp(
                old_version.as_pointer(),
                new_version.as_pointer(),
            )
        })
    ));
    assert!(libcc2rs::is_gteq(
        ({
            p1_defaulted_three_way_Version::operator_cmp(
                new_version.as_pointer(),
                old_version.as_pointer(),
            )
        })
    ));
}
thread_local!(
    pub static three_way_calls_1: Value<i32> = Rc::new(RefCell::new(0));
);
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
#[byte_size(4)]
pub struct p1_user_written_three_way_Money {
    #[offset(0)]
    pub cents: i32,
}
impl p1_user_written_three_way_Money {
    pub fn operator_eq(this: Ptr<Self>, other: Ptr<p1_user_written_three_way_Money>) -> bool {
        return ({ this.with(|__s| __s.cents) } == { other.with(|__s| __s.cents) });
    }
    pub fn operator_cmp(
        this: Ptr<Self>,
        other: Ptr<p1_user_written_three_way_Money>,
    ) -> libcc2rs::StrongOrdering {
        (*three_way_calls_1.with(Value::clone).borrow_mut()).prefix_inc();
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(this.with(|__s| __s.cents)),
            &(other.with(|__s| __s.cents)),
        ));
    }
}
impl Cpp17EqualityComparable for p1_user_written_three_way_Money {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<p1_user_written_three_way_Money>>,
        __rhs: LvalueRef<Const<p1_user_written_three_way_Money>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ p1_user_written_three_way_Money::operator_eq((__lhs).clone(), (__rhs).clone()) }),
        );
    }
    fn is_equal(
        __lhs: LvalueRef<Const<p1_user_written_three_way_Money>>,
        __rhs: LvalueRef<Const<p1_user_written_three_way_Money>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            p1_user_written_three_way_Money::operator_eq((__lhs).clone(), (__rhs).clone())
        });
    }
}
impl WeaklyEqualityComparableWith for p1_user_written_three_way_Money {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<p1_user_written_three_way_Money>>,
        __rhs: LvalueRef<Const<p1_user_written_three_way_Money>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            !({ p1_user_written_three_way_Money::operator_eq((__lhs).clone(), (__rhs).clone()) }),
        );
    }
    fn is_not_equal(
        __lhs: LvalueRef<Const<p1_user_written_three_way_Money>>,
        __rhs: LvalueRef<Const<p1_user_written_three_way_Money>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return !({
            p1_user_written_three_way_Money::operator_eq((__lhs).clone(), (__rhs).clone())
        });
    }
}
impl LessThanComparable for p1_user_written_three_way_Money {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<p1_user_written_three_way_Money>>,
        __rhs: LvalueRef<Const<p1_user_written_three_way_Money>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({ p1_user_written_three_way_Money::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_less(
        __lhs: LvalueRef<Const<p1_user_written_three_way_Money>>,
        __rhs: LvalueRef<Const<p1_user_written_three_way_Money>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(
            ({ p1_user_written_three_way_Money::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        );
    }
}
impl PartiallyOrderedWith for p1_user_written_three_way_Money {
    type LessResult = bool;
    fn less(
        __return: Ptr<Self::LessResult>,
        __lhs: LvalueRef<Const<p1_user_written_three_way_Money>>,
        __rhs: LvalueRef<Const<p1_user_written_three_way_Money>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({ p1_user_written_three_way_Money::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_less(
        __lhs: LvalueRef<Const<p1_user_written_three_way_Money>>,
        __rhs: LvalueRef<Const<p1_user_written_three_way_Money>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(
            ({ p1_user_written_three_way_Money::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        );
    }
    type GreaterResult = bool;
    fn greater(
        __return: Ptr<Self::GreaterResult>,
        __lhs: LvalueRef<Const<p1_user_written_three_way_Money>>,
        __rhs: LvalueRef<Const<p1_user_written_three_way_Money>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gt(
            ({ p1_user_written_three_way_Money::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_greater(
        __lhs: LvalueRef<Const<p1_user_written_three_way_Money>>,
        __rhs: LvalueRef<Const<p1_user_written_three_way_Money>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gt(
            ({ p1_user_written_three_way_Money::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        );
    }
    type LessEqualResult = bool;
    fn less_equal(
        __return: Ptr<Self::LessEqualResult>,
        __lhs: LvalueRef<Const<p1_user_written_three_way_Money>>,
        __rhs: LvalueRef<Const<p1_user_written_three_way_Money>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lteq(
            ({ p1_user_written_three_way_Money::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_less_equal(
        __lhs: LvalueRef<Const<p1_user_written_three_way_Money>>,
        __rhs: LvalueRef<Const<p1_user_written_three_way_Money>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lteq(
            ({ p1_user_written_three_way_Money::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        );
    }
    type GreaterEqualResult = bool;
    fn greater_equal(
        __return: Ptr<Self::GreaterEqualResult>,
        __lhs: LvalueRef<Const<p1_user_written_three_way_Money>>,
        __rhs: LvalueRef<Const<p1_user_written_three_way_Money>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gteq(
            ({ p1_user_written_three_way_Money::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_greater_equal(
        __lhs: LvalueRef<Const<p1_user_written_three_way_Money>>,
        __rhs: LvalueRef<Const<p1_user_written_three_way_Money>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gteq(
            ({ p1_user_written_three_way_Money::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        );
    }
}
impl ThreeWayComparable for p1_user_written_three_way_Money {
    type Category = libcc2rs::StrongOrdering;
    fn three_way(
        __lhs: LvalueRef<Const<p1_user_written_three_way_Money>>,
        __rhs: LvalueRef<Const<p1_user_written_three_way_Money>>,
    ) -> Self::Category {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            p1_user_written_three_way_Money::operator_cmp((__lhs).clone(), (__rhs).clone())
        });
    }
}
const _: () = assert!(true, "std::three_way_comparable<Money>");
pub fn test_2() {
    let small: Value<p1_user_written_three_way_Money> =
        Rc::new(RefCell::new(p1_user_written_three_way_Money { cents: 150 }));
    let large: Value<p1_user_written_three_way_Money> =
        Rc::new(RefCell::new(p1_user_written_three_way_Money { cents: 900 }));
    assert!(libcc2rs::is_lt(
        ({
            p1_user_written_three_way_Money::operator_cmp(small.as_pointer(), large.as_pointer())
        })
    ));
    assert!(libcc2rs::is_lt(
        ({
            p1_user_written_three_way_Money::operator_cmp(small.as_pointer(), large.as_pointer())
        })
    ));
    assert!(libcc2rs::is_gt(
        ({
            p1_user_written_three_way_Money::operator_cmp(large.as_pointer(), small.as_pointer())
        })
    ));
    assert!(libcc2rs::is_lteq(
        ({
            p1_user_written_three_way_Money::operator_cmp(small.as_pointer(), small.as_pointer())
        })
    ));
    assert!(libcc2rs::is_gteq(
        ({
            p1_user_written_three_way_Money::operator_cmp(large.as_pointer(), small.as_pointer())
        })
    ));
    assert!((three_way_calls_1.with(|rc| *rc.borrow()) == 5));
    assert!(
        ({ p1_user_written_three_way_Money::operator_eq(small.as_pointer(), small.as_pointer(),) })
    );
    assert!((three_way_calls_1.with(|rc| *rc.borrow()) == 5));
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
pub struct p1_weaker_category_Temperature {
    #[offset(0)]
    pub degrees: f64,
}
impl p1_weaker_category_Temperature {
    pub fn operator_eq(this: Ptr<Self>, other: Ptr<p1_weaker_category_Temperature>) -> bool {
        return ({ this.with(|__s| __s.degrees) } == { other.with(|__s| __s.degrees) });
    }
    pub fn operator_cmp(
        this: Ptr<Self>,
        other: Ptr<p1_weaker_category_Temperature>,
    ) -> libcc2rs::PartialOrdering {
        return libcc2rs::PartialOrdering::from(std::cmp::PartialOrd::partial_cmp(
            &(this.with(|__s| __s.degrees)),
            &(other.with(|__s| __s.degrees)),
        ));
    }
}
impl Cpp17EqualityComparable for p1_weaker_category_Temperature {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<p1_weaker_category_Temperature>>,
        __rhs: LvalueRef<Const<p1_weaker_category_Temperature>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ p1_weaker_category_Temperature::operator_eq((__lhs).clone(), (__rhs).clone()) }),
        );
    }
    fn is_equal(
        __lhs: LvalueRef<Const<p1_weaker_category_Temperature>>,
        __rhs: LvalueRef<Const<p1_weaker_category_Temperature>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ p1_weaker_category_Temperature::operator_eq((__lhs).clone(), (__rhs).clone()) });
    }
}
impl WeaklyEqualityComparableWith for p1_weaker_category_Temperature {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<p1_weaker_category_Temperature>>,
        __rhs: LvalueRef<Const<p1_weaker_category_Temperature>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            !({ p1_weaker_category_Temperature::operator_eq((__lhs).clone(), (__rhs).clone()) }),
        );
    }
    fn is_not_equal(
        __lhs: LvalueRef<Const<p1_weaker_category_Temperature>>,
        __rhs: LvalueRef<Const<p1_weaker_category_Temperature>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return !({
            p1_weaker_category_Temperature::operator_eq((__lhs).clone(), (__rhs).clone())
        });
    }
}
impl LessThanComparable for p1_weaker_category_Temperature {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<p1_weaker_category_Temperature>>,
        __rhs: LvalueRef<Const<p1_weaker_category_Temperature>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({ p1_weaker_category_Temperature::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_less(
        __lhs: LvalueRef<Const<p1_weaker_category_Temperature>>,
        __rhs: LvalueRef<Const<p1_weaker_category_Temperature>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(
            ({ p1_weaker_category_Temperature::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        );
    }
}
impl PartiallyOrderedWith for p1_weaker_category_Temperature {
    type LessResult = bool;
    fn less(
        __return: Ptr<Self::LessResult>,
        __lhs: LvalueRef<Const<p1_weaker_category_Temperature>>,
        __rhs: LvalueRef<Const<p1_weaker_category_Temperature>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({ p1_weaker_category_Temperature::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_less(
        __lhs: LvalueRef<Const<p1_weaker_category_Temperature>>,
        __rhs: LvalueRef<Const<p1_weaker_category_Temperature>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(
            ({ p1_weaker_category_Temperature::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        );
    }
    type GreaterResult = bool;
    fn greater(
        __return: Ptr<Self::GreaterResult>,
        __lhs: LvalueRef<Const<p1_weaker_category_Temperature>>,
        __rhs: LvalueRef<Const<p1_weaker_category_Temperature>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gt(
            ({ p1_weaker_category_Temperature::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_greater(
        __lhs: LvalueRef<Const<p1_weaker_category_Temperature>>,
        __rhs: LvalueRef<Const<p1_weaker_category_Temperature>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gt(
            ({ p1_weaker_category_Temperature::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        );
    }
    type LessEqualResult = bool;
    fn less_equal(
        __return: Ptr<Self::LessEqualResult>,
        __lhs: LvalueRef<Const<p1_weaker_category_Temperature>>,
        __rhs: LvalueRef<Const<p1_weaker_category_Temperature>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lteq(
            ({ p1_weaker_category_Temperature::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_less_equal(
        __lhs: LvalueRef<Const<p1_weaker_category_Temperature>>,
        __rhs: LvalueRef<Const<p1_weaker_category_Temperature>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lteq(
            ({ p1_weaker_category_Temperature::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        );
    }
    type GreaterEqualResult = bool;
    fn greater_equal(
        __return: Ptr<Self::GreaterEqualResult>,
        __lhs: LvalueRef<Const<p1_weaker_category_Temperature>>,
        __rhs: LvalueRef<Const<p1_weaker_category_Temperature>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gteq(
            ({ p1_weaker_category_Temperature::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_greater_equal(
        __lhs: LvalueRef<Const<p1_weaker_category_Temperature>>,
        __rhs: LvalueRef<Const<p1_weaker_category_Temperature>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gteq(
            ({ p1_weaker_category_Temperature::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        );
    }
}
impl ThreeWayComparable for p1_weaker_category_Temperature {
    type Category = libcc2rs::PartialOrdering;
    fn three_way(
        __lhs: LvalueRef<Const<p1_weaker_category_Temperature>>,
        __rhs: LvalueRef<Const<p1_weaker_category_Temperature>>,
    ) -> Self::Category {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            p1_weaker_category_Temperature::operator_cmp((__lhs).clone(), (__rhs).clone())
        });
    }
}
const _: () = assert!(true, "std::three_way_comparable<Temperature>");
const _: () = assert!(
    !(false),
    "!std::three_way_comparable<Temperature, std::strong_ordering>"
);
pub fn test_3() {
    let cold: Value<p1_weaker_category_Temperature> =
        Rc::new(RefCell::new(p1_weaker_category_Temperature {
            degrees: -5_f64,
        }));
    let warm: Value<p1_weaker_category_Temperature> =
        Rc::new(RefCell::new(p1_weaker_category_Temperature {
            degrees: 21.5_f64,
        }));
    let order: Value<libcc2rs::PartialOrdering> = Rc::new(RefCell::new(
        ({ p1_weaker_category_Temperature::operator_cmp(cold.as_pointer(), warm.as_pointer()) }),
    ));
    assert!(libcc2rs::is_lt(({ (*order.borrow()) })));
    assert!(libcc2rs::is_lt(
        ({ p1_weaker_category_Temperature::operator_cmp(cold.as_pointer(), warm.as_pointer(),) })
    ));
    assert!(libcc2rs::is_gteq(
        ({ p1_weaker_category_Temperature::operator_cmp(warm.as_pointer(), cold.as_pointer(),) })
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
#[byte_size(4)]
pub struct p1_three_way_without_equality_Rank {
    #[offset(0)]
    pub value: i32,
}
impl p1_three_way_without_equality_Rank {
    pub fn operator_cmp(
        this: Ptr<Self>,
        other: Ptr<p1_three_way_without_equality_Rank>,
    ) -> libcc2rs::StrongOrdering {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(this.with(|__s| __s.value)),
            &(other.with(|__s| __s.value)),
        ));
    }
}
impl LessThanComparable for p1_three_way_without_equality_Rank {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<p1_three_way_without_equality_Rank>>,
        __rhs: LvalueRef<Const<p1_three_way_without_equality_Rank>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({
                p1_three_way_without_equality_Rank::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        ));
    }
    fn is_less(
        __lhs: LvalueRef<Const<p1_three_way_without_equality_Rank>>,
        __rhs: LvalueRef<Const<p1_three_way_without_equality_Rank>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(
            ({
                p1_three_way_without_equality_Rank::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        );
    }
}
impl PartiallyOrderedWith for p1_three_way_without_equality_Rank {
    type LessResult = bool;
    fn less(
        __return: Ptr<Self::LessResult>,
        __lhs: LvalueRef<Const<p1_three_way_without_equality_Rank>>,
        __rhs: LvalueRef<Const<p1_three_way_without_equality_Rank>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({
                p1_three_way_without_equality_Rank::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        ));
    }
    fn is_less(
        __lhs: LvalueRef<Const<p1_three_way_without_equality_Rank>>,
        __rhs: LvalueRef<Const<p1_three_way_without_equality_Rank>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(
            ({
                p1_three_way_without_equality_Rank::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        );
    }
    type GreaterResult = bool;
    fn greater(
        __return: Ptr<Self::GreaterResult>,
        __lhs: LvalueRef<Const<p1_three_way_without_equality_Rank>>,
        __rhs: LvalueRef<Const<p1_three_way_without_equality_Rank>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gt(
            ({
                p1_three_way_without_equality_Rank::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        ));
    }
    fn is_greater(
        __lhs: LvalueRef<Const<p1_three_way_without_equality_Rank>>,
        __rhs: LvalueRef<Const<p1_three_way_without_equality_Rank>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gt(
            ({
                p1_three_way_without_equality_Rank::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        );
    }
    type LessEqualResult = bool;
    fn less_equal(
        __return: Ptr<Self::LessEqualResult>,
        __lhs: LvalueRef<Const<p1_three_way_without_equality_Rank>>,
        __rhs: LvalueRef<Const<p1_three_way_without_equality_Rank>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lteq(
            ({
                p1_three_way_without_equality_Rank::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        ));
    }
    fn is_less_equal(
        __lhs: LvalueRef<Const<p1_three_way_without_equality_Rank>>,
        __rhs: LvalueRef<Const<p1_three_way_without_equality_Rank>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lteq(
            ({
                p1_three_way_without_equality_Rank::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        );
    }
    type GreaterEqualResult = bool;
    fn greater_equal(
        __return: Ptr<Self::GreaterEqualResult>,
        __lhs: LvalueRef<Const<p1_three_way_without_equality_Rank>>,
        __rhs: LvalueRef<Const<p1_three_way_without_equality_Rank>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gteq(
            ({
                p1_three_way_without_equality_Rank::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        ));
    }
    fn is_greater_equal(
        __lhs: LvalueRef<Const<p1_three_way_without_equality_Rank>>,
        __rhs: LvalueRef<Const<p1_three_way_without_equality_Rank>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gteq(
            ({
                p1_three_way_without_equality_Rank::operator_cmp((__lhs).clone(), (__rhs).clone())
            }),
        );
    }
}
const _: () = assert!(!(false), "!std::three_way_comparable<Rank>");
pub fn test_4() {
    let low: Value<p1_three_way_without_equality_Rank> =
        Rc::new(RefCell::new(p1_three_way_without_equality_Rank {
            value: 1,
        }));
    let high: Value<p1_three_way_without_equality_Rank> =
        Rc::new(RefCell::new(p1_three_way_without_equality_Rank {
            value: 2,
        }));
    assert!(libcc2rs::is_lt(
        ({
            p1_three_way_without_equality_Rank::operator_cmp(low.as_pointer(), high.as_pointer())
        })
    ));
    assert!(libcc2rs::is_lt(
        ({
            p1_three_way_without_equality_Rank::operator_cmp(low.as_pointer(), high.as_pointer())
        })
    ));
    assert!(libcc2rs::is_gteq(
        ({
            p1_three_way_without_equality_Rank::operator_cmp(high.as_pointer(), low.as_pointer())
        })
    ));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_2() });
    ({ test_3() });
    ({ test_4() });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = three_way_calls_1.with(|_| ());
}
