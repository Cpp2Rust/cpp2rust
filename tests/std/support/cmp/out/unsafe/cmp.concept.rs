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
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct p1_defaulted_three_way_Version {
    pub major: i32,
    pub minor: i32,
}
impl p1_defaulted_three_way_Version {
    pub unsafe fn operator_cmp(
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
    pub unsafe fn operator_eq(
        this: *const Self,
        _a0: *const p1_defaulted_three_way_Version,
    ) -> bool {
        return (((*this).major) == ((*_a0).major)) && (((*this).minor) == ((*_a0).minor));
    }
}
impl Cpp17EqualityComparableUnsafe for p1_defaulted_three_way_Version {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<p1_defaulted_three_way_Version>>,
        __rhs: LvalueRefUnsafe<Const<p1_defaulted_three_way_Version>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_defaulted_three_way_Version);
        let __rhs = (__rhs.as_ptr() as *const p1_defaulted_three_way_Version);
        __return.write(
            (unsafe { p1_defaulted_three_way_Version::operator_eq(&raw const (*__lhs), __rhs) }),
        );
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<p1_defaulted_three_way_Version>>,
        __rhs: LvalueRefUnsafe<Const<p1_defaulted_three_way_Version>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_defaulted_three_way_Version);
        let __rhs = (__rhs.as_ptr() as *const p1_defaulted_three_way_Version);
        return (unsafe {
            p1_defaulted_three_way_Version::operator_eq(&raw const (*__lhs), __rhs)
        });
    }
}
impl WeaklyEqualityComparableWithUnsafe for p1_defaulted_three_way_Version {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<p1_defaulted_three_way_Version>>,
        __rhs: LvalueRefUnsafe<Const<p1_defaulted_three_way_Version>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_defaulted_three_way_Version);
        let __rhs = (__rhs.as_ptr() as *const p1_defaulted_three_way_Version);
        __return.write(
            !(unsafe { p1_defaulted_three_way_Version::operator_eq(&raw const (*__lhs), __rhs) }),
        );
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<p1_defaulted_three_way_Version>>,
        __rhs: LvalueRefUnsafe<Const<p1_defaulted_three_way_Version>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_defaulted_three_way_Version);
        let __rhs = (__rhs.as_ptr() as *const p1_defaulted_three_way_Version);
        return !(unsafe {
            p1_defaulted_three_way_Version::operator_eq(&raw const (*__lhs), __rhs)
        });
    }
}
impl LessThanComparableUnsafe for p1_defaulted_three_way_Version {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<p1_defaulted_three_way_Version>>,
        __rhs: LvalueRefUnsafe<Const<p1_defaulted_three_way_Version>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_defaulted_three_way_Version);
        let __rhs = (__rhs.as_ptr() as *const p1_defaulted_three_way_Version);
        __return.write(libcc2rs::is_lt(
            (unsafe { p1_defaulted_three_way_Version::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<p1_defaulted_three_way_Version>>,
        __rhs: LvalueRefUnsafe<Const<p1_defaulted_three_way_Version>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_defaulted_three_way_Version);
        let __rhs = (__rhs.as_ptr() as *const p1_defaulted_three_way_Version);
        return libcc2rs::is_lt(
            (unsafe { p1_defaulted_three_way_Version::operator_cmp(&raw const (*__lhs), __rhs) }),
        );
    }
}
impl PartiallyOrderedWithUnsafe for p1_defaulted_three_way_Version {
    type LessResult = bool;
    unsafe fn less(
        __return: *mut Self::LessResult,
        __lhs: LvalueRefUnsafe<Const<p1_defaulted_three_way_Version>>,
        __rhs: LvalueRefUnsafe<Const<p1_defaulted_three_way_Version>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_defaulted_three_way_Version);
        let __rhs = (__rhs.as_ptr() as *const p1_defaulted_three_way_Version);
        __return.write(libcc2rs::is_lt(
            (unsafe { p1_defaulted_three_way_Version::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<p1_defaulted_three_way_Version>>,
        __rhs: LvalueRefUnsafe<Const<p1_defaulted_three_way_Version>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_defaulted_three_way_Version);
        let __rhs = (__rhs.as_ptr() as *const p1_defaulted_three_way_Version);
        return libcc2rs::is_lt(
            (unsafe { p1_defaulted_three_way_Version::operator_cmp(&raw const (*__lhs), __rhs) }),
        );
    }
    type GreaterResult = bool;
    unsafe fn greater(
        __return: *mut Self::GreaterResult,
        __lhs: LvalueRefUnsafe<Const<p1_defaulted_three_way_Version>>,
        __rhs: LvalueRefUnsafe<Const<p1_defaulted_three_way_Version>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_defaulted_three_way_Version);
        let __rhs = (__rhs.as_ptr() as *const p1_defaulted_three_way_Version);
        __return.write(libcc2rs::is_gt(
            (unsafe { p1_defaulted_three_way_Version::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_greater(
        __lhs: LvalueRefUnsafe<Const<p1_defaulted_three_way_Version>>,
        __rhs: LvalueRefUnsafe<Const<p1_defaulted_three_way_Version>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_defaulted_three_way_Version);
        let __rhs = (__rhs.as_ptr() as *const p1_defaulted_three_way_Version);
        return libcc2rs::is_gt(
            (unsafe { p1_defaulted_three_way_Version::operator_cmp(&raw const (*__lhs), __rhs) }),
        );
    }
    type LessEqualResult = bool;
    unsafe fn less_equal(
        __return: *mut Self::LessEqualResult,
        __lhs: LvalueRefUnsafe<Const<p1_defaulted_three_way_Version>>,
        __rhs: LvalueRefUnsafe<Const<p1_defaulted_three_way_Version>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_defaulted_three_way_Version);
        let __rhs = (__rhs.as_ptr() as *const p1_defaulted_three_way_Version);
        __return.write(libcc2rs::is_lteq(
            (unsafe { p1_defaulted_three_way_Version::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_less_equal(
        __lhs: LvalueRefUnsafe<Const<p1_defaulted_three_way_Version>>,
        __rhs: LvalueRefUnsafe<Const<p1_defaulted_three_way_Version>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_defaulted_three_way_Version);
        let __rhs = (__rhs.as_ptr() as *const p1_defaulted_three_way_Version);
        return libcc2rs::is_lteq(
            (unsafe { p1_defaulted_three_way_Version::operator_cmp(&raw const (*__lhs), __rhs) }),
        );
    }
    type GreaterEqualResult = bool;
    unsafe fn greater_equal(
        __return: *mut Self::GreaterEqualResult,
        __lhs: LvalueRefUnsafe<Const<p1_defaulted_three_way_Version>>,
        __rhs: LvalueRefUnsafe<Const<p1_defaulted_three_way_Version>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_defaulted_three_way_Version);
        let __rhs = (__rhs.as_ptr() as *const p1_defaulted_three_way_Version);
        __return.write(libcc2rs::is_gteq(
            (unsafe { p1_defaulted_three_way_Version::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_greater_equal(
        __lhs: LvalueRefUnsafe<Const<p1_defaulted_three_way_Version>>,
        __rhs: LvalueRefUnsafe<Const<p1_defaulted_three_way_Version>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_defaulted_three_way_Version);
        let __rhs = (__rhs.as_ptr() as *const p1_defaulted_three_way_Version);
        return libcc2rs::is_gteq(
            (unsafe { p1_defaulted_three_way_Version::operator_cmp(&raw const (*__lhs), __rhs) }),
        );
    }
}
impl ThreeWayComparableUnsafe for p1_defaulted_three_way_Version {
    type Category = libcc2rs::StrongOrdering;
    unsafe fn three_way(
        __lhs: LvalueRefUnsafe<Const<p1_defaulted_three_way_Version>>,
        __rhs: LvalueRefUnsafe<Const<p1_defaulted_three_way_Version>>,
    ) -> Self::Category {
        let __lhs = (__lhs.as_ptr() as *const p1_defaulted_three_way_Version);
        let __rhs = (__rhs.as_ptr() as *const p1_defaulted_three_way_Version);
        return (unsafe {
            p1_defaulted_three_way_Version::operator_cmp(&raw const (*__lhs), __rhs)
        });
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
    let mut order: libcc2rs::StrongOrdering = (unsafe {
        p1_defaulted_three_way_Version::operator_cmp(&raw const old_version, &new_version)
    });
    assert!(libcc2rs::is_lt(order));
    assert!(libcc2rs::is_gt(
        (unsafe {
            p1_defaulted_three_way_Version::operator_cmp(&raw const new_version, &old_version)
        })
    ));
    assert!(libcc2rs::is_eq(
        (unsafe {
            let _arg0: *const p1_defaulted_three_way_Version = &old_version;
            p1_defaulted_three_way_Version::operator_cmp(&raw const old_version, _arg0)
        })
    ));
    assert!(
        (unsafe {
            let _arg0: *const p1_defaulted_three_way_Version = &old_version;
            p1_defaulted_three_way_Version::operator_eq(&raw const old_version, _arg0)
        })
    );
    assert!(libcc2rs::is_lt(
        (unsafe {
            p1_defaulted_three_way_Version::operator_cmp(&raw const old_version, &new_version)
        })
    ));
    assert!(libcc2rs::is_gteq(
        (unsafe {
            p1_defaulted_three_way_Version::operator_cmp(&raw const new_version, &old_version)
        })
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
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct p1_user_written_three_way_Money {
    pub cents: i32,
}
impl p1_user_written_three_way_Money {
    pub unsafe fn operator_eq(
        this: *const Self,
        other: *const p1_user_written_three_way_Money,
    ) -> bool {
        return (((*this).cents) == ((*other).cents));
    }
    pub unsafe fn operator_cmp(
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
impl Cpp17EqualityComparableUnsafe for p1_user_written_three_way_Money {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<p1_user_written_three_way_Money>>,
        __rhs: LvalueRefUnsafe<Const<p1_user_written_three_way_Money>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_user_written_three_way_Money);
        let __rhs = (__rhs.as_ptr() as *const p1_user_written_three_way_Money);
        __return.write(
            (unsafe { p1_user_written_three_way_Money::operator_eq(&raw const (*__lhs), __rhs) }),
        );
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<p1_user_written_three_way_Money>>,
        __rhs: LvalueRefUnsafe<Const<p1_user_written_three_way_Money>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_user_written_three_way_Money);
        let __rhs = (__rhs.as_ptr() as *const p1_user_written_three_way_Money);
        return (unsafe {
            p1_user_written_three_way_Money::operator_eq(&raw const (*__lhs), __rhs)
        });
    }
}
impl WeaklyEqualityComparableWithUnsafe for p1_user_written_three_way_Money {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<p1_user_written_three_way_Money>>,
        __rhs: LvalueRefUnsafe<Const<p1_user_written_three_way_Money>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_user_written_three_way_Money);
        let __rhs = (__rhs.as_ptr() as *const p1_user_written_three_way_Money);
        __return.write(
            !(unsafe { p1_user_written_three_way_Money::operator_eq(&raw const (*__lhs), __rhs) }),
        );
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<p1_user_written_three_way_Money>>,
        __rhs: LvalueRefUnsafe<Const<p1_user_written_three_way_Money>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_user_written_three_way_Money);
        let __rhs = (__rhs.as_ptr() as *const p1_user_written_three_way_Money);
        return !(unsafe {
            p1_user_written_three_way_Money::operator_eq(&raw const (*__lhs), __rhs)
        });
    }
}
impl LessThanComparableUnsafe for p1_user_written_three_way_Money {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<p1_user_written_three_way_Money>>,
        __rhs: LvalueRefUnsafe<Const<p1_user_written_three_way_Money>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_user_written_three_way_Money);
        let __rhs = (__rhs.as_ptr() as *const p1_user_written_three_way_Money);
        __return.write(libcc2rs::is_lt(
            (unsafe { p1_user_written_three_way_Money::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<p1_user_written_three_way_Money>>,
        __rhs: LvalueRefUnsafe<Const<p1_user_written_three_way_Money>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_user_written_three_way_Money);
        let __rhs = (__rhs.as_ptr() as *const p1_user_written_three_way_Money);
        return libcc2rs::is_lt(
            (unsafe { p1_user_written_three_way_Money::operator_cmp(&raw const (*__lhs), __rhs) }),
        );
    }
}
impl PartiallyOrderedWithUnsafe for p1_user_written_three_way_Money {
    type LessResult = bool;
    unsafe fn less(
        __return: *mut Self::LessResult,
        __lhs: LvalueRefUnsafe<Const<p1_user_written_three_way_Money>>,
        __rhs: LvalueRefUnsafe<Const<p1_user_written_three_way_Money>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_user_written_three_way_Money);
        let __rhs = (__rhs.as_ptr() as *const p1_user_written_three_way_Money);
        __return.write(libcc2rs::is_lt(
            (unsafe { p1_user_written_three_way_Money::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<p1_user_written_three_way_Money>>,
        __rhs: LvalueRefUnsafe<Const<p1_user_written_three_way_Money>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_user_written_three_way_Money);
        let __rhs = (__rhs.as_ptr() as *const p1_user_written_three_way_Money);
        return libcc2rs::is_lt(
            (unsafe { p1_user_written_three_way_Money::operator_cmp(&raw const (*__lhs), __rhs) }),
        );
    }
    type GreaterResult = bool;
    unsafe fn greater(
        __return: *mut Self::GreaterResult,
        __lhs: LvalueRefUnsafe<Const<p1_user_written_three_way_Money>>,
        __rhs: LvalueRefUnsafe<Const<p1_user_written_three_way_Money>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_user_written_three_way_Money);
        let __rhs = (__rhs.as_ptr() as *const p1_user_written_three_way_Money);
        __return.write(libcc2rs::is_gt(
            (unsafe { p1_user_written_three_way_Money::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_greater(
        __lhs: LvalueRefUnsafe<Const<p1_user_written_three_way_Money>>,
        __rhs: LvalueRefUnsafe<Const<p1_user_written_three_way_Money>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_user_written_three_way_Money);
        let __rhs = (__rhs.as_ptr() as *const p1_user_written_three_way_Money);
        return libcc2rs::is_gt(
            (unsafe { p1_user_written_three_way_Money::operator_cmp(&raw const (*__lhs), __rhs) }),
        );
    }
    type LessEqualResult = bool;
    unsafe fn less_equal(
        __return: *mut Self::LessEqualResult,
        __lhs: LvalueRefUnsafe<Const<p1_user_written_three_way_Money>>,
        __rhs: LvalueRefUnsafe<Const<p1_user_written_three_way_Money>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_user_written_three_way_Money);
        let __rhs = (__rhs.as_ptr() as *const p1_user_written_three_way_Money);
        __return.write(libcc2rs::is_lteq(
            (unsafe { p1_user_written_three_way_Money::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_less_equal(
        __lhs: LvalueRefUnsafe<Const<p1_user_written_three_way_Money>>,
        __rhs: LvalueRefUnsafe<Const<p1_user_written_three_way_Money>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_user_written_three_way_Money);
        let __rhs = (__rhs.as_ptr() as *const p1_user_written_three_way_Money);
        return libcc2rs::is_lteq(
            (unsafe { p1_user_written_three_way_Money::operator_cmp(&raw const (*__lhs), __rhs) }),
        );
    }
    type GreaterEqualResult = bool;
    unsafe fn greater_equal(
        __return: *mut Self::GreaterEqualResult,
        __lhs: LvalueRefUnsafe<Const<p1_user_written_three_way_Money>>,
        __rhs: LvalueRefUnsafe<Const<p1_user_written_three_way_Money>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_user_written_three_way_Money);
        let __rhs = (__rhs.as_ptr() as *const p1_user_written_three_way_Money);
        __return.write(libcc2rs::is_gteq(
            (unsafe { p1_user_written_three_way_Money::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_greater_equal(
        __lhs: LvalueRefUnsafe<Const<p1_user_written_three_way_Money>>,
        __rhs: LvalueRefUnsafe<Const<p1_user_written_three_way_Money>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_user_written_three_way_Money);
        let __rhs = (__rhs.as_ptr() as *const p1_user_written_three_way_Money);
        return libcc2rs::is_gteq(
            (unsafe { p1_user_written_three_way_Money::operator_cmp(&raw const (*__lhs), __rhs) }),
        );
    }
}
impl ThreeWayComparableUnsafe for p1_user_written_three_way_Money {
    type Category = libcc2rs::StrongOrdering;
    unsafe fn three_way(
        __lhs: LvalueRefUnsafe<Const<p1_user_written_three_way_Money>>,
        __rhs: LvalueRefUnsafe<Const<p1_user_written_three_way_Money>>,
    ) -> Self::Category {
        let __lhs = (__lhs.as_ptr() as *const p1_user_written_three_way_Money);
        let __rhs = (__rhs.as_ptr() as *const p1_user_written_three_way_Money);
        return (unsafe {
            p1_user_written_three_way_Money::operator_cmp(&raw const (*__lhs), __rhs)
        });
    }
}
const _: () = assert!(true, "std::three_way_comparable<Money>");
pub unsafe fn test_2() {
    let mut small: p1_user_written_three_way_Money = p1_user_written_three_way_Money { cents: 150 };
    let mut large: p1_user_written_three_way_Money = p1_user_written_three_way_Money { cents: 900 };
    assert!(libcc2rs::is_lt(
        (unsafe { p1_user_written_three_way_Money::operator_cmp(&raw const small, &large,) })
    ));
    assert!(libcc2rs::is_lt(
        (unsafe { p1_user_written_three_way_Money::operator_cmp(&raw const small, &large,) })
    ));
    assert!(libcc2rs::is_gt(
        (unsafe { p1_user_written_three_way_Money::operator_cmp(&raw const large, &small,) })
    ));
    assert!(libcc2rs::is_lteq(
        (unsafe {
            let _other: *const p1_user_written_three_way_Money = &small;
            p1_user_written_three_way_Money::operator_cmp(&raw const small, _other)
        })
    ));
    assert!(libcc2rs::is_gteq(
        (unsafe { p1_user_written_three_way_Money::operator_cmp(&raw const large, &small,) })
    ));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut three_way_calls_1)) == (5)));
    assert!(
        (unsafe {
            let _other: *const p1_user_written_three_way_Money = &small;
            p1_user_written_three_way_Money::operator_eq(&raw const small, _other)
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
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct p1_weaker_category_Temperature {
    pub degrees: f64,
}
impl p1_weaker_category_Temperature {
    pub unsafe fn operator_eq(
        this: *const Self,
        other: *const p1_weaker_category_Temperature,
    ) -> bool {
        return (((*this).degrees) == ((*other).degrees));
    }
    pub unsafe fn operator_cmp(
        this: *const Self,
        other: *const p1_weaker_category_Temperature,
    ) -> libcc2rs::PartialOrdering {
        return libcc2rs::PartialOrdering::from(std::cmp::PartialOrd::partial_cmp(
            &((*this).degrees),
            &((*other).degrees),
        ));
    }
}
impl Cpp17EqualityComparableUnsafe for p1_weaker_category_Temperature {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<p1_weaker_category_Temperature>>,
        __rhs: LvalueRefUnsafe<Const<p1_weaker_category_Temperature>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_weaker_category_Temperature);
        let __rhs = (__rhs.as_ptr() as *const p1_weaker_category_Temperature);
        __return.write(
            (unsafe { p1_weaker_category_Temperature::operator_eq(&raw const (*__lhs), __rhs) }),
        );
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<p1_weaker_category_Temperature>>,
        __rhs: LvalueRefUnsafe<Const<p1_weaker_category_Temperature>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_weaker_category_Temperature);
        let __rhs = (__rhs.as_ptr() as *const p1_weaker_category_Temperature);
        return (unsafe {
            p1_weaker_category_Temperature::operator_eq(&raw const (*__lhs), __rhs)
        });
    }
}
impl WeaklyEqualityComparableWithUnsafe for p1_weaker_category_Temperature {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<p1_weaker_category_Temperature>>,
        __rhs: LvalueRefUnsafe<Const<p1_weaker_category_Temperature>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_weaker_category_Temperature);
        let __rhs = (__rhs.as_ptr() as *const p1_weaker_category_Temperature);
        __return.write(
            !(unsafe { p1_weaker_category_Temperature::operator_eq(&raw const (*__lhs), __rhs) }),
        );
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<p1_weaker_category_Temperature>>,
        __rhs: LvalueRefUnsafe<Const<p1_weaker_category_Temperature>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_weaker_category_Temperature);
        let __rhs = (__rhs.as_ptr() as *const p1_weaker_category_Temperature);
        return !(unsafe {
            p1_weaker_category_Temperature::operator_eq(&raw const (*__lhs), __rhs)
        });
    }
}
impl LessThanComparableUnsafe for p1_weaker_category_Temperature {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<p1_weaker_category_Temperature>>,
        __rhs: LvalueRefUnsafe<Const<p1_weaker_category_Temperature>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_weaker_category_Temperature);
        let __rhs = (__rhs.as_ptr() as *const p1_weaker_category_Temperature);
        __return.write(libcc2rs::is_lt(
            (unsafe { p1_weaker_category_Temperature::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<p1_weaker_category_Temperature>>,
        __rhs: LvalueRefUnsafe<Const<p1_weaker_category_Temperature>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_weaker_category_Temperature);
        let __rhs = (__rhs.as_ptr() as *const p1_weaker_category_Temperature);
        return libcc2rs::is_lt(
            (unsafe { p1_weaker_category_Temperature::operator_cmp(&raw const (*__lhs), __rhs) }),
        );
    }
}
impl PartiallyOrderedWithUnsafe for p1_weaker_category_Temperature {
    type LessResult = bool;
    unsafe fn less(
        __return: *mut Self::LessResult,
        __lhs: LvalueRefUnsafe<Const<p1_weaker_category_Temperature>>,
        __rhs: LvalueRefUnsafe<Const<p1_weaker_category_Temperature>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_weaker_category_Temperature);
        let __rhs = (__rhs.as_ptr() as *const p1_weaker_category_Temperature);
        __return.write(libcc2rs::is_lt(
            (unsafe { p1_weaker_category_Temperature::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<p1_weaker_category_Temperature>>,
        __rhs: LvalueRefUnsafe<Const<p1_weaker_category_Temperature>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_weaker_category_Temperature);
        let __rhs = (__rhs.as_ptr() as *const p1_weaker_category_Temperature);
        return libcc2rs::is_lt(
            (unsafe { p1_weaker_category_Temperature::operator_cmp(&raw const (*__lhs), __rhs) }),
        );
    }
    type GreaterResult = bool;
    unsafe fn greater(
        __return: *mut Self::GreaterResult,
        __lhs: LvalueRefUnsafe<Const<p1_weaker_category_Temperature>>,
        __rhs: LvalueRefUnsafe<Const<p1_weaker_category_Temperature>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_weaker_category_Temperature);
        let __rhs = (__rhs.as_ptr() as *const p1_weaker_category_Temperature);
        __return.write(libcc2rs::is_gt(
            (unsafe { p1_weaker_category_Temperature::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_greater(
        __lhs: LvalueRefUnsafe<Const<p1_weaker_category_Temperature>>,
        __rhs: LvalueRefUnsafe<Const<p1_weaker_category_Temperature>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_weaker_category_Temperature);
        let __rhs = (__rhs.as_ptr() as *const p1_weaker_category_Temperature);
        return libcc2rs::is_gt(
            (unsafe { p1_weaker_category_Temperature::operator_cmp(&raw const (*__lhs), __rhs) }),
        );
    }
    type LessEqualResult = bool;
    unsafe fn less_equal(
        __return: *mut Self::LessEqualResult,
        __lhs: LvalueRefUnsafe<Const<p1_weaker_category_Temperature>>,
        __rhs: LvalueRefUnsafe<Const<p1_weaker_category_Temperature>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_weaker_category_Temperature);
        let __rhs = (__rhs.as_ptr() as *const p1_weaker_category_Temperature);
        __return.write(libcc2rs::is_lteq(
            (unsafe { p1_weaker_category_Temperature::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_less_equal(
        __lhs: LvalueRefUnsafe<Const<p1_weaker_category_Temperature>>,
        __rhs: LvalueRefUnsafe<Const<p1_weaker_category_Temperature>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_weaker_category_Temperature);
        let __rhs = (__rhs.as_ptr() as *const p1_weaker_category_Temperature);
        return libcc2rs::is_lteq(
            (unsafe { p1_weaker_category_Temperature::operator_cmp(&raw const (*__lhs), __rhs) }),
        );
    }
    type GreaterEqualResult = bool;
    unsafe fn greater_equal(
        __return: *mut Self::GreaterEqualResult,
        __lhs: LvalueRefUnsafe<Const<p1_weaker_category_Temperature>>,
        __rhs: LvalueRefUnsafe<Const<p1_weaker_category_Temperature>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_weaker_category_Temperature);
        let __rhs = (__rhs.as_ptr() as *const p1_weaker_category_Temperature);
        __return.write(libcc2rs::is_gteq(
            (unsafe { p1_weaker_category_Temperature::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_greater_equal(
        __lhs: LvalueRefUnsafe<Const<p1_weaker_category_Temperature>>,
        __rhs: LvalueRefUnsafe<Const<p1_weaker_category_Temperature>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_weaker_category_Temperature);
        let __rhs = (__rhs.as_ptr() as *const p1_weaker_category_Temperature);
        return libcc2rs::is_gteq(
            (unsafe { p1_weaker_category_Temperature::operator_cmp(&raw const (*__lhs), __rhs) }),
        );
    }
}
impl ThreeWayComparableUnsafe for p1_weaker_category_Temperature {
    type Category = libcc2rs::PartialOrdering;
    unsafe fn three_way(
        __lhs: LvalueRefUnsafe<Const<p1_weaker_category_Temperature>>,
        __rhs: LvalueRefUnsafe<Const<p1_weaker_category_Temperature>>,
    ) -> Self::Category {
        let __lhs = (__lhs.as_ptr() as *const p1_weaker_category_Temperature);
        let __rhs = (__rhs.as_ptr() as *const p1_weaker_category_Temperature);
        return (unsafe {
            p1_weaker_category_Temperature::operator_cmp(&raw const (*__lhs), __rhs)
        });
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
        (unsafe { p1_weaker_category_Temperature::operator_cmp(&raw const cold, &warm) });
    assert!(libcc2rs::is_lt(order));
    assert!(libcc2rs::is_lt(
        (unsafe { p1_weaker_category_Temperature::operator_cmp(&raw const cold, &warm,) })
    ));
    assert!(libcc2rs::is_gteq(
        (unsafe { p1_weaker_category_Temperature::operator_cmp(&raw const warm, &cold,) })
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
    ConversionsUnsafe,
)]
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
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<p1_three_way_without_equality_Rank>>,
        __rhs: LvalueRefUnsafe<Const<p1_three_way_without_equality_Rank>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_three_way_without_equality_Rank);
        let __rhs = (__rhs.as_ptr() as *const p1_three_way_without_equality_Rank);
        __return.write(libcc2rs::is_lt(
            (unsafe {
                p1_three_way_without_equality_Rank::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        ));
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<p1_three_way_without_equality_Rank>>,
        __rhs: LvalueRefUnsafe<Const<p1_three_way_without_equality_Rank>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_three_way_without_equality_Rank);
        let __rhs = (__rhs.as_ptr() as *const p1_three_way_without_equality_Rank);
        return libcc2rs::is_lt(
            (unsafe {
                p1_three_way_without_equality_Rank::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        );
    }
}
impl PartiallyOrderedWithUnsafe for p1_three_way_without_equality_Rank {
    type LessResult = bool;
    unsafe fn less(
        __return: *mut Self::LessResult,
        __lhs: LvalueRefUnsafe<Const<p1_three_way_without_equality_Rank>>,
        __rhs: LvalueRefUnsafe<Const<p1_three_way_without_equality_Rank>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_three_way_without_equality_Rank);
        let __rhs = (__rhs.as_ptr() as *const p1_three_way_without_equality_Rank);
        __return.write(libcc2rs::is_lt(
            (unsafe {
                p1_three_way_without_equality_Rank::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        ));
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<p1_three_way_without_equality_Rank>>,
        __rhs: LvalueRefUnsafe<Const<p1_three_way_without_equality_Rank>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_three_way_without_equality_Rank);
        let __rhs = (__rhs.as_ptr() as *const p1_three_way_without_equality_Rank);
        return libcc2rs::is_lt(
            (unsafe {
                p1_three_way_without_equality_Rank::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        );
    }
    type GreaterResult = bool;
    unsafe fn greater(
        __return: *mut Self::GreaterResult,
        __lhs: LvalueRefUnsafe<Const<p1_three_way_without_equality_Rank>>,
        __rhs: LvalueRefUnsafe<Const<p1_three_way_without_equality_Rank>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_three_way_without_equality_Rank);
        let __rhs = (__rhs.as_ptr() as *const p1_three_way_without_equality_Rank);
        __return.write(libcc2rs::is_gt(
            (unsafe {
                p1_three_way_without_equality_Rank::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        ));
    }
    unsafe fn is_greater(
        __lhs: LvalueRefUnsafe<Const<p1_three_way_without_equality_Rank>>,
        __rhs: LvalueRefUnsafe<Const<p1_three_way_without_equality_Rank>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_three_way_without_equality_Rank);
        let __rhs = (__rhs.as_ptr() as *const p1_three_way_without_equality_Rank);
        return libcc2rs::is_gt(
            (unsafe {
                p1_three_way_without_equality_Rank::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        );
    }
    type LessEqualResult = bool;
    unsafe fn less_equal(
        __return: *mut Self::LessEqualResult,
        __lhs: LvalueRefUnsafe<Const<p1_three_way_without_equality_Rank>>,
        __rhs: LvalueRefUnsafe<Const<p1_three_way_without_equality_Rank>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_three_way_without_equality_Rank);
        let __rhs = (__rhs.as_ptr() as *const p1_three_way_without_equality_Rank);
        __return.write(libcc2rs::is_lteq(
            (unsafe {
                p1_three_way_without_equality_Rank::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        ));
    }
    unsafe fn is_less_equal(
        __lhs: LvalueRefUnsafe<Const<p1_three_way_without_equality_Rank>>,
        __rhs: LvalueRefUnsafe<Const<p1_three_way_without_equality_Rank>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_three_way_without_equality_Rank);
        let __rhs = (__rhs.as_ptr() as *const p1_three_way_without_equality_Rank);
        return libcc2rs::is_lteq(
            (unsafe {
                p1_three_way_without_equality_Rank::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        );
    }
    type GreaterEqualResult = bool;
    unsafe fn greater_equal(
        __return: *mut Self::GreaterEqualResult,
        __lhs: LvalueRefUnsafe<Const<p1_three_way_without_equality_Rank>>,
        __rhs: LvalueRefUnsafe<Const<p1_three_way_without_equality_Rank>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p1_three_way_without_equality_Rank);
        let __rhs = (__rhs.as_ptr() as *const p1_three_way_without_equality_Rank);
        __return.write(libcc2rs::is_gteq(
            (unsafe {
                p1_three_way_without_equality_Rank::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        ));
    }
    unsafe fn is_greater_equal(
        __lhs: LvalueRefUnsafe<Const<p1_three_way_without_equality_Rank>>,
        __rhs: LvalueRefUnsafe<Const<p1_three_way_without_equality_Rank>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p1_three_way_without_equality_Rank);
        let __rhs = (__rhs.as_ptr() as *const p1_three_way_without_equality_Rank);
        return libcc2rs::is_gteq(
            (unsafe {
                p1_three_way_without_equality_Rank::operator_cmp(&raw const (*__lhs), __rhs)
            }),
        );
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
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const three_way_calls_1);
}
