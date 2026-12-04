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
    PartiallyOrderedWithUnsafe,
)]
#[three_way(ThreeWayComparableUnsafe::three_way)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
pub struct p1_defaulted_three_way_Version {
    pub major: i32,
    pub minor: i32,
}
impl ThreeWayComparableUnsafe for p1_defaulted_three_way_Version {
    type Category = libcc2rs::StrongOrdering;
    unsafe fn three_way(
        this: *const Self,
        _a0: *const p1_defaulted_three_way_Version,
    ) -> libcc2rs::StrongOrdering {
        {
            let mut cmp: libcc2rs::StrongOrdering = libcc2rs::StrongOrdering::from(
                std::cmp::Ord::cmp(&((*this).major), &((*_a0).major)),
            );
            if !(libcc2rs::is_eq(cmp)) {
                return cmp;
            }
        }
        {
            let mut cmp: libcc2rs::StrongOrdering = libcc2rs::StrongOrdering::from(
                std::cmp::Ord::cmp(&((*this).minor), &((*_a0).minor)),
            );
            if !(libcc2rs::is_eq(cmp)) {
                return cmp;
            }
        }
        return libcc2rs::STRONG_ORDERING_EQUAL;
    }
}
impl LessThanComparableUnsafe for p1_defaulted_three_way_Version {
    unsafe fn less(this: *const Self, _a0: *const Self) -> bool {
        libcc2rs::is_lt(ThreeWayComparableUnsafe::three_way(this, _a0))
    }
}
const _: () = assert!(true, "std::three_way_comparable<Version>");
const _: () = assert!(
    true,
    "std::three_way_comparable<Version, std::strong_ordering>"
);
pub unsafe fn test_0() {
    let mut old_version: p1_defaulted_three_way_Version =
        p1_defaulted_three_way_Version { major: 1, minor: 9 };
    let mut new_version: p1_defaulted_three_way_Version =
        p1_defaulted_three_way_Version { major: 2, minor: 0 };
    let mut order: libcc2rs::StrongOrdering =
        (unsafe { ThreeWayComparableUnsafe::three_way(&raw const old_version, &new_version) });
    assert!(libcc2rs::is_lt(order));
    assert!(libcc2rs::is_gt(
        (unsafe { ThreeWayComparableUnsafe::three_way(&raw const new_version, &old_version,) })
    ));
    assert!(libcc2rs::is_eq(
        (unsafe {
            let _arg0: *const p1_defaulted_three_way_Version = &old_version;
            ThreeWayComparableUnsafe::three_way(&raw const old_version, _arg0)
        })
    ));
    assert!(
        (unsafe {
            let _arg0: *const p1_defaulted_three_way_Version = &old_version;
            WeaklyEqualityComparableWithUnsafe::equal(&raw const old_version, _arg0)
        })
    );
    assert!(libcc2rs::is_lt(
        (unsafe { ThreeWayComparableUnsafe::three_way(&raw const old_version, &new_version,) })
    ));
    assert!(libcc2rs::is_gteq(
        (unsafe { ThreeWayComparableUnsafe::three_way(&raw const new_version, &old_version,) })
    ));
}
pub static mut three_way_calls_1: std::cell::LazyCell<i32> =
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
    PartiallyOrderedWithUnsafe,
)]
#[three_way(ThreeWayComparableUnsafe::three_way)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
pub struct p1_user_written_three_way_Money {
    pub cents: i32,
}
impl ThreeWayComparableUnsafe for p1_user_written_three_way_Money {
    type Category = libcc2rs::StrongOrdering;
    unsafe fn three_way(
        this: *const Self,
        other: *const p1_user_written_three_way_Money,
    ) -> libcc2rs::StrongOrdering {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut three_way_calls_1)).prefix_inc();
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &((*this).cents),
            &((*other).cents),
        ));
    }
}
impl LessThanComparableUnsafe for p1_user_written_three_way_Money {
    unsafe fn less(this: *const Self, other: *const Self) -> bool {
        libcc2rs::is_lt(ThreeWayComparableUnsafe::three_way(this, other))
    }
}
const _: () = assert!(true, "std::three_way_comparable<Money>");
pub unsafe fn test_2() {
    let mut small: p1_user_written_three_way_Money = p1_user_written_three_way_Money { cents: 150 };
    let mut large: p1_user_written_three_way_Money = p1_user_written_three_way_Money { cents: 900 };
    assert!(libcc2rs::is_lt(
        (unsafe { ThreeWayComparableUnsafe::three_way(&raw const small, &large,) })
    ));
    assert!(libcc2rs::is_lt(
        (unsafe { ThreeWayComparableUnsafe::three_way(&raw const small, &large,) })
    ));
    assert!(libcc2rs::is_gt(
        (unsafe { ThreeWayComparableUnsafe::three_way(&raw const large, &small,) })
    ));
    assert!(libcc2rs::is_lteq(
        (unsafe {
            let _other: *const p1_user_written_three_way_Money = &small;
            ThreeWayComparableUnsafe::three_way(&raw const small, _other)
        })
    ));
    assert!(libcc2rs::is_gteq(
        (unsafe { ThreeWayComparableUnsafe::three_way(&raw const large, &small,) })
    ));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut three_way_calls_1)) == (5)));
    assert!(
        (unsafe {
            let _other: *const p1_user_written_three_way_Money = &small;
            WeaklyEqualityComparableWithUnsafe::equal(&raw const small, _other)
        })
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut three_way_calls_1)) == (5)));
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
pub struct p1_weaker_category_Temperature {
    pub degrees: f64,
}
impl ThreeWayComparableUnsafe for p1_weaker_category_Temperature {
    type Category = libcc2rs::PartialOrdering;
    unsafe fn three_way(
        this: *const Self,
        other: *const p1_weaker_category_Temperature,
    ) -> libcc2rs::PartialOrdering {
        return libcc2rs::PartialOrdering::from(std::cmp::PartialOrd::partial_cmp(
            &((*this).degrees),
            &((*other).degrees),
        ));
    }
}
impl LessThanComparableUnsafe for p1_weaker_category_Temperature {
    unsafe fn less(this: *const Self, other: *const Self) -> bool {
        libcc2rs::is_lt(ThreeWayComparableUnsafe::three_way(this, other))
    }
}
const _: () = assert!(true, "std::three_way_comparable<Temperature>");
const _: () = assert!(
    !(false),
    "!std::three_way_comparable<Temperature, std::strong_ordering>"
);
pub unsafe fn test_3() {
    let mut cold: p1_weaker_category_Temperature =
        p1_weaker_category_Temperature { degrees: -5_f64 };
    let mut warm: p1_weaker_category_Temperature =
        p1_weaker_category_Temperature { degrees: 21.5_f64 };
    let mut order: libcc2rs::PartialOrdering =
        (unsafe { ThreeWayComparableUnsafe::three_way(&raw const cold, &warm) });
    assert!(libcc2rs::is_lt(order));
    assert!(libcc2rs::is_lt(
        (unsafe { ThreeWayComparableUnsafe::three_way(&raw const cold, &warm,) })
    ));
    assert!(libcc2rs::is_gteq(
        (unsafe { ThreeWayComparableUnsafe::three_way(&raw const warm, &cold,) })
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
    PartiallyOrderedWithUnsafe,
)]
#[three_way(p1_three_way_without_equality_Rank::operator_cmp)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
pub struct p1_three_way_without_equality_Rank {
    pub value: i32,
}
impl p1_three_way_without_equality_Rank {
    pub unsafe fn operator_cmp(
        this: *const Self,
        other: *const p1_three_way_without_equality_Rank,
    ) -> libcc2rs::StrongOrdering {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &((*this).value),
            &((*other).value),
        ));
    }
}
impl LessThanComparableUnsafe for p1_three_way_without_equality_Rank {
    unsafe fn less(this: *const Self, other: *const Self) -> bool {
        libcc2rs::is_lt(p1_three_way_without_equality_Rank::operator_cmp(
            this, other,
        ))
    }
}
const _: () = assert!(!(false), "!std::three_way_comparable<Rank>");
pub unsafe fn test_4() {
    let mut low: p1_three_way_without_equality_Rank =
        p1_three_way_without_equality_Rank { value: 1 };
    let mut high: p1_three_way_without_equality_Rank =
        p1_three_way_without_equality_Rank { value: 2 };
    assert!(libcc2rs::is_lt(
        (unsafe { p1_three_way_without_equality_Rank::operator_cmp(&raw const low, &high,) })
    ));
    assert!(libcc2rs::is_lt(
        (unsafe { p1_three_way_without_equality_Rank::operator_cmp(&raw const low, &high,) })
    ));
    assert!(libcc2rs::is_gteq(
        (unsafe { p1_three_way_without_equality_Rank::operator_cmp(&raw const high, &low,) })
    ));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    (unsafe { test_0() });
    (unsafe { test_2() });
    (unsafe { test_3() });
    (unsafe { test_4() });
    return 0;
}
impl WeaklyEqualityComparableWithUnsafe for p1_defaulted_three_way_Version {
    unsafe fn equal(this: *const Self, _a0: *const p1_defaulted_three_way_Version) -> bool {
        return (((*this).major) == ((*_a0).major)) && (((*this).minor) == ((*_a0).minor));
    }
}
impl WeaklyEqualityComparableWithUnsafe for p1_user_written_three_way_Money {
    unsafe fn equal(this: *const Self, other: *const p1_user_written_three_way_Money) -> bool {
        return (((*this).cents) == ((*other).cents));
    }
}
impl WeaklyEqualityComparableWithUnsafe for p1_weaker_category_Temperature {
    unsafe fn equal(this: *const Self, other: *const p1_weaker_category_Temperature) -> bool {
        return (((*this).degrees) == ((*other).degrees));
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const three_way_calls_1);
}
