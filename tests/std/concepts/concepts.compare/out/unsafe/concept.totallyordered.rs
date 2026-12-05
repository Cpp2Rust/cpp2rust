extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut greater_calls_0: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut less_equal_calls_1: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut greater_equal_calls_2: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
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
pub struct p1_each_relation_is_an_operator_Score {
    pub points: i32,
}
impl p1_each_relation_is_an_operator_Score {
    pub unsafe fn operator_eq(
        this: *const Self,
        other: *const p1_each_relation_is_an_operator_Score,
    ) -> bool {
        return (((*this).points) == ((*other).points));
    }
    pub unsafe fn operator_lt(
        this: *const Self,
        other: *const p1_each_relation_is_an_operator_Score,
    ) -> bool {
        return (((*this).points) < ((*other).points));
    }
    pub unsafe fn operator_gt(
        this: *const Self,
        other: *const p1_each_relation_is_an_operator_Score,
    ) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut greater_calls_0)).prefix_inc();
        return (((*this).points) > ((*other).points));
    }
    pub unsafe fn operator_le(
        this: *const Self,
        other: *const p1_each_relation_is_an_operator_Score,
    ) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut less_equal_calls_1)).prefix_inc();
        return (((*this).points) <= ((*other).points));
    }
    pub unsafe fn operator_ge(
        this: *const Self,
        other: *const p1_each_relation_is_an_operator_Score,
    ) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut greater_equal_calls_2)).prefix_inc();
        return (((*this).points) >= ((*other).points));
    }
}
impl Cpp17EqualityComparableUnsafe for p1_each_relation_is_an_operator_Score {
    comparison_unsafe!(
        Cpp17EqualityComparableUnsafe,
        equal,
        is_equal,
        EqualResult = bool,
        p1_each_relation_is_an_operator_Score,
        |__lhs, __rhs| {
            (unsafe {
                p1_each_relation_is_an_operator_Score::operator_eq(&raw const (*__lhs), __rhs)
            })
        }
    );
}
impl NotEqualComparableUnsafe for p1_each_relation_is_an_operator_Score {
    comparison_unsafe!(
        NotEqualComparableUnsafe,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        p1_each_relation_is_an_operator_Score,
        |__lhs, __rhs| {
            !(unsafe {
                p1_each_relation_is_an_operator_Score::operator_eq(&raw const (*__lhs), __rhs)
            })
        }
    );
}
impl LessThanComparableUnsafe for p1_each_relation_is_an_operator_Score {
    comparison_unsafe!(
        LessThanComparableUnsafe,
        less,
        is_less,
        Result = bool,
        p1_each_relation_is_an_operator_Score,
        |__lhs, __rhs| {
            (unsafe {
                p1_each_relation_is_an_operator_Score::operator_lt(&raw const (*__lhs), __rhs)
            })
        }
    );
}
impl GreaterThanComparableUnsafe for p1_each_relation_is_an_operator_Score {
    comparison_unsafe!(
        GreaterThanComparableUnsafe,
        greater,
        is_greater,
        GreaterResult = bool,
        p1_each_relation_is_an_operator_Score,
        |__lhs, __rhs| {
            (unsafe {
                p1_each_relation_is_an_operator_Score::operator_gt(&raw const (*__lhs), __rhs)
            })
        }
    );
}
impl LessEqualComparableUnsafe for p1_each_relation_is_an_operator_Score {
    comparison_unsafe!(
        LessEqualComparableUnsafe,
        less_equal,
        is_less_equal,
        LessEqualResult = bool,
        p1_each_relation_is_an_operator_Score,
        |__lhs, __rhs| {
            (unsafe {
                p1_each_relation_is_an_operator_Score::operator_le(&raw const (*__lhs), __rhs)
            })
        }
    );
}
impl GreaterEqualComparableUnsafe for p1_each_relation_is_an_operator_Score {
    comparison_unsafe!(
        GreaterEqualComparableUnsafe,
        greater_equal,
        is_greater_equal,
        GreaterEqualResult = bool,
        p1_each_relation_is_an_operator_Score,
        |__lhs, __rhs| {
            (unsafe {
                p1_each_relation_is_an_operator_Score::operator_ge(&raw const (*__lhs), __rhs)
            })
        }
    );
}
pub unsafe fn test_3() {
    let mut low: p1_each_relation_is_an_operator_Score =
        p1_each_relation_is_an_operator_Score { points: 10 };
    let mut high: p1_each_relation_is_an_operator_Score =
        p1_each_relation_is_an_operator_Score { points: 20 };
    assert!(
        (unsafe { p1_each_relation_is_an_operator_Score::operator_lt(&raw const low, &high,) })
    );
    assert!(
        (unsafe { p1_each_relation_is_an_operator_Score::operator_gt(&raw const high, &low,) })
    );
    assert!(
        (unsafe { p1_each_relation_is_an_operator_Score::operator_le(&raw const low, &high,) })
    );
    assert!(
        (unsafe {
            let _other: *const p1_each_relation_is_an_operator_Score = &low;
            p1_each_relation_is_an_operator_Score::operator_le(&raw const low, _other)
        })
    );
    assert!(
        (unsafe { p1_each_relation_is_an_operator_Score::operator_ge(&raw const high, &low,) })
    );
    assert!(
        !(unsafe { p1_each_relation_is_an_operator_Score::operator_ge(&raw const low, &high,) })
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut greater_calls_0)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut less_equal_calls_1)) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut greater_equal_calls_2)) == (2)));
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
pub struct p1_relations_from_three_way_Level {
    pub depth: i32,
}
impl p1_relations_from_three_way_Level {
    pub unsafe fn operator_eq(
        this: *const Self,
        other: *const p1_relations_from_three_way_Level,
    ) -> bool {
        return (((*this).depth) == ((*other).depth));
    }
    pub unsafe fn operator_cmp(
        this: *const Self,
        other: *const p1_relations_from_three_way_Level,
    ) -> libcc2rs::StrongOrdering {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &((*this).depth),
            &((*other).depth),
        ));
    }
}
impl Cpp17EqualityComparableUnsafe for p1_relations_from_three_way_Level {
    comparison_unsafe!(
        Cpp17EqualityComparableUnsafe,
        equal,
        is_equal,
        EqualResult = bool,
        p1_relations_from_three_way_Level,
        |__lhs, __rhs| {
            (unsafe { p1_relations_from_three_way_Level::operator_eq(&raw const (*__lhs), __rhs) })
        }
    );
}
impl NotEqualComparableUnsafe for p1_relations_from_three_way_Level {
    comparison_unsafe!(
        NotEqualComparableUnsafe,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        p1_relations_from_three_way_Level,
        |__lhs, __rhs| {
            !(unsafe { p1_relations_from_three_way_Level::operator_eq(&raw const (*__lhs), __rhs) })
        }
    );
}
impl LessThanComparableUnsafe for p1_relations_from_three_way_Level {
    comparison_unsafe!(
        LessThanComparableUnsafe,
        less,
        is_less,
        Result = bool,
        p1_relations_from_three_way_Level,
        |__lhs, __rhs| {
            libcc2rs::is_lt(
                (unsafe {
                    p1_relations_from_three_way_Level::operator_cmp(&raw const (*__lhs), __rhs)
                }),
            )
        }
    );
}
impl GreaterThanComparableUnsafe for p1_relations_from_three_way_Level {
    comparison_unsafe!(
        GreaterThanComparableUnsafe,
        greater,
        is_greater,
        GreaterResult = bool,
        p1_relations_from_three_way_Level,
        |__lhs, __rhs| {
            libcc2rs::is_gt(
                (unsafe {
                    p1_relations_from_three_way_Level::operator_cmp(&raw const (*__lhs), __rhs)
                }),
            )
        }
    );
}
impl LessEqualComparableUnsafe for p1_relations_from_three_way_Level {
    comparison_unsafe!(
        LessEqualComparableUnsafe,
        less_equal,
        is_less_equal,
        LessEqualResult = bool,
        p1_relations_from_three_way_Level,
        |__lhs, __rhs| {
            libcc2rs::is_lteq(
                (unsafe {
                    p1_relations_from_three_way_Level::operator_cmp(&raw const (*__lhs), __rhs)
                }),
            )
        }
    );
}
impl GreaterEqualComparableUnsafe for p1_relations_from_three_way_Level {
    comparison_unsafe!(
        GreaterEqualComparableUnsafe,
        greater_equal,
        is_greater_equal,
        GreaterEqualResult = bool,
        p1_relations_from_three_way_Level,
        |__lhs, __rhs| {
            libcc2rs::is_gteq(
                (unsafe {
                    p1_relations_from_three_way_Level::operator_cmp(&raw const (*__lhs), __rhs)
                }),
            )
        }
    );
}
impl ThreeWayComparableUnsafe for p1_relations_from_three_way_Level {
    comparison_unsafe!(
        ThreeWayComparableUnsafe,
        three_way,
        Category = libcc2rs::StrongOrdering,
        |__lhs, __rhs| {
            (unsafe { p1_relations_from_three_way_Level::operator_cmp(&raw const (*__lhs), __rhs) })
        }
    );
}
pub unsafe fn test_4() {
    let mut shallow: p1_relations_from_three_way_Level =
        p1_relations_from_three_way_Level { depth: 1 };
    let mut deep: p1_relations_from_three_way_Level =
        p1_relations_from_three_way_Level { depth: 5 };
    assert!(libcc2rs::is_lt(
        (unsafe { p1_relations_from_three_way_Level::operator_cmp(&raw const shallow, &deep,) })
    ));
    assert!(libcc2rs::is_gt(
        (unsafe { p1_relations_from_three_way_Level::operator_cmp(&raw const deep, &shallow,) })
    ));
    assert!(libcc2rs::is_lteq(
        (unsafe { p1_relations_from_three_way_Level::operator_cmp(&raw const shallow, &deep,) })
    ));
    assert!(libcc2rs::is_lteq(
        (unsafe {
            let _other: *const p1_relations_from_three_way_Level = &shallow;
            p1_relations_from_three_way_Level::operator_cmp(&raw const shallow, _other)
        })
    ));
    assert!(libcc2rs::is_gteq(
        (unsafe { p1_relations_from_three_way_Level::operator_cmp(&raw const deep, &shallow,) })
    ));
    assert!(
        !(libcc2rs::is_gteq(
            (unsafe {
                p1_relations_from_three_way_Level::operator_cmp(&raw const shallow, &deep)
            })
        ))
    );
}
pub static mut greater_calls_5: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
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
pub struct p1_operator_preferred_over_three_way_Level {
    pub depth: i32,
}
impl p1_operator_preferred_over_three_way_Level {
    pub unsafe fn operator_cmp(
        this: *const Self,
        other: *const p1_operator_preferred_over_three_way_Level,
    ) -> libcc2rs::StrongOrdering {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &((*this).depth),
            &((*other).depth),
        ));
    }
    pub unsafe fn operator_gt(
        this: *const Self,
        other: *const p1_operator_preferred_over_three_way_Level,
    ) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut greater_calls_5)).prefix_inc();
        return (((*this).depth) > ((*other).depth));
    }
}
impl LessThanComparableUnsafe for p1_operator_preferred_over_three_way_Level {
    comparison_unsafe!(
        LessThanComparableUnsafe,
        less,
        is_less,
        Result = bool,
        p1_operator_preferred_over_three_way_Level,
        |__lhs, __rhs| {
            libcc2rs::is_lt(
                (unsafe {
                    p1_operator_preferred_over_three_way_Level::operator_cmp(
                        &raw const (*__lhs),
                        __rhs,
                    )
                }),
            )
        }
    );
}
impl GreaterThanComparableUnsafe for p1_operator_preferred_over_three_way_Level {
    comparison_unsafe!(
        GreaterThanComparableUnsafe,
        greater,
        is_greater,
        GreaterResult = bool,
        p1_operator_preferred_over_three_way_Level,
        |__lhs, __rhs| {
            (unsafe {
                p1_operator_preferred_over_three_way_Level::operator_gt(&raw const (*__lhs), __rhs)
            })
        }
    );
}
impl LessEqualComparableUnsafe for p1_operator_preferred_over_three_way_Level {
    comparison_unsafe!(
        LessEqualComparableUnsafe,
        less_equal,
        is_less_equal,
        LessEqualResult = bool,
        p1_operator_preferred_over_three_way_Level,
        |__lhs, __rhs| {
            libcc2rs::is_lteq(
                (unsafe {
                    p1_operator_preferred_over_three_way_Level::operator_cmp(
                        &raw const (*__lhs),
                        __rhs,
                    )
                }),
            )
        }
    );
}
impl GreaterEqualComparableUnsafe for p1_operator_preferred_over_three_way_Level {
    comparison_unsafe!(
        GreaterEqualComparableUnsafe,
        greater_equal,
        is_greater_equal,
        GreaterEqualResult = bool,
        p1_operator_preferred_over_three_way_Level,
        |__lhs, __rhs| {
            libcc2rs::is_gteq(
                (unsafe {
                    p1_operator_preferred_over_three_way_Level::operator_cmp(
                        &raw const (*__lhs),
                        __rhs,
                    )
                }),
            )
        }
    );
}
pub unsafe fn test_6() {
    let mut shallow: p1_operator_preferred_over_three_way_Level =
        p1_operator_preferred_over_three_way_Level { depth: 1 };
    let mut deep: p1_operator_preferred_over_three_way_Level =
        p1_operator_preferred_over_three_way_Level { depth: 5 };
    assert!(
        (unsafe {
            p1_operator_preferred_over_three_way_Level::operator_gt(&raw const deep, &shallow)
        })
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut greater_calls_5)) == (1)));
    assert!(libcc2rs::is_lt(
        (unsafe {
            p1_operator_preferred_over_three_way_Level::operator_cmp(&raw const shallow, &deep)
        })
    ));
    assert!(libcc2rs::is_gteq(
        (unsafe {
            p1_operator_preferred_over_three_way_Level::operator_cmp(&raw const deep, &shallow)
        })
    ));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut greater_calls_5)) == (1)));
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
pub struct p1_some_relations_Deadline {
    pub day: i32,
}
impl p1_some_relations_Deadline {
    pub unsafe fn operator_gt(this: *const Self, other: *const p1_some_relations_Deadline) -> bool {
        return (((*this).day) > ((*other).day));
    }
    pub unsafe fn operator_le(this: *const Self, other: *const p1_some_relations_Deadline) -> bool {
        return (((*this).day) <= ((*other).day));
    }
}
impl GreaterThanComparableUnsafe for p1_some_relations_Deadline {
    comparison_unsafe!(
        GreaterThanComparableUnsafe,
        greater,
        is_greater,
        GreaterResult = bool,
        p1_some_relations_Deadline,
        |__lhs, __rhs| {
            (unsafe { p1_some_relations_Deadline::operator_gt(&raw const (*__lhs), __rhs) })
        }
    );
}
impl LessEqualComparableUnsafe for p1_some_relations_Deadline {
    comparison_unsafe!(
        LessEqualComparableUnsafe,
        less_equal,
        is_less_equal,
        LessEqualResult = bool,
        p1_some_relations_Deadline,
        |__lhs, __rhs| {
            (unsafe { p1_some_relations_Deadline::operator_le(&raw const (*__lhs), __rhs) })
        }
    );
}
const _: () = assert!(!(false), "!std::totally_ordered<Deadline>");
pub unsafe fn test_7() {
    let mut early: p1_some_relations_Deadline = p1_some_relations_Deadline { day: 3 };
    let mut late: p1_some_relations_Deadline = p1_some_relations_Deadline { day: 9 };
    assert!((unsafe { p1_some_relations_Deadline::operator_gt(&raw const late, &early,) }));
    assert!(!(unsafe { p1_some_relations_Deadline::operator_gt(&raw const early, &late,) }));
    assert!((unsafe { p1_some_relations_Deadline::operator_le(&raw const early, &late,) }));
    assert!(
        (unsafe {
            let _other: *const p1_some_relations_Deadline = &early;
            p1_some_relations_Deadline::operator_le(&raw const early, _other)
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
pub struct p1_one_direction_with_other_type_Temperature {
    pub degrees: i32,
}
impl p1_one_direction_with_other_type_Temperature {
    pub unsafe fn operator_lt(this: *const Self, other: *const i32) -> bool {
        return (((*this).degrees) < (*other));
    }
    pub unsafe fn operator_ge(this: *const Self, other: *const i32) -> bool {
        return (((*this).degrees) >= (*other));
    }
}
impl LessThanComparableUnsafe<i32> for p1_one_direction_with_other_type_Temperature {
    comparison_unsafe!(
        LessThanComparableUnsafe<i32>,
        less,
        is_less,
        Result = bool,
        i32,
        |__lhs, __rhs| {
            (unsafe {
                p1_one_direction_with_other_type_Temperature::operator_lt(
                    &raw const (*__lhs),
                    __rhs,
                )
            })
        }
    );
}
impl GreaterEqualComparableUnsafe<i32> for p1_one_direction_with_other_type_Temperature {
    comparison_unsafe!(
        GreaterEqualComparableUnsafe<i32>,
        greater_equal,
        is_greater_equal,
        GreaterEqualResult = bool,
        i32,
        |__lhs, __rhs| {
            (unsafe {
                p1_one_direction_with_other_type_Temperature::operator_ge(
                    &raw const (*__lhs),
                    __rhs,
                )
            })
        }
    );
}
const _: () = assert!(!(false), "!std::totally_ordered_with<Temperature, int>");
pub unsafe fn test_8() {
    let mut cold: p1_one_direction_with_other_type_Temperature =
        p1_one_direction_with_other_type_Temperature { degrees: -5_i32 };
    assert!(
        (unsafe {
            let mut _other: i32 = 0;
            p1_one_direction_with_other_type_Temperature::operator_lt(&raw const cold, &mut _other)
        })
    );
    assert!(
        !(unsafe {
            let mut _other: i32 = -10_i32;
            p1_one_direction_with_other_type_Temperature::operator_lt(&raw const cold, &mut _other)
        })
    );
    assert!(
        (unsafe {
            let mut _other: i32 = -5_i32;
            p1_one_direction_with_other_type_Temperature::operator_ge(&raw const cold, &mut _other)
        })
    );
    assert!(
        !(unsafe {
            let mut _other: i32 = 0;
            p1_one_direction_with_other_type_Temperature::operator_ge(&raw const cold, &mut _other)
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
    (unsafe { test_3() });
    (unsafe { test_4() });
    (unsafe { test_6() });
    (unsafe { test_7() });
    (unsafe { test_8() });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const greater_calls_0);
    std::cell::LazyCell::force(&*&raw const less_equal_calls_1);
    std::cell::LazyCell::force(&*&raw const greater_equal_calls_2);
    std::cell::LazyCell::force(&*&raw const greater_calls_5);
}
