extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut less_calls_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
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
pub struct table29_member_operator_Version {
    pub major: i32,
    pub minor: i32,
}
impl LessThanComparableUnsafe for table29_member_operator_Version {
    unsafe fn less(this: *const Self, other: *const table29_member_operator_Version) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut less_calls_0)).prefix_inc();
        return (((*this).major) < ((*other).major))
            || ((((*this).major) == ((*other).major)) && (((*this).minor) < ((*other).minor)));
    }
}
pub unsafe fn test_1() {
    let mut old_version: table29_member_operator_Version =
        table29_member_operator_Version { major: 1, minor: 4 };
    let mut new_version: table29_member_operator_Version =
        table29_member_operator_Version { major: 2, minor: 0 };
    assert!(
        (((*{
            let __a: *const _ = &mut old_version;
            let __b: *const _ = &mut new_version;
            if LessThanComparableUnsafe::less(__a, __b) {
                __b
            } else {
                __a
            }
        })
        .major)
            == (2))
    );
    assert!(
        (((*{
            let __a: *const _ = &mut old_version;
            let __b: *const _ = &mut new_version;
            if LessThanComparableUnsafe::less(__b, __a) {
                __b
            } else {
                __a
            }
        })
        .major)
            == (1))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut less_calls_0)) == (2)));
    let mut versions: Vec<table29_member_operator_Version> = Vec::from([
        table29_member_operator_Version { major: 2, minor: 1 },
        table29_member_operator_Version { major: 1, minor: 9 },
        table29_member_operator_Version { major: 2, minor: 0 },
    ]);
    {
        let mut __tmp_0 = { versions.begin() };
        let __n = versions.end().iter_distance(&__tmp_0);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| {
            let __a = __tmp_0.iter_at(__x) as *const _;
            let __b = __tmp_0.iter_at(__y) as *const _;
            if LessThanComparableUnsafe::less(__a, __b) {
                std::cmp::Ordering::Less
            } else if LessThanComparableUnsafe::less(__b, __a) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        let __values: Vec<_> = __order
            .iter()
            .map(|&__i| std::ptr::read(__tmp_0.iter_at(__i)))
            .collect();
        for (__i, __v) in (0..__n).zip(__values) {
            std::ptr::write(__tmp_0.iter_at(__i), __v);
        }
    };
    assert!(((versions[(0_usize)].major) == (1)) && ((versions[(0_usize)].minor) == (9)));
    assert!(((versions[(1_usize)].major) == (2)) && ((versions[(1_usize)].minor) == (0)));
    assert!(((versions[(2_usize)].major) == (2)) && ((versions[(2_usize)].minor) == (1)));
    assert!(
        (((*{
            let mut __tmp_1 = { versions.begin() };
            let mut __tmp_2 = { versions.end() };
            let mut __best = __tmp_1.clone();
            if WeaklyEqualityComparableWithUnsafe::not_equal(&__tmp_1, &__tmp_2) {
                let mut __it = (__tmp_1).clone();
                __it.iter_inc();
                while WeaklyEqualityComparableWithUnsafe::not_equal(&__it, &__tmp_2) {
                    if LessThanComparableUnsafe::less(
                        __best.iter_deref() as *const _,
                        __it.iter_deref() as *const _,
                    ) {
                        __best = __it.clone();
                    }
                    __it.iter_inc();
                }
            }
            __best
        }
        .iter_deref())
        .minor)
            == (1))
    );
    let mut downloads: UnsafeMap<
        table29_member_operator_Version,
        (table29_member_operator_Version, i32),
    > = UnsafeMap::new();
    (*downloads.subscript(&new_version, || 0_i32)) = 7;
    (*downloads.subscript(&old_version, || 0_i32)) = 3;
    (*downloads.subscript(&new_version, || 0_i32)) += 1;
    assert!(((downloads.len()) == (2_usize)));
    assert!((((*downloads.begin().iter_deref()).1) == (3)));
    assert!(((*downloads.subscript(&new_version, || 0_i32)) == (8)));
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
pub struct table29_other_operator_shapes_Weight {
    pub grams: i32,
}
impl table29_other_operator_shapes_Weight {
    pub unsafe fn operator_lt(
        this: *const Self,
        mut other: table29_other_operator_shapes_Weight,
    ) -> bool {
        return (((*this).grams) < (other.grams));
    }
}
impl LessThanComparableUnsafe for table29_other_operator_shapes_Weight {
    unsafe fn less(this: *const Self, other: *const Self) -> bool {
        table29_other_operator_shapes_Weight::operator_lt(this, (*other).clone())
    }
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
pub struct table29_other_operator_shapes_Height {
    pub millimeters: i32,
}
impl LessThanComparableUnsafe for table29_other_operator_shapes_Height {
    unsafe fn less(
        lhs: *const table29_other_operator_shapes_Height,
        rhs: *const table29_other_operator_shapes_Height,
    ) -> bool {
        return (((*lhs).millimeters) < ((*rhs).millimeters));
    }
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
pub struct table29_other_operator_shapes_Depth {
    pub millimeters: i32,
}
impl table29_other_operator_shapes_Depth {
    pub unsafe fn operator_cmp(
        this: *const Self,
        other: *const table29_other_operator_shapes_Depth,
    ) -> std::cmp::Ordering {
        return std::cmp::Ord::cmp(&((*this).millimeters), &((*other).millimeters));
    }
}
impl LessThanComparableUnsafe for table29_other_operator_shapes_Depth {
    unsafe fn less(this: *const Self, other: *const Self) -> bool {
        table29_other_operator_shapes_Depth::operator_cmp(this, other) == std::cmp::Ordering::Less
    }
}
pub unsafe fn test_2() {
    assert!(
        (({
            let mut __tmp_3: table29_other_operator_shapes_Weight =
                table29_other_operator_shapes_Weight { grams: 3 };
            let mut __tmp_4: table29_other_operator_shapes_Weight =
                table29_other_operator_shapes_Weight { grams: 5 };
            (*{
                let __a: *const _ = (&mut __tmp_3);
                let __b: *const _ = (&mut __tmp_4);
                if LessThanComparableUnsafe::less(__a, __b) {
                    __b
                } else {
                    __a
                }
            })
            .grams
        }) == (5))
    );
    assert!(
        (({
            let mut __tmp_5: table29_other_operator_shapes_Height =
                table29_other_operator_shapes_Height { millimeters: 30 };
            let mut __tmp_6: table29_other_operator_shapes_Height =
                table29_other_operator_shapes_Height { millimeters: 50 };
            (*{
                let __a: *const _ = (&mut __tmp_5);
                let __b: *const _ = (&mut __tmp_6);
                if LessThanComparableUnsafe::less(__b, __a) {
                    __b
                } else {
                    __a
                }
            })
            .millimeters
        }) == (30))
    );
    assert!(
        (({
            let mut __tmp_7: table29_other_operator_shapes_Depth =
                table29_other_operator_shapes_Depth { millimeters: 7 };
            let mut __tmp_8: table29_other_operator_shapes_Depth =
                table29_other_operator_shapes_Depth { millimeters: 4 };
            (*{
                let __a: *const _ = (&mut __tmp_7);
                let __b: *const _ = (&mut __tmp_8);
                if LessThanComparableUnsafe::less(__a, __b) {
                    __b
                } else {
                    __a
                }
            })
            .millimeters
        }) == (7))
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
)]
pub struct pairs_spec_p3_members_order_pairs_Rank {
    pub value: i32,
}
impl LessThanComparableUnsafe for pairs_spec_p3_members_order_pairs_Rank {
    unsafe fn less(
        this: *const Self,
        other: *const pairs_spec_p3_members_order_pairs_Rank,
    ) -> bool {
        return (((*this).value) < ((*other).value));
    }
}
pub unsafe fn test_3() {
    let mut low: (pairs_spec_p3_members_order_pairs_Rank, i32) =
        ((pairs_spec_p3_members_order_pairs_Rank { value: 1 }), 9);
    let mut high: (pairs_spec_p3_members_order_pairs_Rank, i32) =
        ((pairs_spec_p3_members_order_pairs_Rank { value: 2 }), 0);
    let mut high_later: (pairs_spec_p3_members_order_pairs_Rank, i32) =
        ((pairs_spec_p3_members_order_pairs_Rank { value: 2 }), 5);
    assert!(LessThanComparableUnsafe::less(&low, &high));
    assert!(LessThanComparableUnsafe::less(&high, &high_later));
    assert!(LessThanComparableUnsafe::less(&low, &high_later));
    assert!(!LessThanComparableUnsafe::less(&high, &low));
    assert!(!LessThanComparableUnsafe::less(&high_later, &high));
    assert!(!(LessThanComparableUnsafe::less(&high, &low)));
    assert!(
        (((*{
            let __a: *const _ = &mut low;
            let __b: *const _ = &mut high;
            if LessThanComparableUnsafe::less(__a, __b) {
                __b
            } else {
                __a
            }
        })
        .1) == (0))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    (unsafe { test_1() });
    (unsafe { test_2() });
    (unsafe { test_3() });
    return 0;
}
impl PartiallyOrderedWithUnsafe for table29_other_operator_shapes_Depth {
    unsafe fn less(lhs: *const Self, rhs: *const Self) -> bool {
        <Self as LessThanComparableUnsafe>::less(lhs, rhs)
    }
    unsafe fn greater(lhs: *const Self, rhs: *const Self) -> bool {
        table29_other_operator_shapes_Depth::operator_cmp(lhs, rhs) == std::cmp::Ordering::Greater
    }
    unsafe fn less_equal(lhs: *const Self, rhs: *const Self) -> bool {
        table29_other_operator_shapes_Depth::operator_cmp(lhs, rhs) != std::cmp::Ordering::Greater
    }
    unsafe fn greater_equal(lhs: *const Self, rhs: *const Self) -> bool {
        table29_other_operator_shapes_Depth::operator_cmp(lhs, rhs) != std::cmp::Ordering::Less
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const less_calls_0);
}
