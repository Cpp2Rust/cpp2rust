extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn operator_eq_0(_a0: *const Defaulted, _a1: *const Defaulted) -> bool {
    return (((*_a0).a) == ((*_a1).a)) && (((*_a0).b) == ((*_a1).b));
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
pub struct Defaulted {
    pub a: i32,
    pub b: i32,
}
impl Cpp17EqualityComparableUnsafe for Defaulted {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<Defaulted>>,
        __rhs: LvalueRefUnsafe<Const<Defaulted>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Defaulted);
        let __rhs = (__rhs.as_ptr() as *const Defaulted);
        __return.write(
            (unsafe {
                let _arg0: *const Defaulted = __lhs;
                operator_eq_0(_arg0, __rhs)
            }),
        );
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<Defaulted>>,
        __rhs: LvalueRefUnsafe<Const<Defaulted>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Defaulted);
        let __rhs = (__rhs.as_ptr() as *const Defaulted);
        return (unsafe {
            let _arg0: *const Defaulted = __lhs;
            operator_eq_0(_arg0, __rhs)
        });
    }
}
impl WeaklyEqualityComparableWithUnsafe for Defaulted {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<Defaulted>>,
        __rhs: LvalueRefUnsafe<Const<Defaulted>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Defaulted);
        let __rhs = (__rhs.as_ptr() as *const Defaulted);
        __return.write(
            !(unsafe {
                let _arg0: *const Defaulted = __lhs;
                operator_eq_0(_arg0, __rhs)
            }),
        );
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<Defaulted>>,
        __rhs: LvalueRefUnsafe<Const<Defaulted>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Defaulted);
        let __rhs = (__rhs.as_ptr() as *const Defaulted);
        return !(unsafe {
            let _arg0: *const Defaulted = __lhs;
            operator_eq_0(_arg0, __rhs)
        });
    }
}
pub unsafe fn operator_cmp_1(
    _a0: *const DefaultedOrd,
    _a1: *const DefaultedOrd,
) -> libcc2rs::StrongOrdering {
    {
        let mut cmp: libcc2rs::StrongOrdering =
            libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&((*_a0).a), &((*_a1).a)));
        if !(libcc2rs::is_eq(cmp)) {
            return cmp;
        }
    }
    return libcc2rs::STRONG_ORDERING_EQUAL;
}
pub unsafe fn operator_eq_2(_a0: *const DefaultedOrd, _a1: *const DefaultedOrd) -> bool {
    return (((*_a0).a) == ((*_a1).a));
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
pub struct DefaultedOrd {
    pub a: i32,
}
impl Cpp17EqualityComparableUnsafe for DefaultedOrd {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<DefaultedOrd>>,
        __rhs: LvalueRefUnsafe<Const<DefaultedOrd>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const DefaultedOrd);
        let __rhs = (__rhs.as_ptr() as *const DefaultedOrd);
        __return.write(
            (unsafe {
                let _arg0: *const DefaultedOrd = __lhs;
                operator_eq_2(_arg0, __rhs)
            }),
        );
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<DefaultedOrd>>,
        __rhs: LvalueRefUnsafe<Const<DefaultedOrd>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const DefaultedOrd);
        let __rhs = (__rhs.as_ptr() as *const DefaultedOrd);
        return (unsafe {
            let _arg0: *const DefaultedOrd = __lhs;
            operator_eq_2(_arg0, __rhs)
        });
    }
}
impl WeaklyEqualityComparableWithUnsafe for DefaultedOrd {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<DefaultedOrd>>,
        __rhs: LvalueRefUnsafe<Const<DefaultedOrd>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const DefaultedOrd);
        let __rhs = (__rhs.as_ptr() as *const DefaultedOrd);
        __return.write(
            !(unsafe {
                let _arg0: *const DefaultedOrd = __lhs;
                operator_eq_2(_arg0, __rhs)
            }),
        );
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<DefaultedOrd>>,
        __rhs: LvalueRefUnsafe<Const<DefaultedOrd>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const DefaultedOrd);
        let __rhs = (__rhs.as_ptr() as *const DefaultedOrd);
        return !(unsafe {
            let _arg0: *const DefaultedOrd = __lhs;
            operator_eq_2(_arg0, __rhs)
        });
    }
}
impl LessThanComparableUnsafe for DefaultedOrd {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<DefaultedOrd>>,
        __rhs: LvalueRefUnsafe<Const<DefaultedOrd>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const DefaultedOrd);
        let __rhs = (__rhs.as_ptr() as *const DefaultedOrd);
        __return.write(libcc2rs::is_lt(
            (unsafe {
                let _arg0: *const DefaultedOrd = __lhs;
                operator_cmp_1(_arg0, __rhs)
            }),
        ));
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<DefaultedOrd>>,
        __rhs: LvalueRefUnsafe<Const<DefaultedOrd>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const DefaultedOrd);
        let __rhs = (__rhs.as_ptr() as *const DefaultedOrd);
        return libcc2rs::is_lt(
            (unsafe {
                let _arg0: *const DefaultedOrd = __lhs;
                operator_cmp_1(_arg0, __rhs)
            }),
        );
    }
}
impl PartiallyOrderedWithUnsafe for DefaultedOrd {
    type LessResult = bool;
    unsafe fn less(
        __return: *mut Self::LessResult,
        __lhs: LvalueRefUnsafe<Const<DefaultedOrd>>,
        __rhs: LvalueRefUnsafe<Const<DefaultedOrd>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const DefaultedOrd);
        let __rhs = (__rhs.as_ptr() as *const DefaultedOrd);
        __return.write(libcc2rs::is_lt(
            (unsafe {
                let _arg0: *const DefaultedOrd = __lhs;
                operator_cmp_1(_arg0, __rhs)
            }),
        ));
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<DefaultedOrd>>,
        __rhs: LvalueRefUnsafe<Const<DefaultedOrd>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const DefaultedOrd);
        let __rhs = (__rhs.as_ptr() as *const DefaultedOrd);
        return libcc2rs::is_lt(
            (unsafe {
                let _arg0: *const DefaultedOrd = __lhs;
                operator_cmp_1(_arg0, __rhs)
            }),
        );
    }
    type GreaterResult = bool;
    unsafe fn greater(
        __return: *mut Self::GreaterResult,
        __lhs: LvalueRefUnsafe<Const<DefaultedOrd>>,
        __rhs: LvalueRefUnsafe<Const<DefaultedOrd>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const DefaultedOrd);
        let __rhs = (__rhs.as_ptr() as *const DefaultedOrd);
        __return.write(libcc2rs::is_gt(
            (unsafe {
                let _arg0: *const DefaultedOrd = __lhs;
                operator_cmp_1(_arg0, __rhs)
            }),
        ));
    }
    unsafe fn is_greater(
        __lhs: LvalueRefUnsafe<Const<DefaultedOrd>>,
        __rhs: LvalueRefUnsafe<Const<DefaultedOrd>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const DefaultedOrd);
        let __rhs = (__rhs.as_ptr() as *const DefaultedOrd);
        return libcc2rs::is_gt(
            (unsafe {
                let _arg0: *const DefaultedOrd = __lhs;
                operator_cmp_1(_arg0, __rhs)
            }),
        );
    }
    type LessEqualResult = bool;
    unsafe fn less_equal(
        __return: *mut Self::LessEqualResult,
        __lhs: LvalueRefUnsafe<Const<DefaultedOrd>>,
        __rhs: LvalueRefUnsafe<Const<DefaultedOrd>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const DefaultedOrd);
        let __rhs = (__rhs.as_ptr() as *const DefaultedOrd);
        __return.write(libcc2rs::is_lteq(
            (unsafe {
                let _arg0: *const DefaultedOrd = __lhs;
                operator_cmp_1(_arg0, __rhs)
            }),
        ));
    }
    unsafe fn is_less_equal(
        __lhs: LvalueRefUnsafe<Const<DefaultedOrd>>,
        __rhs: LvalueRefUnsafe<Const<DefaultedOrd>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const DefaultedOrd);
        let __rhs = (__rhs.as_ptr() as *const DefaultedOrd);
        return libcc2rs::is_lteq(
            (unsafe {
                let _arg0: *const DefaultedOrd = __lhs;
                operator_cmp_1(_arg0, __rhs)
            }),
        );
    }
    type GreaterEqualResult = bool;
    unsafe fn greater_equal(
        __return: *mut Self::GreaterEqualResult,
        __lhs: LvalueRefUnsafe<Const<DefaultedOrd>>,
        __rhs: LvalueRefUnsafe<Const<DefaultedOrd>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const DefaultedOrd);
        let __rhs = (__rhs.as_ptr() as *const DefaultedOrd);
        __return.write(libcc2rs::is_gteq(
            (unsafe {
                let _arg0: *const DefaultedOrd = __lhs;
                operator_cmp_1(_arg0, __rhs)
            }),
        ));
    }
    unsafe fn is_greater_equal(
        __lhs: LvalueRefUnsafe<Const<DefaultedOrd>>,
        __rhs: LvalueRefUnsafe<Const<DefaultedOrd>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const DefaultedOrd);
        let __rhs = (__rhs.as_ptr() as *const DefaultedOrd);
        return libcc2rs::is_gteq(
            (unsafe {
                let _arg0: *const DefaultedOrd = __lhs;
                operator_cmp_1(_arg0, __rhs)
            }),
        );
    }
}
impl ThreeWayComparableUnsafe for DefaultedOrd {
    type Category = libcc2rs::StrongOrdering;
    unsafe fn three_way(
        __lhs: LvalueRefUnsafe<Const<DefaultedOrd>>,
        __rhs: LvalueRefUnsafe<Const<DefaultedOrd>>,
    ) -> Self::Category {
        let __lhs = (__lhs.as_ptr() as *const DefaultedOrd);
        let __rhs = (__rhs.as_ptr() as *const DefaultedOrd);
        return (unsafe {
            let _arg0: *const DefaultedOrd = __lhs;
            operator_cmp_1(_arg0, __rhs)
        });
    }
}
pub unsafe fn operator_eq_3(x: *const Inline, y: *const Inline) -> bool {
    return (((*x).a) == ((*y).a));
}
pub unsafe fn operator_lt_4(x: *const Inline, y: *const Inline) -> bool {
    return (((*x).a) < ((*y).a));
}
pub unsafe fn operator_add_5(x: *const Inline, y: *const Inline) -> Inline {
    return Inline {
        a: (((*x).a) + ((*y).a)),
    };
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
pub struct Inline {
    pub a: i32,
}
impl Cpp17EqualityComparableUnsafe for Inline {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<Inline>>,
        __rhs: LvalueRefUnsafe<Const<Inline>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Inline);
        let __rhs = (__rhs.as_ptr() as *const Inline);
        __return.write(
            (unsafe {
                let _x: *const Inline = __lhs;
                operator_eq_3(_x, __rhs)
            }),
        );
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<Inline>>,
        __rhs: LvalueRefUnsafe<Const<Inline>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Inline);
        let __rhs = (__rhs.as_ptr() as *const Inline);
        return (unsafe {
            let _x: *const Inline = __lhs;
            operator_eq_3(_x, __rhs)
        });
    }
}
impl WeaklyEqualityComparableWithUnsafe for Inline {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<Inline>>,
        __rhs: LvalueRefUnsafe<Const<Inline>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Inline);
        let __rhs = (__rhs.as_ptr() as *const Inline);
        __return.write(
            !(unsafe {
                let _x: *const Inline = __lhs;
                operator_eq_3(_x, __rhs)
            }),
        );
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<Inline>>,
        __rhs: LvalueRefUnsafe<Const<Inline>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Inline);
        let __rhs = (__rhs.as_ptr() as *const Inline);
        return !(unsafe {
            let _x: *const Inline = __lhs;
            operator_eq_3(_x, __rhs)
        });
    }
}
impl LessThanComparableUnsafe for Inline {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<Inline>>,
        __rhs: LvalueRefUnsafe<Const<Inline>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Inline);
        let __rhs = (__rhs.as_ptr() as *const Inline);
        __return.write(
            (unsafe {
                let _x: *const Inline = __lhs;
                operator_lt_4(_x, __rhs)
            }),
        );
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<Inline>>,
        __rhs: LvalueRefUnsafe<Const<Inline>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Inline);
        let __rhs = (__rhs.as_ptr() as *const Inline);
        return (unsafe {
            let _x: *const Inline = __lhs;
            operator_lt_4(_x, __rhs)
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
pub struct OutOfLine {
    pub a: i32,
}
impl Cpp17EqualityComparableUnsafe for OutOfLine {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<OutOfLine>>,
        __rhs: LvalueRefUnsafe<Const<OutOfLine>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const OutOfLine);
        let __rhs = (__rhs.as_ptr() as *const OutOfLine);
        __return.write(
            (unsafe {
                let _x: *const OutOfLine = __lhs;
                operator_eq_6(_x, __rhs)
            }),
        );
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<OutOfLine>>,
        __rhs: LvalueRefUnsafe<Const<OutOfLine>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const OutOfLine);
        let __rhs = (__rhs.as_ptr() as *const OutOfLine);
        return (unsafe {
            let _x: *const OutOfLine = __lhs;
            operator_eq_6(_x, __rhs)
        });
    }
}
impl WeaklyEqualityComparableWithUnsafe for OutOfLine {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<OutOfLine>>,
        __rhs: LvalueRefUnsafe<Const<OutOfLine>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const OutOfLine);
        let __rhs = (__rhs.as_ptr() as *const OutOfLine);
        __return.write(
            (unsafe {
                let _x: *const OutOfLine = __lhs;
                operator_ne_7(_x, __rhs)
            }),
        );
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<OutOfLine>>,
        __rhs: LvalueRefUnsafe<Const<OutOfLine>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const OutOfLine);
        let __rhs = (__rhs.as_ptr() as *const OutOfLine);
        return (unsafe {
            let _x: *const OutOfLine = __lhs;
            operator_ne_7(_x, __rhs)
        });
    }
}
pub unsafe fn operator_eq_6(x: *const OutOfLine, y: *const OutOfLine) -> bool {
    return (((*x).a) == ((*y).a));
}
pub unsafe fn operator_ne_7(x: *const OutOfLine, y: *const OutOfLine) -> bool {
    return !(unsafe {
        let _x: *const OutOfLine = x;
        operator_eq_6(_x, y)
    });
}
pub unsafe fn operator_eq_8(x: *const Tmpl_int_, y: *const Tmpl_int_) -> bool {
    return (((*x).v) == ((*y).v));
}
pub unsafe fn operator_lt_9(x: *const Tmpl_int_, y: *const Tmpl_int_) -> bool {
    return (((*x).v) < ((*y).v));
}
pub unsafe fn operator_eq_10(x: *const Tmpl_int_, y: *const Tmpl_long_) -> bool {
    return (((*x).v as i64) == ((*y).v));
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
pub struct Tmpl_int_ {
    pub v: i32,
}
impl Cpp17EqualityComparableUnsafe for Tmpl_int_ {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<Tmpl_int_>>,
        __rhs: LvalueRefUnsafe<Const<Tmpl_int_>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Tmpl_int_);
        let __rhs = (__rhs.as_ptr() as *const Tmpl_int_);
        __return.write(
            (unsafe {
                let _x: *const Tmpl_int_ = __lhs;
                operator_eq_8(_x, __rhs)
            }),
        );
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<Tmpl_int_>>,
        __rhs: LvalueRefUnsafe<Const<Tmpl_int_>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Tmpl_int_);
        let __rhs = (__rhs.as_ptr() as *const Tmpl_int_);
        return (unsafe {
            let _x: *const Tmpl_int_ = __lhs;
            operator_eq_8(_x, __rhs)
        });
    }
}
impl WeaklyEqualityComparableWithUnsafe for Tmpl_int_ {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<Tmpl_int_>>,
        __rhs: LvalueRefUnsafe<Const<Tmpl_int_>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Tmpl_int_);
        let __rhs = (__rhs.as_ptr() as *const Tmpl_int_);
        __return.write(
            !(unsafe {
                let _x: *const Tmpl_int_ = __lhs;
                operator_eq_8(_x, __rhs)
            }),
        );
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<Tmpl_int_>>,
        __rhs: LvalueRefUnsafe<Const<Tmpl_int_>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Tmpl_int_);
        let __rhs = (__rhs.as_ptr() as *const Tmpl_int_);
        return !(unsafe {
            let _x: *const Tmpl_int_ = __lhs;
            operator_eq_8(_x, __rhs)
        });
    }
}
impl LessThanComparableUnsafe for Tmpl_int_ {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<Tmpl_int_>>,
        __rhs: LvalueRefUnsafe<Const<Tmpl_int_>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Tmpl_int_);
        let __rhs = (__rhs.as_ptr() as *const Tmpl_int_);
        __return.write(
            (unsafe {
                let _x: *const Tmpl_int_ = __lhs;
                operator_lt_9(_x, __rhs)
            }),
        );
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<Tmpl_int_>>,
        __rhs: LvalueRefUnsafe<Const<Tmpl_int_>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Tmpl_int_);
        let __rhs = (__rhs.as_ptr() as *const Tmpl_int_);
        return (unsafe {
            let _x: *const Tmpl_int_ = __lhs;
            operator_lt_9(_x, __rhs)
        });
    }
}
pub unsafe fn operator_eq_11(x: *const Tmpl_long_, y: *const Tmpl_long_) -> bool {
    return (((*x).v) == ((*y).v));
}
pub unsafe fn operator_lt_12(x: *const Tmpl_long_, y: *const Tmpl_long_) -> bool {
    return (((*x).v) < ((*y).v));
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
pub struct Tmpl_long_ {
    pub v: i64,
}
impl Cpp17EqualityComparableUnsafe for Tmpl_long_ {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<Tmpl_long_>>,
        __rhs: LvalueRefUnsafe<Const<Tmpl_long_>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Tmpl_long_);
        let __rhs = (__rhs.as_ptr() as *const Tmpl_long_);
        __return.write(
            (unsafe {
                let _x: *const Tmpl_long_ = __lhs;
                operator_eq_11(_x, __rhs)
            }),
        );
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<Tmpl_long_>>,
        __rhs: LvalueRefUnsafe<Const<Tmpl_long_>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Tmpl_long_);
        let __rhs = (__rhs.as_ptr() as *const Tmpl_long_);
        return (unsafe {
            let _x: *const Tmpl_long_ = __lhs;
            operator_eq_11(_x, __rhs)
        });
    }
}
impl WeaklyEqualityComparableWithUnsafe for Tmpl_long_ {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<Tmpl_long_>>,
        __rhs: LvalueRefUnsafe<Const<Tmpl_long_>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Tmpl_long_);
        let __rhs = (__rhs.as_ptr() as *const Tmpl_long_);
        __return.write(
            !(unsafe {
                let _x: *const Tmpl_long_ = __lhs;
                operator_eq_11(_x, __rhs)
            }),
        );
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<Tmpl_long_>>,
        __rhs: LvalueRefUnsafe<Const<Tmpl_long_>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Tmpl_long_);
        let __rhs = (__rhs.as_ptr() as *const Tmpl_long_);
        return !(unsafe {
            let _x: *const Tmpl_long_ = __lhs;
            operator_eq_11(_x, __rhs)
        });
    }
}
impl LessThanComparableUnsafe for Tmpl_long_ {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<Tmpl_long_>>,
        __rhs: LvalueRefUnsafe<Const<Tmpl_long_>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const Tmpl_long_);
        let __rhs = (__rhs.as_ptr() as *const Tmpl_long_);
        __return.write(
            (unsafe {
                let _x: *const Tmpl_long_ = __lhs;
                operator_lt_12(_x, __rhs)
            }),
        );
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<Tmpl_long_>>,
        __rhs: LvalueRefUnsafe<Const<Tmpl_long_>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const Tmpl_long_);
        let __rhs = (__rhs.as_ptr() as *const Tmpl_long_);
        return (unsafe {
            let _x: *const Tmpl_long_ = __lhs;
            operator_lt_12(_x, __rhs)
        });
    }
}
pub unsafe fn operator_eq_13(
    _a0: *const TmplDefaulted_int_,
    _a1: *const TmplDefaulted_int_,
) -> bool {
    return (((*_a0).v) == ((*_a1).v));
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
pub struct TmplDefaulted_int_ {
    pub v: i32,
}
impl Cpp17EqualityComparableUnsafe for TmplDefaulted_int_ {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<TmplDefaulted_int_>>,
        __rhs: LvalueRefUnsafe<Const<TmplDefaulted_int_>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const TmplDefaulted_int_);
        let __rhs = (__rhs.as_ptr() as *const TmplDefaulted_int_);
        __return.write(
            (unsafe {
                let _arg0: *const TmplDefaulted_int_ = __lhs;
                operator_eq_13(_arg0, __rhs)
            }),
        );
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<TmplDefaulted_int_>>,
        __rhs: LvalueRefUnsafe<Const<TmplDefaulted_int_>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const TmplDefaulted_int_);
        let __rhs = (__rhs.as_ptr() as *const TmplDefaulted_int_);
        return (unsafe {
            let _arg0: *const TmplDefaulted_int_ = __lhs;
            operator_eq_13(_arg0, __rhs)
        });
    }
}
impl WeaklyEqualityComparableWithUnsafe for TmplDefaulted_int_ {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<TmplDefaulted_int_>>,
        __rhs: LvalueRefUnsafe<Const<TmplDefaulted_int_>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const TmplDefaulted_int_);
        let __rhs = (__rhs.as_ptr() as *const TmplDefaulted_int_);
        __return.write(
            !(unsafe {
                let _arg0: *const TmplDefaulted_int_ = __lhs;
                operator_eq_13(_arg0, __rhs)
            }),
        );
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<TmplDefaulted_int_>>,
        __rhs: LvalueRefUnsafe<Const<TmplDefaulted_int_>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const TmplDefaulted_int_);
        let __rhs = (__rhs.as_ptr() as *const TmplDefaulted_int_);
        return !(unsafe {
            let _arg0: *const TmplDefaulted_int_ = __lhs;
            operator_eq_13(_arg0, __rhs)
        });
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut d1: Defaulted = Defaulted { a: 1, b: 2 };
    let mut d2: Defaulted = Defaulted { a: 1, b: 2 };
    let mut d3: Defaulted = Defaulted { a: 1, b: 3 };
    assert!(
        (unsafe {
            let _arg0: *const Defaulted = &d1;
            operator_eq_0(_arg0, &d2)
        })
    );
    assert!(
        !(unsafe {
            let _arg0: *const Defaulted = &d1;
            operator_eq_0(_arg0, &d3)
        })
    );
    assert!(
        !(unsafe {
            let _arg0: *const Defaulted = &d1;
            operator_eq_0(_arg0, &d3)
        })
    );
    let mut o1: DefaultedOrd = DefaultedOrd { a: 1 };
    let mut o2: DefaultedOrd = DefaultedOrd { a: 2 };
    assert!(libcc2rs::is_lt(
        (unsafe {
            let _arg0: *const DefaultedOrd = &o1;
            operator_cmp_1(_arg0, &o2)
        })
    ));
    assert!(libcc2rs::is_gt(
        (unsafe {
            let _arg0: *const DefaultedOrd = &o2;
            operator_cmp_1(_arg0, &o1)
        })
    ));
    assert!(
        (unsafe {
            let _arg0: *const DefaultedOrd = &o1;
            let _arg1: *const DefaultedOrd = &o1;
            operator_eq_2(_arg0, _arg1)
        })
    );
    assert!({
        let __a = libcc2rs::PartialOrdering::from(
            (unsafe {
                let _arg0: *const DefaultedOrd = &o1;
                operator_cmp_1(_arg0, &o2)
            }),
        );
        let __b = libcc2rs::PartialOrdering::from(libcc2rs::STRONG_ORDERING_LESS);
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    let mut i1: Inline = Inline { a: 1 };
    let mut i2: Inline = Inline { a: 2 };
    let mut i3: Inline = Inline { a: 1 };
    assert!(
        (unsafe {
            let _x: *const Inline = &i1;
            operator_eq_3(_x, &i3)
        })
    );
    assert!(
        !(unsafe {
            let _x: *const Inline = &i1;
            operator_eq_3(_x, &i2)
        })
    );
    assert!(
        (unsafe {
            let _x: *const Inline = &i1;
            operator_lt_4(_x, &i2)
        })
    );
    assert!(
        !(unsafe {
            let _x: *const Inline = &i2;
            operator_lt_4(_x, &i1)
        })
    );
    assert!(
        (unsafe {
            let mut _x: Inline = (unsafe {
                let _x: *const Inline = &i1;
                operator_add_5(_x, &i2)
            });
            let mut _y: Inline = Inline { a: 3 };
            operator_eq_3(&mut _x, &mut _y)
        })
    );
    let mut f1: OutOfLine = OutOfLine { a: 4 };
    let mut f2: OutOfLine = OutOfLine { a: 4 };
    let mut f3: OutOfLine = OutOfLine { a: 5 };
    assert!(
        (unsafe {
            let _x: *const OutOfLine = &f1;
            operator_eq_6(_x, &f2)
        })
    );
    assert!(
        (unsafe {
            let _x: *const OutOfLine = &f1;
            operator_ne_7(_x, &f3)
        })
    );
    assert!(
        !(unsafe {
            let _x: *const OutOfLine = &f1;
            operator_eq_6(_x, &f3)
        })
    );
    let mut t1: Tmpl_int_ = Tmpl_int_ { v: 1 };
    let mut t2: Tmpl_int_ = Tmpl_int_ { v: 2 };
    let mut t3: Tmpl_int_ = Tmpl_int_ { v: 1 };
    assert!(
        (unsafe {
            let _x: *const Tmpl_int_ = &t1;
            operator_eq_8(_x, &t3)
        })
    );
    assert!(
        !(unsafe {
            let _x: *const Tmpl_int_ = &t1;
            operator_eq_8(_x, &t2)
        })
    );
    assert!(
        (unsafe {
            let _x: *const Tmpl_int_ = &t1;
            operator_lt_9(_x, &t2)
        })
    );
    let mut u1: Tmpl_long_ = Tmpl_long_ { v: 1_i64 };
    let mut u2: Tmpl_long_ = Tmpl_long_ { v: 2_i64 };
    assert!(
        (unsafe {
            let _x: *const Tmpl_int_ = &t1;
            operator_eq_10(_x, &u1)
        })
    );
    assert!(
        !(unsafe {
            let _x: *const Tmpl_int_ = &t1;
            operator_eq_10(_x, &u2)
        })
    );
    let mut v1: TmplDefaulted_int_ = TmplDefaulted_int_ { v: 7 };
    let mut v2: TmplDefaulted_int_ = TmplDefaulted_int_ { v: 7 };
    let mut v3: TmplDefaulted_int_ = TmplDefaulted_int_ { v: 8 };
    assert!(
        (unsafe {
            let _arg0: *const TmplDefaulted_int_ = &v1;
            operator_eq_13(_arg0, &v2)
        })
    );
    assert!(
        !(unsafe {
            let _arg0: *const TmplDefaulted_int_ = &v1;
            operator_eq_13(_arg0, &v3)
        })
    );
    assert!(
        !(unsafe {
            let _arg0: *const TmplDefaulted_int_ = &v1;
            operator_eq_13(_arg0, &v3)
        })
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
