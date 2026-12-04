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
    comparison!(
        Cpp17EqualityComparable,
        equal,
        is_equal,
        EqualResult = bool,
        p1_defaulted_three_way_Version,
        |__lhs, __rhs| {
            ({ p1_defaulted_three_way_Version::operator_eq((__lhs).clone(), (__rhs).clone()) })
        }
    );
}
impl WeaklyEqualityComparableWith for p1_defaulted_three_way_Version {
    comparison!(
        WeaklyEqualityComparableWith,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        p1_defaulted_three_way_Version,
        |__lhs, __rhs| {
            !({ p1_defaulted_three_way_Version::operator_eq((__lhs).clone(), (__rhs).clone()) })
        }
    );
}
impl LessThanComparable for p1_defaulted_three_way_Version {
    comparison!(
        LessThanComparable,
        less,
        is_less,
        Result = bool,
        p1_defaulted_three_way_Version,
        |__lhs, __rhs| {
            libcc2rs::is_lt(
                ({
                    p1_defaulted_three_way_Version::operator_cmp((__lhs).clone(), (__rhs).clone())
                }),
            )
        }
    );
}
impl PartiallyOrderedWith for p1_defaulted_three_way_Version {
    comparison!(
        PartiallyOrderedWith,
        less,
        is_less,
        LessResult = bool,
        p1_defaulted_three_way_Version,
        |__lhs, __rhs| {
            libcc2rs::is_lt(
                ({
                    p1_defaulted_three_way_Version::operator_cmp((__lhs).clone(), (__rhs).clone())
                }),
            )
        }
    );
    comparison!(
        PartiallyOrderedWith,
        greater,
        is_greater,
        GreaterResult = bool,
        p1_defaulted_three_way_Version,
        |__lhs, __rhs| {
            libcc2rs::is_gt(
                ({
                    p1_defaulted_three_way_Version::operator_cmp((__lhs).clone(), (__rhs).clone())
                }),
            )
        }
    );
    comparison!(
        PartiallyOrderedWith,
        less_equal,
        is_less_equal,
        LessEqualResult = bool,
        p1_defaulted_three_way_Version,
        |__lhs, __rhs| {
            libcc2rs::is_lteq(
                ({
                    p1_defaulted_three_way_Version::operator_cmp((__lhs).clone(), (__rhs).clone())
                }),
            )
        }
    );
    comparison!(
        PartiallyOrderedWith,
        greater_equal,
        is_greater_equal,
        GreaterEqualResult = bool,
        p1_defaulted_three_way_Version,
        |__lhs, __rhs| {
            libcc2rs::is_gteq(
                ({
                    p1_defaulted_three_way_Version::operator_cmp((__lhs).clone(), (__rhs).clone())
                }),
            )
        }
    );
}
impl ThreeWayComparable for p1_defaulted_three_way_Version {
    comparison!(
        ThreeWayComparable,
        three_way,
        Category = libcc2rs::StrongOrdering,
        |__lhs, __rhs| {
            ({ p1_defaulted_three_way_Version::operator_cmp((__lhs).clone(), (__rhs).clone()) })
        }
    );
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
    comparison!(
        Cpp17EqualityComparable,
        equal,
        is_equal,
        EqualResult = bool,
        p1_user_written_three_way_Money,
        |__lhs, __rhs| {
            ({ p1_user_written_three_way_Money::operator_eq((__lhs).clone(), (__rhs).clone()) })
        }
    );
}
impl WeaklyEqualityComparableWith for p1_user_written_three_way_Money {
    comparison!(
        WeaklyEqualityComparableWith,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        p1_user_written_three_way_Money,
        |__lhs, __rhs| {
            !({ p1_user_written_three_way_Money::operator_eq((__lhs).clone(), (__rhs).clone()) })
        }
    );
}
impl LessThanComparable for p1_user_written_three_way_Money {
    comparison!(
        LessThanComparable,
        less,
        is_less,
        Result = bool,
        p1_user_written_three_way_Money,
        |__lhs, __rhs| {
            libcc2rs::is_lt(
                ({
                    p1_user_written_three_way_Money::operator_cmp((__lhs).clone(), (__rhs).clone())
                }),
            )
        }
    );
}
impl PartiallyOrderedWith for p1_user_written_three_way_Money {
    comparison!(
        PartiallyOrderedWith,
        less,
        is_less,
        LessResult = bool,
        p1_user_written_three_way_Money,
        |__lhs, __rhs| {
            libcc2rs::is_lt(
                ({
                    p1_user_written_three_way_Money::operator_cmp((__lhs).clone(), (__rhs).clone())
                }),
            )
        }
    );
    comparison!(
        PartiallyOrderedWith,
        greater,
        is_greater,
        GreaterResult = bool,
        p1_user_written_three_way_Money,
        |__lhs, __rhs| {
            libcc2rs::is_gt(
                ({
                    p1_user_written_three_way_Money::operator_cmp((__lhs).clone(), (__rhs).clone())
                }),
            )
        }
    );
    comparison!(
        PartiallyOrderedWith,
        less_equal,
        is_less_equal,
        LessEqualResult = bool,
        p1_user_written_three_way_Money,
        |__lhs, __rhs| {
            libcc2rs::is_lteq(
                ({
                    p1_user_written_three_way_Money::operator_cmp((__lhs).clone(), (__rhs).clone())
                }),
            )
        }
    );
    comparison!(
        PartiallyOrderedWith,
        greater_equal,
        is_greater_equal,
        GreaterEqualResult = bool,
        p1_user_written_three_way_Money,
        |__lhs, __rhs| {
            libcc2rs::is_gteq(
                ({
                    p1_user_written_three_way_Money::operator_cmp((__lhs).clone(), (__rhs).clone())
                }),
            )
        }
    );
}
impl ThreeWayComparable for p1_user_written_three_way_Money {
    comparison!(
        ThreeWayComparable,
        three_way,
        Category = libcc2rs::StrongOrdering,
        |__lhs, __rhs| {
            ({ p1_user_written_three_way_Money::operator_cmp((__lhs).clone(), (__rhs).clone()) })
        }
    );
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
    comparison!(
        Cpp17EqualityComparable,
        equal,
        is_equal,
        EqualResult = bool,
        p1_weaker_category_Temperature,
        |__lhs, __rhs| {
            ({ p1_weaker_category_Temperature::operator_eq((__lhs).clone(), (__rhs).clone()) })
        }
    );
}
impl WeaklyEqualityComparableWith for p1_weaker_category_Temperature {
    comparison!(
        WeaklyEqualityComparableWith,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        p1_weaker_category_Temperature,
        |__lhs, __rhs| {
            !({ p1_weaker_category_Temperature::operator_eq((__lhs).clone(), (__rhs).clone()) })
        }
    );
}
impl LessThanComparable for p1_weaker_category_Temperature {
    comparison!(
        LessThanComparable,
        less,
        is_less,
        Result = bool,
        p1_weaker_category_Temperature,
        |__lhs, __rhs| {
            libcc2rs::is_lt(
                ({
                    p1_weaker_category_Temperature::operator_cmp((__lhs).clone(), (__rhs).clone())
                }),
            )
        }
    );
}
impl PartiallyOrderedWith for p1_weaker_category_Temperature {
    comparison!(
        PartiallyOrderedWith,
        less,
        is_less,
        LessResult = bool,
        p1_weaker_category_Temperature,
        |__lhs, __rhs| {
            libcc2rs::is_lt(
                ({
                    p1_weaker_category_Temperature::operator_cmp((__lhs).clone(), (__rhs).clone())
                }),
            )
        }
    );
    comparison!(
        PartiallyOrderedWith,
        greater,
        is_greater,
        GreaterResult = bool,
        p1_weaker_category_Temperature,
        |__lhs, __rhs| {
            libcc2rs::is_gt(
                ({
                    p1_weaker_category_Temperature::operator_cmp((__lhs).clone(), (__rhs).clone())
                }),
            )
        }
    );
    comparison!(
        PartiallyOrderedWith,
        less_equal,
        is_less_equal,
        LessEqualResult = bool,
        p1_weaker_category_Temperature,
        |__lhs, __rhs| {
            libcc2rs::is_lteq(
                ({
                    p1_weaker_category_Temperature::operator_cmp((__lhs).clone(), (__rhs).clone())
                }),
            )
        }
    );
    comparison!(
        PartiallyOrderedWith,
        greater_equal,
        is_greater_equal,
        GreaterEqualResult = bool,
        p1_weaker_category_Temperature,
        |__lhs, __rhs| {
            libcc2rs::is_gteq(
                ({
                    p1_weaker_category_Temperature::operator_cmp((__lhs).clone(), (__rhs).clone())
                }),
            )
        }
    );
}
impl ThreeWayComparable for p1_weaker_category_Temperature {
    comparison!(
        ThreeWayComparable,
        three_way,
        Category = libcc2rs::PartialOrdering,
        |__lhs, __rhs| {
            ({ p1_weaker_category_Temperature::operator_cmp((__lhs).clone(), (__rhs).clone()) })
        }
    );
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
    comparison!(
        LessThanComparable,
        less,
        is_less,
        Result = bool,
        p1_three_way_without_equality_Rank,
        |__lhs, __rhs| {
            libcc2rs::is_lt(
                ({
                    p1_three_way_without_equality_Rank::operator_cmp(
                        (__lhs).clone(),
                        (__rhs).clone(),
                    )
                }),
            )
        }
    );
}
impl PartiallyOrderedWith for p1_three_way_without_equality_Rank {
    comparison!(
        PartiallyOrderedWith,
        less,
        is_less,
        LessResult = bool,
        p1_three_way_without_equality_Rank,
        |__lhs, __rhs| {
            libcc2rs::is_lt(
                ({
                    p1_three_way_without_equality_Rank::operator_cmp(
                        (__lhs).clone(),
                        (__rhs).clone(),
                    )
                }),
            )
        }
    );
    comparison!(
        PartiallyOrderedWith,
        greater,
        is_greater,
        GreaterResult = bool,
        p1_three_way_without_equality_Rank,
        |__lhs, __rhs| {
            libcc2rs::is_gt(
                ({
                    p1_three_way_without_equality_Rank::operator_cmp(
                        (__lhs).clone(),
                        (__rhs).clone(),
                    )
                }),
            )
        }
    );
    comparison!(
        PartiallyOrderedWith,
        less_equal,
        is_less_equal,
        LessEqualResult = bool,
        p1_three_way_without_equality_Rank,
        |__lhs, __rhs| {
            libcc2rs::is_lteq(
                ({
                    p1_three_way_without_equality_Rank::operator_cmp(
                        (__lhs).clone(),
                        (__rhs).clone(),
                    )
                }),
            )
        }
    );
    comparison!(
        PartiallyOrderedWith,
        greater_equal,
        is_greater_equal,
        GreaterEqualResult = bool,
        p1_three_way_without_equality_Rank,
        |__lhs, __rhs| {
            libcc2rs::is_gteq(
                ({
                    p1_three_way_without_equality_Rank::operator_cmp(
                        (__lhs).clone(),
                        (__rhs).clone(),
                    )
                }),
            )
        }
    );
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
