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
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct table29_member_operator_Version {
    pub major: i32,
    pub minor: i32,
}
impl table29_member_operator_Version {
    pub unsafe fn operator_lt(
        this: *const Self,
        other: *const table29_member_operator_Version,
    ) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut less_calls_0)).prefix_inc();
        return (((*this).major) < ((*other).major))
            || ((((*this).major) == ((*other).major)) && (((*this).minor) < ((*other).minor)));
    }
}
impl LessThanComparableUnsafe for table29_member_operator_Version {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<table29_member_operator_Version>>,
        __rhs: LvalueRefUnsafe<Const<table29_member_operator_Version>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table29_member_operator_Version);
        let __rhs = (__rhs.as_ptr() as *const table29_member_operator_Version);
        __return.write(
            (unsafe { table29_member_operator_Version::operator_lt(&raw const (*__lhs), __rhs) }),
        );
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<table29_member_operator_Version>>,
        __rhs: LvalueRefUnsafe<Const<table29_member_operator_Version>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table29_member_operator_Version);
        let __rhs = (__rhs.as_ptr() as *const table29_member_operator_Version);
        return (unsafe {
            table29_member_operator_Version::operator_lt(&raw const (*__lhs), __rhs)
        });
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
            if <table29_member_operator_Version as LessThanComparableUnsafe>::is_less(
                LvalueRefUnsafe::<Const<table29_member_operator_Version>>::bind(__a),
                LvalueRefUnsafe::<Const<table29_member_operator_Version>>::bind(__b),
            ) {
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
            if <table29_member_operator_Version as LessThanComparableUnsafe>::is_less(
                LvalueRefUnsafe::<Const<table29_member_operator_Version>>::bind(__b),
                LvalueRefUnsafe::<Const<table29_member_operator_Version>>::bind(__a),
            ) {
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
            let __a = __tmp_0.iter_at(__x) as *const table29_member_operator_Version;
            let __b = __tmp_0.iter_at(__y) as *const table29_member_operator_Version;
            if <table29_member_operator_Version as LessThanComparableUnsafe>::is_less(
                LvalueRefUnsafe::<Const<table29_member_operator_Version>>::bind(__a),
                LvalueRefUnsafe::<Const<table29_member_operator_Version>>::bind(__b),
            ) {
                std::cmp::Ordering::Less
            } else if <table29_member_operator_Version as LessThanComparableUnsafe>::is_less(
                LvalueRefUnsafe::<Const<table29_member_operator_Version>>::bind(__b),
                LvalueRefUnsafe::<Const<table29_member_operator_Version>>::bind(__a),
            ) {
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
    assert!(( ( ( * { let mut __tmp_1 = { versions .begin()  };let mut __tmp_2 = { versions .end()  }; let mut __best = __tmp_1 .clone(); if <UnsafeRandomAccessIterator<table29_member_operator_Version >  as WeaklyEqualityComparableWithUnsafe>::is_not_equal( LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<table29_member_operator_Version > >>::bind(&__tmp_1 ), LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<table29_member_operator_Version > >>::bind(&__tmp_2 ), ) { let mut __it = (__tmp_1 ).clone(); __it.iter_inc(); while <UnsafeRandomAccessIterator<table29_member_operator_Version >  as WeaklyEqualityComparableWithUnsafe>::is_not_equal( LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<table29_member_operator_Version > >>::bind(&__it), LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<table29_member_operator_Version > >>::bind(&__tmp_2 ), ) { if <table29_member_operator_Version  as LessThanComparableUnsafe>::is_less( LvalueRefUnsafe::<Const<table29_member_operator_Version >>::bind(__best.iter_deref()), LvalueRefUnsafe::<Const<table29_member_operator_Version >>::bind(__it.iter_deref()), ) { __best = __it.clone(); } __it.iter_inc(); } } __best } .iter_deref() ) . minor ) == ( 1 ) ) );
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
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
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
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Weight>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Weight>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Weight);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Weight);
        __return.write(
            (unsafe {
                table29_other_operator_shapes_Weight::operator_lt(&raw const (*__lhs), (*__rhs))
            }),
        );
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Weight>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Weight>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Weight);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Weight);
        return (unsafe {
            table29_other_operator_shapes_Weight::operator_lt(&raw const (*__lhs), (*__rhs))
        });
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
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct table29_other_operator_shapes_Height {
    pub millimeters: i32,
}
impl LessThanComparableUnsafe for table29_other_operator_shapes_Height {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Height>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Height>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Height);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Height);
        __return.write(
            (unsafe {
                let _lhs: *const table29_other_operator_shapes_Height = __lhs;
                operator_lt_2(_lhs, __rhs)
            }),
        );
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Height>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Height>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Height);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Height);
        return (unsafe {
            let _lhs: *const table29_other_operator_shapes_Height = __lhs;
            operator_lt_2(_lhs, __rhs)
        });
    }
}
pub unsafe fn operator_lt_2(
    lhs: *const table29_other_operator_shapes_Height,
    rhs: *const table29_other_operator_shapes_Height,
) -> bool {
    return (((*lhs).millimeters) < ((*rhs).millimeters));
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
pub struct table29_other_operator_shapes_Depth {
    pub millimeters: i32,
}
impl table29_other_operator_shapes_Depth {
    pub unsafe fn operator_cmp(
        this: *const Self,
        other: *const table29_other_operator_shapes_Depth,
    ) -> libcc2rs::StrongOrdering {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &((*this).millimeters),
            &((*other).millimeters),
        ));
    }
}
impl LessThanComparableUnsafe for table29_other_operator_shapes_Depth {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        __return.write(libcc2rs::is_lt(
            (unsafe {
                table29_other_operator_shapes_Depth::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        ));
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        return libcc2rs::is_lt(
            (unsafe {
                table29_other_operator_shapes_Depth::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        );
    }
}
impl PartiallyOrderedWithUnsafe for table29_other_operator_shapes_Depth {
    type LessResult = bool;
    unsafe fn less(
        __return: *mut Self::LessResult,
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        __return.write(libcc2rs::is_lt(
            (unsafe {
                table29_other_operator_shapes_Depth::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        ));
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        return libcc2rs::is_lt(
            (unsafe {
                table29_other_operator_shapes_Depth::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        );
    }
    type GreaterResult = bool;
    unsafe fn greater(
        __return: *mut Self::GreaterResult,
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        __return.write(libcc2rs::is_gt(
            (unsafe {
                table29_other_operator_shapes_Depth::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        ));
    }
    unsafe fn is_greater(
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        return libcc2rs::is_gt(
            (unsafe {
                table29_other_operator_shapes_Depth::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        );
    }
    type LessEqualResult = bool;
    unsafe fn less_equal(
        __return: *mut Self::LessEqualResult,
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        __return.write(libcc2rs::is_lteq(
            (unsafe {
                table29_other_operator_shapes_Depth::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        ));
    }
    unsafe fn is_less_equal(
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        return libcc2rs::is_lteq(
            (unsafe {
                table29_other_operator_shapes_Depth::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        );
    }
    type GreaterEqualResult = bool;
    unsafe fn greater_equal(
        __return: *mut Self::GreaterEqualResult,
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        __return.write(libcc2rs::is_gteq(
            (unsafe {
                table29_other_operator_shapes_Depth::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        ));
    }
    unsafe fn is_greater_equal(
        __lhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
        __rhs: LvalueRefUnsafe<Const<table29_other_operator_shapes_Depth>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        let __rhs = (__rhs.as_ptr() as *const table29_other_operator_shapes_Depth);
        return libcc2rs::is_gteq(
            (unsafe {
                table29_other_operator_shapes_Depth::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        );
    }
}
pub unsafe fn test_3() {
    assert!(
        (({
            let mut __tmp_3: table29_other_operator_shapes_Weight =
                table29_other_operator_shapes_Weight { grams: 3 };
            let mut __tmp_4: table29_other_operator_shapes_Weight =
                table29_other_operator_shapes_Weight { grams: 5 };
            (*{
                let __a: *const _ = (&mut __tmp_3);
                let __b: *const _ = (&mut __tmp_4);
                if <table29_other_operator_shapes_Weight as LessThanComparableUnsafe>::is_less(
                    LvalueRefUnsafe::<Const<table29_other_operator_shapes_Weight>>::bind(__a),
                    LvalueRefUnsafe::<Const<table29_other_operator_shapes_Weight>>::bind(__b),
                ) {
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
                if <table29_other_operator_shapes_Height as LessThanComparableUnsafe>::is_less(
                    LvalueRefUnsafe::<Const<table29_other_operator_shapes_Height>>::bind(__b),
                    LvalueRefUnsafe::<Const<table29_other_operator_shapes_Height>>::bind(__a),
                ) {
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
                if <table29_other_operator_shapes_Depth as LessThanComparableUnsafe>::is_less(
                    LvalueRefUnsafe::<Const<table29_other_operator_shapes_Depth>>::bind(__a),
                    LvalueRefUnsafe::<Const<table29_other_operator_shapes_Depth>>::bind(__b),
                ) {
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
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct pairs_spec_p3_members_order_pairs_Rank {
    pub value: i32,
}
impl pairs_spec_p3_members_order_pairs_Rank {
    pub unsafe fn operator_lt(
        this: *const Self,
        other: *const pairs_spec_p3_members_order_pairs_Rank,
    ) -> bool {
        return (((*this).value) < ((*other).value));
    }
}
impl LessThanComparableUnsafe for pairs_spec_p3_members_order_pairs_Rank {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<pairs_spec_p3_members_order_pairs_Rank>>,
        __rhs: LvalueRefUnsafe<Const<pairs_spec_p3_members_order_pairs_Rank>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const pairs_spec_p3_members_order_pairs_Rank);
        let __rhs = (__rhs.as_ptr() as *const pairs_spec_p3_members_order_pairs_Rank);
        __return.write(
            (unsafe {
                pairs_spec_p3_members_order_pairs_Rank::operator_lt(&raw const (*__lhs), __rhs)
            }),
        );
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<pairs_spec_p3_members_order_pairs_Rank>>,
        __rhs: LvalueRefUnsafe<Const<pairs_spec_p3_members_order_pairs_Rank>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const pairs_spec_p3_members_order_pairs_Rank);
        let __rhs = (__rhs.as_ptr() as *const pairs_spec_p3_members_order_pairs_Rank);
        return (unsafe {
            pairs_spec_p3_members_order_pairs_Rank::operator_lt(&raw const (*__lhs), __rhs)
        });
    }
}
pub unsafe fn test_4() {
    let mut low: (pairs_spec_p3_members_order_pairs_Rank, i32) =
        ((pairs_spec_p3_members_order_pairs_Rank { value: 1 }), 9);
    let mut high: (pairs_spec_p3_members_order_pairs_Rank, i32) =
        ((pairs_spec_p3_members_order_pairs_Rank { value: 2 }), 0);
    let mut high_later: (pairs_spec_p3_members_order_pairs_Rank, i32) =
        ((pairs_spec_p3_members_order_pairs_Rank { value: 2 }), 5);
    assert!(
        <(pairs_spec_p3_members_order_pairs_Rank, i32) as LessThanComparableUnsafe>::is_less(
            LvalueRefUnsafe::<Const<(pairs_spec_p3_members_order_pairs_Rank, i32)>>::bind(&low),
            LvalueRefUnsafe::<Const<(pairs_spec_p3_members_order_pairs_Rank, i32)>>::bind(&high),
        )
    );
    assert!(
        <(pairs_spec_p3_members_order_pairs_Rank, i32) as LessThanComparableUnsafe>::is_less(
            LvalueRefUnsafe::<Const<(pairs_spec_p3_members_order_pairs_Rank, i32)>>::bind(&high),
            LvalueRefUnsafe::<Const<(pairs_spec_p3_members_order_pairs_Rank, i32)>>::bind(
                &high_later
            ),
        )
    );
    assert!(
        <(pairs_spec_p3_members_order_pairs_Rank, i32) as LessThanComparableUnsafe>::is_less(
            LvalueRefUnsafe::<Const<(pairs_spec_p3_members_order_pairs_Rank, i32)>>::bind(&low),
            LvalueRefUnsafe::<Const<(pairs_spec_p3_members_order_pairs_Rank, i32)>>::bind(
                &high_later
            ),
        )
    );
    assert!(
        !<(pairs_spec_p3_members_order_pairs_Rank, i32) as LessThanComparableUnsafe>::is_less(
            LvalueRefUnsafe::<Const<(pairs_spec_p3_members_order_pairs_Rank, i32)>>::bind(&high),
            LvalueRefUnsafe::<Const<(pairs_spec_p3_members_order_pairs_Rank, i32)>>::bind(&low),
        )
    );
    assert!(
        !<(pairs_spec_p3_members_order_pairs_Rank, i32) as LessThanComparableUnsafe>::is_less(
            LvalueRefUnsafe::<Const<(pairs_spec_p3_members_order_pairs_Rank, i32)>>::bind(
                &high_later
            ),
            LvalueRefUnsafe::<Const<(pairs_spec_p3_members_order_pairs_Rank, i32)>>::bind(&high),
        )
    );
    assert!(
        !(<(pairs_spec_p3_members_order_pairs_Rank, i32) as LessThanComparableUnsafe>::is_less(
            LvalueRefUnsafe::<Const<(pairs_spec_p3_members_order_pairs_Rank, i32)>>::bind(&high),
            LvalueRefUnsafe::<Const<(pairs_spec_p3_members_order_pairs_Rank, i32)>>::bind(&low),
        ))
    );
    assert!(
        (((*{
            let __a: *const _ = &mut low;
            let __b: *const _ = &mut high;
            if <(pairs_spec_p3_members_order_pairs_Rank, i32) as LessThanComparableUnsafe>::is_less(
                LvalueRefUnsafe::<Const<(pairs_spec_p3_members_order_pairs_Rank, i32)>>::bind(__a),
                LvalueRefUnsafe::<Const<(pairs_spec_p3_members_order_pairs_Rank, i32)>>::bind(__b),
            ) {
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
    (unsafe { test_3() });
    (unsafe { test_4() });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const less_calls_0);
}
