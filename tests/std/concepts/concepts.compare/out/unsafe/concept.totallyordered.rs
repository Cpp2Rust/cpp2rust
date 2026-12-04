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
impl LessThanComparableUnsafe for p1_each_relation_is_an_operator_Score {
    unsafe fn less(this: *const Self, other: *const p1_each_relation_is_an_operator_Score) -> bool {
        return (((*this).points) < ((*other).points));
    }
}
pub unsafe fn test_3() {
    let mut low: p1_each_relation_is_an_operator_Score =
        p1_each_relation_is_an_operator_Score { points: 10 };
    let mut high: p1_each_relation_is_an_operator_Score =
        p1_each_relation_is_an_operator_Score { points: 20 };
    assert!((unsafe { LessThanComparableUnsafe::less(&raw const low, &high,) }));
    assert!((unsafe { PartiallyOrderedWithUnsafe::greater(&raw const high, &low,) }));
    assert!((unsafe { PartiallyOrderedWithUnsafe::less_equal(&raw const low, &high,) }));
    assert!(
        (unsafe {
            let _other: *const p1_each_relation_is_an_operator_Score = &low;
            PartiallyOrderedWithUnsafe::less_equal(&raw const low, _other)
        })
    );
    assert!((unsafe { PartiallyOrderedWithUnsafe::greater_equal(&raw const high, &low,) }));
    assert!(!(unsafe { PartiallyOrderedWithUnsafe::greater_equal(&raw const low, &high,) }));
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
    PartiallyOrderedWithUnsafe,
)]
#[three_way(ThreeWayComparableUnsafe::three_way)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
pub struct p1_relations_from_three_way_Level {
    pub depth: i32,
}
impl ThreeWayComparableUnsafe for p1_relations_from_three_way_Level {
    type Category = libcc2rs::StrongOrdering;
    unsafe fn three_way(
        this: *const Self,
        other: *const p1_relations_from_three_way_Level,
    ) -> libcc2rs::StrongOrdering {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &((*this).depth),
            &((*other).depth),
        ));
    }
}
impl LessThanComparableUnsafe for p1_relations_from_three_way_Level {
    unsafe fn less(this: *const Self, other: *const Self) -> bool {
        libcc2rs::is_lt(ThreeWayComparableUnsafe::three_way(this, other))
    }
}
pub unsafe fn test_4() {
    let mut shallow: p1_relations_from_three_way_Level =
        p1_relations_from_three_way_Level { depth: 1 };
    let mut deep: p1_relations_from_three_way_Level =
        p1_relations_from_three_way_Level { depth: 5 };
    assert!(libcc2rs::is_lt(
        (unsafe { ThreeWayComparableUnsafe::three_way(&raw const shallow, &deep,) })
    ));
    assert!(libcc2rs::is_gt(
        (unsafe { ThreeWayComparableUnsafe::three_way(&raw const deep, &shallow,) })
    ));
    assert!(libcc2rs::is_lteq(
        (unsafe { ThreeWayComparableUnsafe::three_way(&raw const shallow, &deep,) })
    ));
    assert!(libcc2rs::is_lteq(
        (unsafe {
            let _other: *const p1_relations_from_three_way_Level = &shallow;
            ThreeWayComparableUnsafe::three_way(&raw const shallow, _other)
        })
    ));
    assert!(libcc2rs::is_gteq(
        (unsafe { ThreeWayComparableUnsafe::three_way(&raw const deep, &shallow,) })
    ));
    assert!(
        !(libcc2rs::is_gteq(
            (unsafe { ThreeWayComparableUnsafe::three_way(&raw const shallow, &deep,) })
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
}
impl LessThanComparableUnsafe for p1_operator_preferred_over_three_way_Level {
    unsafe fn less(this: *const Self, other: *const Self) -> bool {
        libcc2rs::is_lt(p1_operator_preferred_over_three_way_Level::operator_cmp(
            this, other,
        ))
    }
}
pub unsafe fn test_6() {
    let mut shallow: p1_operator_preferred_over_three_way_Level =
        p1_operator_preferred_over_three_way_Level { depth: 1 };
    let mut deep: p1_operator_preferred_over_three_way_Level =
        p1_operator_preferred_over_three_way_Level { depth: 5 };
    assert!((unsafe { PartiallyOrderedWithUnsafe::greater(&raw const deep, &shallow,) }));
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
    return 0;
}
impl PartiallyOrderedWithUnsafe for p1_each_relation_is_an_operator_Score {
    unsafe fn greater(
        this: *const Self,
        other: *const p1_each_relation_is_an_operator_Score,
    ) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut greater_calls_0)).prefix_inc();
        return (((*this).points) > ((*other).points));
    }
    unsafe fn less_equal(
        this: *const Self,
        other: *const p1_each_relation_is_an_operator_Score,
    ) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut less_equal_calls_1)).prefix_inc();
        return (((*this).points) <= ((*other).points));
    }
    unsafe fn greater_equal(
        this: *const Self,
        other: *const p1_each_relation_is_an_operator_Score,
    ) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut greater_equal_calls_2)).prefix_inc();
        return (((*this).points) >= ((*other).points));
    }
    unsafe fn less(lhs: *const Self, rhs: *const Self) -> bool {
        <Self as LessThanComparableUnsafe>::less(lhs, rhs)
    }
}
impl PartiallyOrderedWithUnsafe for p1_operator_preferred_over_three_way_Level {
    unsafe fn greater(
        this: *const Self,
        other: *const p1_operator_preferred_over_three_way_Level,
    ) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut greater_calls_5)).prefix_inc();
        return (((*this).depth) > ((*other).depth));
    }
    unsafe fn less(lhs: *const Self, rhs: *const Self) -> bool {
        <Self as LessThanComparableUnsafe>::less(lhs, rhs)
    }
    unsafe fn less_equal(lhs: *const Self, rhs: *const Self) -> bool {
        libcc2rs::is_lteq(p1_operator_preferred_over_three_way_Level::operator_cmp(
            lhs, rhs,
        ))
    }
    unsafe fn greater_equal(lhs: *const Self, rhs: *const Self) -> bool {
        libcc2rs::is_gteq(p1_operator_preferred_over_three_way_Level::operator_cmp(
            lhs, rhs,
        ))
    }
}
impl WeaklyEqualityComparableWithUnsafe for p1_each_relation_is_an_operator_Score {
    unsafe fn equal(
        this: *const Self,
        other: *const p1_each_relation_is_an_operator_Score,
    ) -> bool {
        return (((*this).points) == ((*other).points));
    }
}
impl WeaklyEqualityComparableWithUnsafe for p1_relations_from_three_way_Level {
    unsafe fn equal(this: *const Self, other: *const p1_relations_from_three_way_Level) -> bool {
        return (((*this).depth) == ((*other).depth));
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const greater_calls_0);
    std::cell::LazyCell::force(&*&raw const less_equal_calls_1);
    std::cell::LazyCell::force(&*&raw const greater_equal_calls_2);
    std::cell::LazyCell::force(&*&raw const greater_calls_5);
}
