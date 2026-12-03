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
)]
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
)]
pub struct p1_relations_from_three_way_Level {
    pub depth: i32,
}
impl p1_relations_from_three_way_Level {
    pub unsafe fn operator_cmp(
        this: *const Self,
        other: *const p1_relations_from_three_way_Level,
    ) -> std::cmp::Ordering {
        return std::cmp::Ord::cmp(&((*this).depth), &((*other).depth));
    }
}
impl LessThanComparableUnsafe for p1_relations_from_three_way_Level {
    unsafe fn less(this: *const Self, other: *const Self) -> bool {
        p1_relations_from_three_way_Level::operator_cmp(this, other) == std::cmp::Ordering::Less
    }
}
pub unsafe fn test_4() {
    let mut shallow: p1_relations_from_three_way_Level =
        p1_relations_from_three_way_Level { depth: 1 };
    let mut deep: p1_relations_from_three_way_Level =
        p1_relations_from_three_way_Level { depth: 5 };
    assert!(
        (unsafe { p1_relations_from_three_way_Level::operator_cmp(&raw const shallow, &deep,) })
            == std::cmp::Ordering::Less
    );
    assert!(
        (unsafe { p1_relations_from_three_way_Level::operator_cmp(&raw const deep, &shallow,) })
            == std::cmp::Ordering::Greater
    );
    assert!(
        (unsafe { p1_relations_from_three_way_Level::operator_cmp(&raw const shallow, &deep,) })
            != std::cmp::Ordering::Greater
    );
    assert!(
        (unsafe {
            let _other: *const p1_relations_from_three_way_Level = &shallow;
            p1_relations_from_three_way_Level::operator_cmp(&raw const shallow, _other)
        }) != std::cmp::Ordering::Greater
    );
    assert!(
        (unsafe { p1_relations_from_three_way_Level::operator_cmp(&raw const deep, &shallow,) })
            != std::cmp::Ordering::Less
    );
    assert!(
        !((unsafe { p1_relations_from_three_way_Level::operator_cmp(&raw const shallow, &deep,) })
            != std::cmp::Ordering::Less)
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
)]
pub struct p1_operator_preferred_over_three_way_Level {
    pub depth: i32,
}
impl p1_operator_preferred_over_three_way_Level {
    pub unsafe fn operator_cmp(
        this: *const Self,
        other: *const p1_operator_preferred_over_three_way_Level,
    ) -> std::cmp::Ordering {
        return std::cmp::Ord::cmp(&((*this).depth), &((*other).depth));
    }
}
impl LessThanComparableUnsafe for p1_operator_preferred_over_three_way_Level {
    unsafe fn less(this: *const Self, other: *const Self) -> bool {
        p1_operator_preferred_over_three_way_Level::operator_cmp(this, other)
            == std::cmp::Ordering::Less
    }
}
pub unsafe fn test_6() {
    let mut shallow: p1_operator_preferred_over_three_way_Level =
        p1_operator_preferred_over_three_way_Level { depth: 1 };
    let mut deep: p1_operator_preferred_over_three_way_Level =
        p1_operator_preferred_over_three_way_Level { depth: 5 };
    assert!((unsafe { PartiallyOrderedWithUnsafe::greater(&raw const deep, &shallow,) }));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut greater_calls_5)) == (1)));
    assert!(
        (unsafe {
            p1_operator_preferred_over_three_way_Level::operator_cmp(&raw const shallow, &deep)
        }) == std::cmp::Ordering::Less
    );
    assert!(
        (unsafe {
            p1_operator_preferred_over_three_way_Level::operator_cmp(&raw const deep, &shallow)
        }) != std::cmp::Ordering::Less
    );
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
        p1_operator_preferred_over_three_way_Level::operator_cmp(lhs, rhs)
            != std::cmp::Ordering::Greater
    }
    unsafe fn greater_equal(lhs: *const Self, rhs: *const Self) -> bool {
        p1_operator_preferred_over_three_way_Level::operator_cmp(lhs, rhs)
            != std::cmp::Ordering::Less
    }
}
impl PartiallyOrderedWithUnsafe for p1_relations_from_three_way_Level {
    unsafe fn less(lhs: *const Self, rhs: *const Self) -> bool {
        <Self as LessThanComparableUnsafe>::less(lhs, rhs)
    }
    unsafe fn greater(lhs: *const Self, rhs: *const Self) -> bool {
        p1_relations_from_three_way_Level::operator_cmp(lhs, rhs) == std::cmp::Ordering::Greater
    }
    unsafe fn less_equal(lhs: *const Self, rhs: *const Self) -> bool {
        p1_relations_from_three_way_Level::operator_cmp(lhs, rhs) != std::cmp::Ordering::Greater
    }
    unsafe fn greater_equal(lhs: *const Self, rhs: *const Self) -> bool {
        p1_relations_from_three_way_Level::operator_cmp(lhs, rhs) != std::cmp::Ordering::Less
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
