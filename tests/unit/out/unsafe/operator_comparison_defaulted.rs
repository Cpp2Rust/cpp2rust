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
pub struct Eq {
    pub a: i32,
    pub b: i32,
}
impl Eq {
    pub unsafe fn operator_eq(this: *const Self, _a0: *const Eq) -> bool {
        return (((*this).a) == ((*_a0).a)) && (((*this).b) == ((*_a0).b));
    }
}
impl Cpp17EqualityComparableUnsafe for Eq {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<Eq>>,
        __rhs: LvalueRefUnsafe<Const<Eq>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Eq);
        let __rhs = (__rhs.as_ptr() as *const Eq);
        __return.write((unsafe { Eq::operator_eq(&raw const (*__lhs), __rhs) }));
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<Eq>>,
        __rhs: LvalueRefUnsafe<Const<Eq>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Eq);
        let __rhs = (__rhs.as_ptr() as *const Eq);
        return (unsafe { Eq::operator_eq(&raw const (*__lhs), __rhs) });
    }
}
impl WeaklyEqualityComparableWithUnsafe for Eq {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<Eq>>,
        __rhs: LvalueRefUnsafe<Const<Eq>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Eq);
        let __rhs = (__rhs.as_ptr() as *const Eq);
        __return.write(!(unsafe { Eq::operator_eq(&raw const (*__lhs), __rhs) }));
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<Eq>>,
        __rhs: LvalueRefUnsafe<Const<Eq>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Eq);
        let __rhs = (__rhs.as_ptr() as *const Eq);
        return !(unsafe { Eq::operator_eq(&raw const (*__lhs), __rhs) });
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
pub struct Cmp {
    pub a: i32,
    pub b: i32,
}
impl Cmp {
    pub unsafe fn operator_cmp(this: *const Self, _a0: *const Cmp) -> libcc2rs::StrongOrdering {
        {
            let mut cmp: libcc2rs::StrongOrdering =
                libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*this).a), &((*_a0).a)));
            if !(libcc2rs::is_eq(cmp)) {
                return cmp;
            }
        }
        {
            let mut cmp: libcc2rs::StrongOrdering =
                libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*this).b), &((*_a0).b)));
            if !(libcc2rs::is_eq(cmp)) {
                return cmp;
            }
        }
        return libcc2rs::STRONG_ORDERING_EQUAL;
    }
    pub unsafe fn operator_eq(this: *const Self, _a0: *const Cmp) -> bool {
        return (((*this).a) == ((*_a0).a)) && (((*this).b) == ((*_a0).b));
    }
}
impl Cpp17EqualityComparableUnsafe for Cmp {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<Cmp>>,
        __rhs: LvalueRefUnsafe<Const<Cmp>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Cmp);
        let __rhs = (__rhs.as_ptr() as *const Cmp);
        __return.write((unsafe { Cmp::operator_eq(&raw const (*__lhs), __rhs) }));
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<Cmp>>,
        __rhs: LvalueRefUnsafe<Const<Cmp>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Cmp);
        let __rhs = (__rhs.as_ptr() as *const Cmp);
        return (unsafe { Cmp::operator_eq(&raw const (*__lhs), __rhs) });
    }
}
impl WeaklyEqualityComparableWithUnsafe for Cmp {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<Cmp>>,
        __rhs: LvalueRefUnsafe<Const<Cmp>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Cmp);
        let __rhs = (__rhs.as_ptr() as *const Cmp);
        __return.write(!(unsafe { Cmp::operator_eq(&raw const (*__lhs), __rhs) }));
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<Cmp>>,
        __rhs: LvalueRefUnsafe<Const<Cmp>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Cmp);
        let __rhs = (__rhs.as_ptr() as *const Cmp);
        return !(unsafe { Cmp::operator_eq(&raw const (*__lhs), __rhs) });
    }
}
impl LessThanComparableUnsafe for Cmp {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<Cmp>>,
        __rhs: LvalueRefUnsafe<Const<Cmp>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Cmp);
        let __rhs = (__rhs.as_ptr() as *const Cmp);
        __return.write(libcc2rs::is_lt(
            (unsafe { Cmp::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<Cmp>>,
        __rhs: LvalueRefUnsafe<Const<Cmp>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Cmp);
        let __rhs = (__rhs.as_ptr() as *const Cmp);
        return libcc2rs::is_lt((unsafe { Cmp::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
}
impl PartiallyOrderedWithUnsafe for Cmp {
    type LessResult = bool;
    unsafe fn less(
        __return: *mut Self::LessResult,
        __lhs: LvalueRefUnsafe<Const<Cmp>>,
        __rhs: LvalueRefUnsafe<Const<Cmp>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Cmp);
        let __rhs = (__rhs.as_ptr() as *const Cmp);
        __return.write(libcc2rs::is_lt(
            (unsafe { Cmp::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<Cmp>>,
        __rhs: LvalueRefUnsafe<Const<Cmp>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Cmp);
        let __rhs = (__rhs.as_ptr() as *const Cmp);
        return libcc2rs::is_lt((unsafe { Cmp::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
    type GreaterResult = bool;
    unsafe fn greater(
        __return: *mut Self::GreaterResult,
        __lhs: LvalueRefUnsafe<Const<Cmp>>,
        __rhs: LvalueRefUnsafe<Const<Cmp>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Cmp);
        let __rhs = (__rhs.as_ptr() as *const Cmp);
        __return.write(libcc2rs::is_gt(
            (unsafe { Cmp::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_greater(
        __lhs: LvalueRefUnsafe<Const<Cmp>>,
        __rhs: LvalueRefUnsafe<Const<Cmp>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Cmp);
        let __rhs = (__rhs.as_ptr() as *const Cmp);
        return libcc2rs::is_gt((unsafe { Cmp::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
    type LessEqualResult = bool;
    unsafe fn less_equal(
        __return: *mut Self::LessEqualResult,
        __lhs: LvalueRefUnsafe<Const<Cmp>>,
        __rhs: LvalueRefUnsafe<Const<Cmp>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Cmp);
        let __rhs = (__rhs.as_ptr() as *const Cmp);
        __return.write(libcc2rs::is_lteq(
            (unsafe { Cmp::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_less_equal(
        __lhs: LvalueRefUnsafe<Const<Cmp>>,
        __rhs: LvalueRefUnsafe<Const<Cmp>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Cmp);
        let __rhs = (__rhs.as_ptr() as *const Cmp);
        return libcc2rs::is_lteq((unsafe { Cmp::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
    type GreaterEqualResult = bool;
    unsafe fn greater_equal(
        __return: *mut Self::GreaterEqualResult,
        __lhs: LvalueRefUnsafe<Const<Cmp>>,
        __rhs: LvalueRefUnsafe<Const<Cmp>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Cmp);
        let __rhs = (__rhs.as_ptr() as *const Cmp);
        __return.write(libcc2rs::is_gteq(
            (unsafe { Cmp::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_greater_equal(
        __lhs: LvalueRefUnsafe<Const<Cmp>>,
        __rhs: LvalueRefUnsafe<Const<Cmp>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Cmp);
        let __rhs = (__rhs.as_ptr() as *const Cmp);
        return libcc2rs::is_gteq((unsafe { Cmp::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
}
impl ThreeWayComparableUnsafe for Cmp {
    type Category = libcc2rs::StrongOrdering;
    unsafe fn three_way(
        __lhs: LvalueRefUnsafe<Const<Cmp>>,
        __rhs: LvalueRefUnsafe<Const<Cmp>>,
    ) -> Self::Category {
        let __lhs = (__lhs.as_ptr() as *const Cmp);
        let __rhs = (__rhs.as_ptr() as *const Cmp);
        return (unsafe { Cmp::operator_cmp(&raw const (*__lhs), __rhs) });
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
pub struct Both {
    pub a: i32,
}
impl Both {
    pub unsafe fn operator_eq(this: *const Self, _a0: *const Both) -> bool {
        return (((*this).a) == ((*_a0).a));
    }
    pub unsafe fn operator_cmp(this: *const Self, _a0: *const Both) -> libcc2rs::StrongOrdering {
        {
            let mut cmp: libcc2rs::StrongOrdering =
                libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*this).a), &((*_a0).a)));
            if !(libcc2rs::is_eq(cmp)) {
                return cmp;
            }
        }
        return libcc2rs::STRONG_ORDERING_EQUAL;
    }
}
impl Cpp17EqualityComparableUnsafe for Both {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<Both>>,
        __rhs: LvalueRefUnsafe<Const<Both>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Both);
        let __rhs = (__rhs.as_ptr() as *const Both);
        __return.write((unsafe { Both::operator_eq(&raw const (*__lhs), __rhs) }));
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<Both>>,
        __rhs: LvalueRefUnsafe<Const<Both>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Both);
        let __rhs = (__rhs.as_ptr() as *const Both);
        return (unsafe { Both::operator_eq(&raw const (*__lhs), __rhs) });
    }
}
impl WeaklyEqualityComparableWithUnsafe for Both {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<Both>>,
        __rhs: LvalueRefUnsafe<Const<Both>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Both);
        let __rhs = (__rhs.as_ptr() as *const Both);
        __return.write(!(unsafe { Both::operator_eq(&raw const (*__lhs), __rhs) }));
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<Both>>,
        __rhs: LvalueRefUnsafe<Const<Both>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Both);
        let __rhs = (__rhs.as_ptr() as *const Both);
        return !(unsafe { Both::operator_eq(&raw const (*__lhs), __rhs) });
    }
}
impl LessThanComparableUnsafe for Both {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<Both>>,
        __rhs: LvalueRefUnsafe<Const<Both>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Both);
        let __rhs = (__rhs.as_ptr() as *const Both);
        __return.write(libcc2rs::is_lt(
            (unsafe { Both::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<Both>>,
        __rhs: LvalueRefUnsafe<Const<Both>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Both);
        let __rhs = (__rhs.as_ptr() as *const Both);
        return libcc2rs::is_lt((unsafe { Both::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
}
impl PartiallyOrderedWithUnsafe for Both {
    type LessResult = bool;
    unsafe fn less(
        __return: *mut Self::LessResult,
        __lhs: LvalueRefUnsafe<Const<Both>>,
        __rhs: LvalueRefUnsafe<Const<Both>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Both);
        let __rhs = (__rhs.as_ptr() as *const Both);
        __return.write(libcc2rs::is_lt(
            (unsafe { Both::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<Both>>,
        __rhs: LvalueRefUnsafe<Const<Both>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Both);
        let __rhs = (__rhs.as_ptr() as *const Both);
        return libcc2rs::is_lt((unsafe { Both::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
    type GreaterResult = bool;
    unsafe fn greater(
        __return: *mut Self::GreaterResult,
        __lhs: LvalueRefUnsafe<Const<Both>>,
        __rhs: LvalueRefUnsafe<Const<Both>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Both);
        let __rhs = (__rhs.as_ptr() as *const Both);
        __return.write(libcc2rs::is_gt(
            (unsafe { Both::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_greater(
        __lhs: LvalueRefUnsafe<Const<Both>>,
        __rhs: LvalueRefUnsafe<Const<Both>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Both);
        let __rhs = (__rhs.as_ptr() as *const Both);
        return libcc2rs::is_gt((unsafe { Both::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
    type LessEqualResult = bool;
    unsafe fn less_equal(
        __return: *mut Self::LessEqualResult,
        __lhs: LvalueRefUnsafe<Const<Both>>,
        __rhs: LvalueRefUnsafe<Const<Both>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Both);
        let __rhs = (__rhs.as_ptr() as *const Both);
        __return.write(libcc2rs::is_lteq(
            (unsafe { Both::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_less_equal(
        __lhs: LvalueRefUnsafe<Const<Both>>,
        __rhs: LvalueRefUnsafe<Const<Both>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Both);
        let __rhs = (__rhs.as_ptr() as *const Both);
        return libcc2rs::is_lteq((unsafe { Both::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
    type GreaterEqualResult = bool;
    unsafe fn greater_equal(
        __return: *mut Self::GreaterEqualResult,
        __lhs: LvalueRefUnsafe<Const<Both>>,
        __rhs: LvalueRefUnsafe<Const<Both>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Both);
        let __rhs = (__rhs.as_ptr() as *const Both);
        __return.write(libcc2rs::is_gteq(
            (unsafe { Both::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_greater_equal(
        __lhs: LvalueRefUnsafe<Const<Both>>,
        __rhs: LvalueRefUnsafe<Const<Both>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Both);
        let __rhs = (__rhs.as_ptr() as *const Both);
        return libcc2rs::is_gteq((unsafe { Both::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
}
impl ThreeWayComparableUnsafe for Both {
    type Category = libcc2rs::StrongOrdering;
    unsafe fn three_way(
        __lhs: LvalueRefUnsafe<Const<Both>>,
        __rhs: LvalueRefUnsafe<Const<Both>>,
    ) -> Self::Category {
        let __lhs = (__lhs.as_ptr() as *const Both);
        let __rhs = (__rhs.as_ptr() as *const Both);
        return (unsafe { Both::operator_cmp(&raw const (*__lhs), __rhs) });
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
pub struct OrdOnly {
    pub a: i32,
}
impl OrdOnly {
    pub unsafe fn operator_cmp(this: *const Self, _a0: *const OrdOnly) -> libcc2rs::StrongOrdering {
        {
            let mut cmp: libcc2rs::StrongOrdering =
                libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*this).a), &((*_a0).a)));
            if !(libcc2rs::is_eq(cmp)) {
                return cmp;
            }
        }
        return libcc2rs::STRONG_ORDERING_EQUAL;
    }
}
impl LessThanComparableUnsafe for OrdOnly {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<OrdOnly>>,
        __rhs: LvalueRefUnsafe<Const<OrdOnly>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const OrdOnly);
        let __rhs = (__rhs.as_ptr() as *const OrdOnly);
        __return.write(libcc2rs::is_lt(
            (unsafe { OrdOnly::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<OrdOnly>>,
        __rhs: LvalueRefUnsafe<Const<OrdOnly>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const OrdOnly);
        let __rhs = (__rhs.as_ptr() as *const OrdOnly);
        return libcc2rs::is_lt((unsafe { OrdOnly::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
}
impl PartiallyOrderedWithUnsafe for OrdOnly {
    type LessResult = bool;
    unsafe fn less(
        __return: *mut Self::LessResult,
        __lhs: LvalueRefUnsafe<Const<OrdOnly>>,
        __rhs: LvalueRefUnsafe<Const<OrdOnly>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const OrdOnly);
        let __rhs = (__rhs.as_ptr() as *const OrdOnly);
        __return.write(libcc2rs::is_lt(
            (unsafe { OrdOnly::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<OrdOnly>>,
        __rhs: LvalueRefUnsafe<Const<OrdOnly>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const OrdOnly);
        let __rhs = (__rhs.as_ptr() as *const OrdOnly);
        return libcc2rs::is_lt((unsafe { OrdOnly::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
    type GreaterResult = bool;
    unsafe fn greater(
        __return: *mut Self::GreaterResult,
        __lhs: LvalueRefUnsafe<Const<OrdOnly>>,
        __rhs: LvalueRefUnsafe<Const<OrdOnly>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const OrdOnly);
        let __rhs = (__rhs.as_ptr() as *const OrdOnly);
        __return.write(libcc2rs::is_gt(
            (unsafe { OrdOnly::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_greater(
        __lhs: LvalueRefUnsafe<Const<OrdOnly>>,
        __rhs: LvalueRefUnsafe<Const<OrdOnly>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const OrdOnly);
        let __rhs = (__rhs.as_ptr() as *const OrdOnly);
        return libcc2rs::is_gt((unsafe { OrdOnly::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
    type LessEqualResult = bool;
    unsafe fn less_equal(
        __return: *mut Self::LessEqualResult,
        __lhs: LvalueRefUnsafe<Const<OrdOnly>>,
        __rhs: LvalueRefUnsafe<Const<OrdOnly>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const OrdOnly);
        let __rhs = (__rhs.as_ptr() as *const OrdOnly);
        __return.write(libcc2rs::is_lteq(
            (unsafe { OrdOnly::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_less_equal(
        __lhs: LvalueRefUnsafe<Const<OrdOnly>>,
        __rhs: LvalueRefUnsafe<Const<OrdOnly>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const OrdOnly);
        let __rhs = (__rhs.as_ptr() as *const OrdOnly);
        return libcc2rs::is_lteq((unsafe { OrdOnly::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
    type GreaterEqualResult = bool;
    unsafe fn greater_equal(
        __return: *mut Self::GreaterEqualResult,
        __lhs: LvalueRefUnsafe<Const<OrdOnly>>,
        __rhs: LvalueRefUnsafe<Const<OrdOnly>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const OrdOnly);
        let __rhs = (__rhs.as_ptr() as *const OrdOnly);
        __return.write(libcc2rs::is_gteq(
            (unsafe { OrdOnly::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_greater_equal(
        __lhs: LvalueRefUnsafe<Const<OrdOnly>>,
        __rhs: LvalueRefUnsafe<Const<OrdOnly>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const OrdOnly);
        let __rhs = (__rhs.as_ptr() as *const OrdOnly);
        return libcc2rs::is_gteq((unsafe { OrdOnly::operator_cmp(&raw const (*__lhs), __rhs) }));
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
pub struct Inner {
    pub x: i32,
}
impl Inner {
    pub unsafe fn operator_cmp(this: *const Self, _a0: *const Inner) -> libcc2rs::StrongOrdering {
        {
            let mut cmp: libcc2rs::StrongOrdering =
                libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*this).x), &((*_a0).x)));
            if !(libcc2rs::is_eq(cmp)) {
                return cmp;
            }
        }
        return libcc2rs::STRONG_ORDERING_EQUAL;
    }
    pub unsafe fn operator_eq(this: *const Self, _a0: *const Inner) -> bool {
        return (((*this).x) == ((*_a0).x));
    }
}
impl Cpp17EqualityComparableUnsafe for Inner {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<Inner>>,
        __rhs: LvalueRefUnsafe<Const<Inner>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Inner);
        let __rhs = (__rhs.as_ptr() as *const Inner);
        __return.write((unsafe { Inner::operator_eq(&raw const (*__lhs), __rhs) }));
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<Inner>>,
        __rhs: LvalueRefUnsafe<Const<Inner>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Inner);
        let __rhs = (__rhs.as_ptr() as *const Inner);
        return (unsafe { Inner::operator_eq(&raw const (*__lhs), __rhs) });
    }
}
impl WeaklyEqualityComparableWithUnsafe for Inner {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<Inner>>,
        __rhs: LvalueRefUnsafe<Const<Inner>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Inner);
        let __rhs = (__rhs.as_ptr() as *const Inner);
        __return.write(!(unsafe { Inner::operator_eq(&raw const (*__lhs), __rhs) }));
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<Inner>>,
        __rhs: LvalueRefUnsafe<Const<Inner>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Inner);
        let __rhs = (__rhs.as_ptr() as *const Inner);
        return !(unsafe { Inner::operator_eq(&raw const (*__lhs), __rhs) });
    }
}
impl LessThanComparableUnsafe for Inner {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<Inner>>,
        __rhs: LvalueRefUnsafe<Const<Inner>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Inner);
        let __rhs = (__rhs.as_ptr() as *const Inner);
        __return.write(libcc2rs::is_lt(
            (unsafe { Inner::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<Inner>>,
        __rhs: LvalueRefUnsafe<Const<Inner>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Inner);
        let __rhs = (__rhs.as_ptr() as *const Inner);
        return libcc2rs::is_lt((unsafe { Inner::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
}
impl PartiallyOrderedWithUnsafe for Inner {
    type LessResult = bool;
    unsafe fn less(
        __return: *mut Self::LessResult,
        __lhs: LvalueRefUnsafe<Const<Inner>>,
        __rhs: LvalueRefUnsafe<Const<Inner>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Inner);
        let __rhs = (__rhs.as_ptr() as *const Inner);
        __return.write(libcc2rs::is_lt(
            (unsafe { Inner::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<Inner>>,
        __rhs: LvalueRefUnsafe<Const<Inner>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Inner);
        let __rhs = (__rhs.as_ptr() as *const Inner);
        return libcc2rs::is_lt((unsafe { Inner::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
    type GreaterResult = bool;
    unsafe fn greater(
        __return: *mut Self::GreaterResult,
        __lhs: LvalueRefUnsafe<Const<Inner>>,
        __rhs: LvalueRefUnsafe<Const<Inner>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Inner);
        let __rhs = (__rhs.as_ptr() as *const Inner);
        __return.write(libcc2rs::is_gt(
            (unsafe { Inner::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_greater(
        __lhs: LvalueRefUnsafe<Const<Inner>>,
        __rhs: LvalueRefUnsafe<Const<Inner>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Inner);
        let __rhs = (__rhs.as_ptr() as *const Inner);
        return libcc2rs::is_gt((unsafe { Inner::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
    type LessEqualResult = bool;
    unsafe fn less_equal(
        __return: *mut Self::LessEqualResult,
        __lhs: LvalueRefUnsafe<Const<Inner>>,
        __rhs: LvalueRefUnsafe<Const<Inner>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Inner);
        let __rhs = (__rhs.as_ptr() as *const Inner);
        __return.write(libcc2rs::is_lteq(
            (unsafe { Inner::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_less_equal(
        __lhs: LvalueRefUnsafe<Const<Inner>>,
        __rhs: LvalueRefUnsafe<Const<Inner>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Inner);
        let __rhs = (__rhs.as_ptr() as *const Inner);
        return libcc2rs::is_lteq((unsafe { Inner::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
    type GreaterEqualResult = bool;
    unsafe fn greater_equal(
        __return: *mut Self::GreaterEqualResult,
        __lhs: LvalueRefUnsafe<Const<Inner>>,
        __rhs: LvalueRefUnsafe<Const<Inner>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Inner);
        let __rhs = (__rhs.as_ptr() as *const Inner);
        __return.write(libcc2rs::is_gteq(
            (unsafe { Inner::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_greater_equal(
        __lhs: LvalueRefUnsafe<Const<Inner>>,
        __rhs: LvalueRefUnsafe<Const<Inner>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Inner);
        let __rhs = (__rhs.as_ptr() as *const Inner);
        return libcc2rs::is_gteq((unsafe { Inner::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
}
impl ThreeWayComparableUnsafe for Inner {
    type Category = libcc2rs::StrongOrdering;
    unsafe fn three_way(
        __lhs: LvalueRefUnsafe<Const<Inner>>,
        __rhs: LvalueRefUnsafe<Const<Inner>>,
    ) -> Self::Category {
        let __lhs = (__lhs.as_ptr() as *const Inner);
        let __rhs = (__rhs.as_ptr() as *const Inner);
        return (unsafe { Inner::operator_cmp(&raw const (*__lhs), __rhs) });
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
pub struct Outer {
    pub i: Inner,
    pub y: i32,
}
impl Outer {
    pub unsafe fn operator_cmp(this: *const Self, _a0: *const Outer) -> libcc2rs::StrongOrdering {
        {
            let mut cmp: libcc2rs::StrongOrdering = (unsafe {
                let _arg0: *const Inner = &(*_a0).i;
                Inner::operator_cmp(&raw const (*this).i, _arg0)
            });
            if !(libcc2rs::is_eq(cmp)) {
                return cmp;
            }
        }
        {
            let mut cmp: libcc2rs::StrongOrdering =
                libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*this).y), &((*_a0).y)));
            if !(libcc2rs::is_eq(cmp)) {
                return cmp;
            }
        }
        return libcc2rs::STRONG_ORDERING_EQUAL;
    }
    pub unsafe fn operator_eq(this: *const Self, _a0: *const Outer) -> bool {
        return (unsafe {
            let _arg0: *const Inner = &(*_a0).i;
            Inner::operator_eq(&raw const (*this).i, _arg0)
        }) && (((*this).y) == ((*_a0).y));
    }
}
impl Cpp17EqualityComparableUnsafe for Outer {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<Outer>>,
        __rhs: LvalueRefUnsafe<Const<Outer>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Outer);
        let __rhs = (__rhs.as_ptr() as *const Outer);
        __return.write((unsafe { Outer::operator_eq(&raw const (*__lhs), __rhs) }));
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<Outer>>,
        __rhs: LvalueRefUnsafe<Const<Outer>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Outer);
        let __rhs = (__rhs.as_ptr() as *const Outer);
        return (unsafe { Outer::operator_eq(&raw const (*__lhs), __rhs) });
    }
}
impl WeaklyEqualityComparableWithUnsafe for Outer {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<Outer>>,
        __rhs: LvalueRefUnsafe<Const<Outer>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Outer);
        let __rhs = (__rhs.as_ptr() as *const Outer);
        __return.write(!(unsafe { Outer::operator_eq(&raw const (*__lhs), __rhs) }));
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<Outer>>,
        __rhs: LvalueRefUnsafe<Const<Outer>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Outer);
        let __rhs = (__rhs.as_ptr() as *const Outer);
        return !(unsafe { Outer::operator_eq(&raw const (*__lhs), __rhs) });
    }
}
impl LessThanComparableUnsafe for Outer {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<Outer>>,
        __rhs: LvalueRefUnsafe<Const<Outer>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Outer);
        let __rhs = (__rhs.as_ptr() as *const Outer);
        __return.write(libcc2rs::is_lt(
            (unsafe { Outer::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<Outer>>,
        __rhs: LvalueRefUnsafe<Const<Outer>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Outer);
        let __rhs = (__rhs.as_ptr() as *const Outer);
        return libcc2rs::is_lt((unsafe { Outer::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
}
impl PartiallyOrderedWithUnsafe for Outer {
    type LessResult = bool;
    unsafe fn less(
        __return: *mut Self::LessResult,
        __lhs: LvalueRefUnsafe<Const<Outer>>,
        __rhs: LvalueRefUnsafe<Const<Outer>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Outer);
        let __rhs = (__rhs.as_ptr() as *const Outer);
        __return.write(libcc2rs::is_lt(
            (unsafe { Outer::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<Outer>>,
        __rhs: LvalueRefUnsafe<Const<Outer>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Outer);
        let __rhs = (__rhs.as_ptr() as *const Outer);
        return libcc2rs::is_lt((unsafe { Outer::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
    type GreaterResult = bool;
    unsafe fn greater(
        __return: *mut Self::GreaterResult,
        __lhs: LvalueRefUnsafe<Const<Outer>>,
        __rhs: LvalueRefUnsafe<Const<Outer>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Outer);
        let __rhs = (__rhs.as_ptr() as *const Outer);
        __return.write(libcc2rs::is_gt(
            (unsafe { Outer::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_greater(
        __lhs: LvalueRefUnsafe<Const<Outer>>,
        __rhs: LvalueRefUnsafe<Const<Outer>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Outer);
        let __rhs = (__rhs.as_ptr() as *const Outer);
        return libcc2rs::is_gt((unsafe { Outer::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
    type LessEqualResult = bool;
    unsafe fn less_equal(
        __return: *mut Self::LessEqualResult,
        __lhs: LvalueRefUnsafe<Const<Outer>>,
        __rhs: LvalueRefUnsafe<Const<Outer>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Outer);
        let __rhs = (__rhs.as_ptr() as *const Outer);
        __return.write(libcc2rs::is_lteq(
            (unsafe { Outer::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_less_equal(
        __lhs: LvalueRefUnsafe<Const<Outer>>,
        __rhs: LvalueRefUnsafe<Const<Outer>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Outer);
        let __rhs = (__rhs.as_ptr() as *const Outer);
        return libcc2rs::is_lteq((unsafe { Outer::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
    type GreaterEqualResult = bool;
    unsafe fn greater_equal(
        __return: *mut Self::GreaterEqualResult,
        __lhs: LvalueRefUnsafe<Const<Outer>>,
        __rhs: LvalueRefUnsafe<Const<Outer>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Outer);
        let __rhs = (__rhs.as_ptr() as *const Outer);
        __return.write(libcc2rs::is_gteq(
            (unsafe { Outer::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_greater_equal(
        __lhs: LvalueRefUnsafe<Const<Outer>>,
        __rhs: LvalueRefUnsafe<Const<Outer>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Outer);
        let __rhs = (__rhs.as_ptr() as *const Outer);
        return libcc2rs::is_gteq((unsafe { Outer::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
}
impl ThreeWayComparableUnsafe for Outer {
    type Category = libcc2rs::StrongOrdering;
    unsafe fn three_way(
        __lhs: LvalueRefUnsafe<Const<Outer>>,
        __rhs: LvalueRefUnsafe<Const<Outer>>,
    ) -> Self::Category {
        let __lhs = (__lhs.as_ptr() as *const Outer);
        let __rhs = (__rhs.as_ptr() as *const Outer);
        return (unsafe { Outer::operator_cmp(&raw const (*__lhs), __rhs) });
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
pub struct Secondary {
    pub a: i32,
}
impl Secondary {
    pub unsafe fn operator_eq(this: *const Self, _a0: *const Secondary) -> bool {
        return (((*this).a) == ((*_a0).a));
    }
    pub unsafe fn operator_ne(this: *const Self, _a0: *const Secondary) -> bool {
        return !(unsafe { Secondary::operator_eq(&raw const (*this), _a0) });
    }
    pub unsafe fn operator_cmp(
        this: *const Self,
        _a0: *const Secondary,
    ) -> libcc2rs::StrongOrdering {
        {
            let mut cmp: libcc2rs::StrongOrdering =
                libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*this).a), &((*_a0).a)));
            if !(libcc2rs::is_eq(cmp)) {
                return cmp;
            }
        }
        return libcc2rs::STRONG_ORDERING_EQUAL;
    }
    pub unsafe fn operator_lt(this: *const Self, _a0: *const Secondary) -> bool {
        return libcc2rs::is_lt((unsafe { Secondary::operator_cmp(&raw const (*this), _a0) }));
    }
    pub unsafe fn operator_ge(this: *const Self, _a0: *const Secondary) -> bool {
        return libcc2rs::is_gteq((unsafe { Secondary::operator_cmp(&raw const (*this), _a0) }));
    }
}
impl Cpp17EqualityComparableUnsafe for Secondary {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<Secondary>>,
        __rhs: LvalueRefUnsafe<Const<Secondary>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Secondary);
        let __rhs = (__rhs.as_ptr() as *const Secondary);
        __return.write((unsafe { Secondary::operator_eq(&raw const (*__lhs), __rhs) }));
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<Secondary>>,
        __rhs: LvalueRefUnsafe<Const<Secondary>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Secondary);
        let __rhs = (__rhs.as_ptr() as *const Secondary);
        return (unsafe { Secondary::operator_eq(&raw const (*__lhs), __rhs) });
    }
}
impl WeaklyEqualityComparableWithUnsafe for Secondary {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<Secondary>>,
        __rhs: LvalueRefUnsafe<Const<Secondary>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Secondary);
        let __rhs = (__rhs.as_ptr() as *const Secondary);
        __return.write((unsafe { Secondary::operator_ne(&raw const (*__lhs), __rhs) }));
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<Secondary>>,
        __rhs: LvalueRefUnsafe<Const<Secondary>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Secondary);
        let __rhs = (__rhs.as_ptr() as *const Secondary);
        return (unsafe { Secondary::operator_ne(&raw const (*__lhs), __rhs) });
    }
}
impl LessThanComparableUnsafe for Secondary {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<Secondary>>,
        __rhs: LvalueRefUnsafe<Const<Secondary>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Secondary);
        let __rhs = (__rhs.as_ptr() as *const Secondary);
        __return.write((unsafe { Secondary::operator_lt(&raw const (*__lhs), __rhs) }));
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<Secondary>>,
        __rhs: LvalueRefUnsafe<Const<Secondary>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Secondary);
        let __rhs = (__rhs.as_ptr() as *const Secondary);
        return (unsafe { Secondary::operator_lt(&raw const (*__lhs), __rhs) });
    }
}
impl PartiallyOrderedWithUnsafe for Secondary {
    type LessResult = bool;
    unsafe fn less(
        __return: *mut Self::LessResult,
        __lhs: LvalueRefUnsafe<Const<Secondary>>,
        __rhs: LvalueRefUnsafe<Const<Secondary>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Secondary);
        let __rhs = (__rhs.as_ptr() as *const Secondary);
        __return.write((unsafe { Secondary::operator_lt(&raw const (*__lhs), __rhs) }));
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<Secondary>>,
        __rhs: LvalueRefUnsafe<Const<Secondary>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Secondary);
        let __rhs = (__rhs.as_ptr() as *const Secondary);
        return (unsafe { Secondary::operator_lt(&raw const (*__lhs), __rhs) });
    }
    type GreaterResult = bool;
    unsafe fn greater(
        __return: *mut Self::GreaterResult,
        __lhs: LvalueRefUnsafe<Const<Secondary>>,
        __rhs: LvalueRefUnsafe<Const<Secondary>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Secondary);
        let __rhs = (__rhs.as_ptr() as *const Secondary);
        __return.write(libcc2rs::is_gt(
            (unsafe { Secondary::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_greater(
        __lhs: LvalueRefUnsafe<Const<Secondary>>,
        __rhs: LvalueRefUnsafe<Const<Secondary>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Secondary);
        let __rhs = (__rhs.as_ptr() as *const Secondary);
        return libcc2rs::is_gt((unsafe { Secondary::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
    type LessEqualResult = bool;
    unsafe fn less_equal(
        __return: *mut Self::LessEqualResult,
        __lhs: LvalueRefUnsafe<Const<Secondary>>,
        __rhs: LvalueRefUnsafe<Const<Secondary>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Secondary);
        let __rhs = (__rhs.as_ptr() as *const Secondary);
        __return.write(libcc2rs::is_lteq(
            (unsafe { Secondary::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_less_equal(
        __lhs: LvalueRefUnsafe<Const<Secondary>>,
        __rhs: LvalueRefUnsafe<Const<Secondary>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Secondary);
        let __rhs = (__rhs.as_ptr() as *const Secondary);
        return libcc2rs::is_lteq((unsafe { Secondary::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
    type GreaterEqualResult = bool;
    unsafe fn greater_equal(
        __return: *mut Self::GreaterEqualResult,
        __lhs: LvalueRefUnsafe<Const<Secondary>>,
        __rhs: LvalueRefUnsafe<Const<Secondary>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Secondary);
        let __rhs = (__rhs.as_ptr() as *const Secondary);
        __return.write((unsafe { Secondary::operator_ge(&raw const (*__lhs), __rhs) }));
    }
    unsafe fn is_greater_equal(
        __lhs: LvalueRefUnsafe<Const<Secondary>>,
        __rhs: LvalueRefUnsafe<Const<Secondary>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Secondary);
        let __rhs = (__rhs.as_ptr() as *const Secondary);
        return (unsafe { Secondary::operator_ge(&raw const (*__lhs), __rhs) });
    }
}
impl ThreeWayComparableUnsafe for Secondary {
    type Category = libcc2rs::StrongOrdering;
    unsafe fn three_way(
        __lhs: LvalueRefUnsafe<Const<Secondary>>,
        __rhs: LvalueRefUnsafe<Const<Secondary>>,
    ) -> Self::Category {
        let __lhs = (__lhs.as_ptr() as *const Secondary);
        let __rhs = (__rhs.as_ptr() as *const Secondary);
        return (unsafe { Secondary::operator_cmp(&raw const (*__lhs), __rhs) });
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
pub struct PtrMember {
    pub p: *mut i32,
}
impl PtrMember {
    pub unsafe fn operator_cmp(
        this: *const Self,
        _a0: *const PtrMember,
    ) -> libcc2rs::StrongOrdering {
        {
            let mut cmp: libcc2rs::StrongOrdering =
                libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*this).p), &((*_a0).p)));
            if !(libcc2rs::is_eq(cmp)) {
                return cmp;
            }
        }
        return libcc2rs::STRONG_ORDERING_EQUAL;
    }
    pub unsafe fn operator_eq(this: *const Self, _a0: *const PtrMember) -> bool {
        return (((*this).p) == ((*_a0).p));
    }
}
impl Cpp17EqualityComparableUnsafe for PtrMember {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<PtrMember>>,
        __rhs: LvalueRefUnsafe<Const<PtrMember>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const PtrMember);
        let __rhs = (__rhs.as_ptr() as *const PtrMember);
        __return.write((unsafe { PtrMember::operator_eq(&raw const (*__lhs), __rhs) }));
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<PtrMember>>,
        __rhs: LvalueRefUnsafe<Const<PtrMember>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const PtrMember);
        let __rhs = (__rhs.as_ptr() as *const PtrMember);
        return (unsafe { PtrMember::operator_eq(&raw const (*__lhs), __rhs) });
    }
}
impl WeaklyEqualityComparableWithUnsafe for PtrMember {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<PtrMember>>,
        __rhs: LvalueRefUnsafe<Const<PtrMember>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const PtrMember);
        let __rhs = (__rhs.as_ptr() as *const PtrMember);
        __return.write(!(unsafe { PtrMember::operator_eq(&raw const (*__lhs), __rhs) }));
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<PtrMember>>,
        __rhs: LvalueRefUnsafe<Const<PtrMember>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const PtrMember);
        let __rhs = (__rhs.as_ptr() as *const PtrMember);
        return !(unsafe { PtrMember::operator_eq(&raw const (*__lhs), __rhs) });
    }
}
impl LessThanComparableUnsafe for PtrMember {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<PtrMember>>,
        __rhs: LvalueRefUnsafe<Const<PtrMember>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const PtrMember);
        let __rhs = (__rhs.as_ptr() as *const PtrMember);
        __return.write(libcc2rs::is_lt(
            (unsafe { PtrMember::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<PtrMember>>,
        __rhs: LvalueRefUnsafe<Const<PtrMember>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const PtrMember);
        let __rhs = (__rhs.as_ptr() as *const PtrMember);
        return libcc2rs::is_lt((unsafe { PtrMember::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
}
impl PartiallyOrderedWithUnsafe for PtrMember {
    type LessResult = bool;
    unsafe fn less(
        __return: *mut Self::LessResult,
        __lhs: LvalueRefUnsafe<Const<PtrMember>>,
        __rhs: LvalueRefUnsafe<Const<PtrMember>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const PtrMember);
        let __rhs = (__rhs.as_ptr() as *const PtrMember);
        __return.write(libcc2rs::is_lt(
            (unsafe { PtrMember::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<PtrMember>>,
        __rhs: LvalueRefUnsafe<Const<PtrMember>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const PtrMember);
        let __rhs = (__rhs.as_ptr() as *const PtrMember);
        return libcc2rs::is_lt((unsafe { PtrMember::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
    type GreaterResult = bool;
    unsafe fn greater(
        __return: *mut Self::GreaterResult,
        __lhs: LvalueRefUnsafe<Const<PtrMember>>,
        __rhs: LvalueRefUnsafe<Const<PtrMember>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const PtrMember);
        let __rhs = (__rhs.as_ptr() as *const PtrMember);
        __return.write(libcc2rs::is_gt(
            (unsafe { PtrMember::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_greater(
        __lhs: LvalueRefUnsafe<Const<PtrMember>>,
        __rhs: LvalueRefUnsafe<Const<PtrMember>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const PtrMember);
        let __rhs = (__rhs.as_ptr() as *const PtrMember);
        return libcc2rs::is_gt((unsafe { PtrMember::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
    type LessEqualResult = bool;
    unsafe fn less_equal(
        __return: *mut Self::LessEqualResult,
        __lhs: LvalueRefUnsafe<Const<PtrMember>>,
        __rhs: LvalueRefUnsafe<Const<PtrMember>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const PtrMember);
        let __rhs = (__rhs.as_ptr() as *const PtrMember);
        __return.write(libcc2rs::is_lteq(
            (unsafe { PtrMember::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_less_equal(
        __lhs: LvalueRefUnsafe<Const<PtrMember>>,
        __rhs: LvalueRefUnsafe<Const<PtrMember>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const PtrMember);
        let __rhs = (__rhs.as_ptr() as *const PtrMember);
        return libcc2rs::is_lteq((unsafe { PtrMember::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
    type GreaterEqualResult = bool;
    unsafe fn greater_equal(
        __return: *mut Self::GreaterEqualResult,
        __lhs: LvalueRefUnsafe<Const<PtrMember>>,
        __rhs: LvalueRefUnsafe<Const<PtrMember>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const PtrMember);
        let __rhs = (__rhs.as_ptr() as *const PtrMember);
        __return.write(libcc2rs::is_gteq(
            (unsafe { PtrMember::operator_cmp(&raw const (*__lhs), __rhs) }),
        ));
    }
    unsafe fn is_greater_equal(
        __lhs: LvalueRefUnsafe<Const<PtrMember>>,
        __rhs: LvalueRefUnsafe<Const<PtrMember>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const PtrMember);
        let __rhs = (__rhs.as_ptr() as *const PtrMember);
        return libcc2rs::is_gteq((unsafe { PtrMember::operator_cmp(&raw const (*__lhs), __rhs) }));
    }
}
impl ThreeWayComparableUnsafe for PtrMember {
    type Category = libcc2rs::StrongOrdering;
    unsafe fn three_way(
        __lhs: LvalueRefUnsafe<Const<PtrMember>>,
        __rhs: LvalueRefUnsafe<Const<PtrMember>>,
    ) -> Self::Category {
        let __lhs = (__lhs.as_ptr() as *const PtrMember);
        let __rhs = (__rhs.as_ptr() as *const PtrMember);
        return (unsafe { PtrMember::operator_cmp(&raw const (*__lhs), __rhs) });
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut e1: Eq = Eq { a: 1, b: 2 };
    let mut e2: Eq = Eq { a: 1, b: 2 };
    let mut e3: Eq = Eq { a: 1, b: 3 };
    assert!((unsafe { Eq::operator_eq(&raw const e1, &e2,) }));
    assert!(!(unsafe { Eq::operator_eq(&raw const e1, &e3,) }));
    let mut c1: Cmp = Cmp { a: 1, b: 2 };
    let mut c2: Cmp = Cmp { a: 1, b: 3 };
    let mut c3: Cmp = Cmp { a: 2, b: 0 };
    let mut c4: Cmp = Cmp { a: 1, b: 9 };
    assert!(libcc2rs::is_lt(
        (unsafe { Cmp::operator_cmp(&raw const c1, &c2,) })
    ));
    assert!(libcc2rs::is_gt(
        (unsafe { Cmp::operator_cmp(&raw const c3, &c4,) })
    ));
    assert!(
        (unsafe {
            let _arg0: *const Cmp = &c1;
            Cmp::operator_eq(&raw const c1, _arg0)
        })
    );
    assert!({
        let __a =
            libcc2rs::PartialOrdering::from((unsafe { Cmp::operator_cmp(&raw const c1, &c2) }));
        let __b = libcc2rs::PartialOrdering::from(libcc2rs::STRONG_ORDERING_LESS);
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    let mut b1: Both = Both { a: 1 };
    let mut b2: Both = Both { a: 2 };
    assert!(libcc2rs::is_lt(
        (unsafe { Both::operator_cmp(&raw const b1, &b2,) })
    ));
    assert!(
        (unsafe {
            let _arg0: *const Both = &b2;
            Both::operator_eq(&raw const b2, _arg0)
        })
    );
    let mut o1: OrdOnly = OrdOnly { a: 1 };
    let mut o2: OrdOnly = OrdOnly { a: 2 };
    assert!(libcc2rs::is_lt(
        (unsafe { OrdOnly::operator_cmp(&raw const o1, &o2,) })
    ));
    assert!({
        let __a =
            libcc2rs::PartialOrdering::from((unsafe { OrdOnly::operator_cmp(&raw const o2, &o1) }));
        let __b = libcc2rs::PartialOrdering::from(libcc2rs::STRONG_ORDERING_GREATER);
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    let mut x1: Outer = Outer {
        i: Inner { x: 1 },
        y: 9,
    };
    let mut x2: Outer = Outer {
        i: Inner { x: 2 },
        y: 0,
    };
    let mut x3: Outer = Outer {
        i: Inner { x: 1 },
        y: 9,
    };
    assert!(libcc2rs::is_lt(
        (unsafe { Outer::operator_cmp(&raw const x1, &x2,) })
    ));
    assert!((unsafe { Outer::operator_eq(&raw const x1, &x3,) }));
    assert!({
        let __a =
            libcc2rs::PartialOrdering::from((unsafe { Outer::operator_cmp(&raw const x2, &x1) }));
        let __b = libcc2rs::PartialOrdering::from(libcc2rs::STRONG_ORDERING_GREATER);
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    let mut s1: Secondary = Secondary { a: 1 };
    let mut s2: Secondary = Secondary { a: 2 };
    assert!((unsafe { Secondary::operator_ne(&raw const s1, &s2,) }));
    assert!((unsafe { Secondary::operator_lt(&raw const s1, &s2,) }));
    assert!((unsafe { Secondary::operator_ge(&raw const s2, &s1,) }));
    assert!(!(unsafe { Secondary::operator_lt(&raw const s2, &s1,) }));
    let mut arr: [i32; 2] = [0, 0];
    let mut p1: PtrMember = PtrMember {
        p: arr.as_mut_ptr(),
    };
    let mut p2: PtrMember = PtrMember {
        p: arr.as_mut_ptr().offset((1) as isize),
    };
    let mut p3: PtrMember = PtrMember {
        p: arr.as_mut_ptr(),
    };
    assert!(libcc2rs::is_lt(
        (unsafe { PtrMember::operator_cmp(&raw const p1, &p2,) })
    ));
    assert!((unsafe { PtrMember::operator_eq(&raw const p1, &p3,) }));
    assert!({
        let __a = libcc2rs::PartialOrdering::from(
            (unsafe { PtrMember::operator_cmp(&raw const p2, &p1) }),
        );
        let __b = libcc2rs::PartialOrdering::from(libcc2rs::STRONG_ORDERING_GREATER);
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
