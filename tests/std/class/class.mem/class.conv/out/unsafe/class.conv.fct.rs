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
#[conversion_function(to_i64, LvalueRefUnsafe<p2_non_const_conversion_function_Gauge >, i64 )]
pub struct p2_non_const_conversion_function_Gauge {
    pub value: i64,
}
impl p2_non_const_conversion_function_Gauge {
    pub unsafe fn to_i64(this: *mut Self) -> i64 {
        return (*(*this).value.prefix_inc());
    }
}
pub unsafe fn test_0() {
    let mut gauge: p2_non_const_conversion_function_Gauge =
        p2_non_const_conversion_function_Gauge { value: 20_i64 };
    let mut converted: i64 =
        (unsafe { p2_non_const_conversion_function_Gauge::to_i64(&raw mut gauge) });
    assert!(((converted) == (21_i64)));
    assert!(((gauge.value) == (21_i64)));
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
#[conversion_function(to_i32, LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio >>, i32 )]
pub struct p2_implicit_conversion_function_Ratio {
    pub numerator: i32,
    pub denominator: i32,
}
impl p2_implicit_conversion_function_Ratio {
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (((*this).numerator) / ((*this).denominator));
    }
}
impl Cpp17EqualityComparableUnsafe for p2_implicit_conversion_function_Ratio {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
        __rhs: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p2_implicit_conversion_function_Ratio);
        let __rhs = (__rhs.as_ptr() as *const p2_implicit_conversion_function_Ratio);
        __return.write(
            ((unsafe { p2_implicit_conversion_function_Ratio::to_i32(&raw const (*__lhs)) })
                == (unsafe { p2_implicit_conversion_function_Ratio::to_i32(&raw const (*__rhs)) })),
        );
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
        __rhs: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p2_implicit_conversion_function_Ratio);
        let __rhs = (__rhs.as_ptr() as *const p2_implicit_conversion_function_Ratio);
        return ((unsafe { p2_implicit_conversion_function_Ratio::to_i32(&raw const (*__lhs)) })
            == (unsafe { p2_implicit_conversion_function_Ratio::to_i32(&raw const (*__rhs)) }));
    }
}
impl WeaklyEqualityComparableWithUnsafe for p2_implicit_conversion_function_Ratio {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
        __rhs: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p2_implicit_conversion_function_Ratio);
        let __rhs = (__rhs.as_ptr() as *const p2_implicit_conversion_function_Ratio);
        __return.write(
            ((unsafe { p2_implicit_conversion_function_Ratio::to_i32(&raw const (*__lhs)) })
                != (unsafe { p2_implicit_conversion_function_Ratio::to_i32(&raw const (*__rhs)) })),
        );
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
        __rhs: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p2_implicit_conversion_function_Ratio);
        let __rhs = (__rhs.as_ptr() as *const p2_implicit_conversion_function_Ratio);
        return ((unsafe { p2_implicit_conversion_function_Ratio::to_i32(&raw const (*__lhs)) })
            != (unsafe { p2_implicit_conversion_function_Ratio::to_i32(&raw const (*__rhs)) }));
    }
}
impl LessThanComparableUnsafe for p2_implicit_conversion_function_Ratio {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
        __rhs: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p2_implicit_conversion_function_Ratio);
        let __rhs = (__rhs.as_ptr() as *const p2_implicit_conversion_function_Ratio);
        __return.write(
            ((unsafe { p2_implicit_conversion_function_Ratio::to_i32(&raw const (*__lhs)) })
                < (unsafe { p2_implicit_conversion_function_Ratio::to_i32(&raw const (*__rhs)) })),
        );
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
        __rhs: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p2_implicit_conversion_function_Ratio);
        let __rhs = (__rhs.as_ptr() as *const p2_implicit_conversion_function_Ratio);
        return ((unsafe { p2_implicit_conversion_function_Ratio::to_i32(&raw const (*__lhs)) })
            < (unsafe { p2_implicit_conversion_function_Ratio::to_i32(&raw const (*__rhs)) }));
    }
}
impl PartiallyOrderedWithUnsafe for p2_implicit_conversion_function_Ratio {
    type LessResult = bool;
    unsafe fn less(
        __return: *mut Self::LessResult,
        __lhs: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
        __rhs: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p2_implicit_conversion_function_Ratio);
        let __rhs = (__rhs.as_ptr() as *const p2_implicit_conversion_function_Ratio);
        __return.write(
            ((unsafe { p2_implicit_conversion_function_Ratio::to_i32(&raw const (*__lhs)) })
                < (unsafe { p2_implicit_conversion_function_Ratio::to_i32(&raw const (*__rhs)) })),
        );
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
        __rhs: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p2_implicit_conversion_function_Ratio);
        let __rhs = (__rhs.as_ptr() as *const p2_implicit_conversion_function_Ratio);
        return ((unsafe { p2_implicit_conversion_function_Ratio::to_i32(&raw const (*__lhs)) })
            < (unsafe { p2_implicit_conversion_function_Ratio::to_i32(&raw const (*__rhs)) }));
    }
    type GreaterResult = bool;
    unsafe fn greater(
        __return: *mut Self::GreaterResult,
        __lhs: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
        __rhs: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p2_implicit_conversion_function_Ratio);
        let __rhs = (__rhs.as_ptr() as *const p2_implicit_conversion_function_Ratio);
        __return.write(
            ((unsafe { p2_implicit_conversion_function_Ratio::to_i32(&raw const (*__lhs)) })
                > (unsafe { p2_implicit_conversion_function_Ratio::to_i32(&raw const (*__rhs)) })),
        );
    }
    unsafe fn is_greater(
        __lhs: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
        __rhs: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p2_implicit_conversion_function_Ratio);
        let __rhs = (__rhs.as_ptr() as *const p2_implicit_conversion_function_Ratio);
        return ((unsafe { p2_implicit_conversion_function_Ratio::to_i32(&raw const (*__lhs)) })
            > (unsafe { p2_implicit_conversion_function_Ratio::to_i32(&raw const (*__rhs)) }));
    }
    type LessEqualResult = bool;
    unsafe fn less_equal(
        __return: *mut Self::LessEqualResult,
        __lhs: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
        __rhs: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p2_implicit_conversion_function_Ratio);
        let __rhs = (__rhs.as_ptr() as *const p2_implicit_conversion_function_Ratio);
        __return.write(
            ((unsafe { p2_implicit_conversion_function_Ratio::to_i32(&raw const (*__lhs)) })
                <= (unsafe { p2_implicit_conversion_function_Ratio::to_i32(&raw const (*__rhs)) })),
        );
    }
    unsafe fn is_less_equal(
        __lhs: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
        __rhs: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p2_implicit_conversion_function_Ratio);
        let __rhs = (__rhs.as_ptr() as *const p2_implicit_conversion_function_Ratio);
        return ((unsafe { p2_implicit_conversion_function_Ratio::to_i32(&raw const (*__lhs)) })
            <= (unsafe { p2_implicit_conversion_function_Ratio::to_i32(&raw const (*__rhs)) }));
    }
    type GreaterEqualResult = bool;
    unsafe fn greater_equal(
        __return: *mut Self::GreaterEqualResult,
        __lhs: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
        __rhs: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const p2_implicit_conversion_function_Ratio);
        let __rhs = (__rhs.as_ptr() as *const p2_implicit_conversion_function_Ratio);
        __return.write(
            ((unsafe { p2_implicit_conversion_function_Ratio::to_i32(&raw const (*__lhs)) })
                >= (unsafe { p2_implicit_conversion_function_Ratio::to_i32(&raw const (*__rhs)) })),
        );
    }
    unsafe fn is_greater_equal(
        __lhs: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
        __rhs: LvalueRefUnsafe<Const<p2_implicit_conversion_function_Ratio>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const p2_implicit_conversion_function_Ratio);
        let __rhs = (__rhs.as_ptr() as *const p2_implicit_conversion_function_Ratio);
        return ((unsafe { p2_implicit_conversion_function_Ratio::to_i32(&raw const (*__lhs)) })
            >= (unsafe { p2_implicit_conversion_function_Ratio::to_i32(&raw const (*__rhs)) }));
    }
}
pub unsafe fn test_1() {
    let mut ratio: p2_implicit_conversion_function_Ratio = p2_implicit_conversion_function_Ratio {
        numerator: 9,
        denominator: 3,
    };
    let mut value: i32 =
        (unsafe { p2_implicit_conversion_function_Ratio::to_i32(&raw const ratio) });
    assert!(((value) == (3)));
    let mut source: (
        p2_implicit_conversion_function_Ratio,
        p2_implicit_conversion_function_Ratio,
    ) = (
        (p2_implicit_conversion_function_Ratio {
            numerator: 8,
            denominator: 2,
        }),
        (p2_implicit_conversion_function_Ratio {
            numerator: 6,
            denominator: 3,
        }),
    );
    let mut converted: (i32, i64) = {
        object_unsafe!(__first, i32, |__this| ConstructibleFromUnsafe::construct(
            __this,
            (LvalueRefUnsafe::<
                Const<p2_implicit_conversion_function_Ratio>,
            >::bind(&raw const source.0),)
        ));
        object_unsafe!(__second, i64, |__this| ConstructibleFromUnsafe::construct(
            __this,
            (LvalueRefUnsafe::<
                Const<p2_implicit_conversion_function_Ratio>,
            >::bind(&raw const source.1),)
        ));
        (
            move_constructed_unsafe(&raw mut __first),
            move_constructed_unsafe(&raw mut __second),
        )
    };
    assert!(((converted.0) == (4)) && ((converted.1) == (2_i64)));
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
#[conversion_function(to_bool, LvalueRefUnsafe<Const<p2_explicit_conversion_function_Flag >>, bool , explicit)]
pub struct p2_explicit_conversion_function_Flag {
    pub value: i32,
}
impl p2_explicit_conversion_function_Flag {
    pub unsafe fn to_bool(this: *const Self) -> bool {
        return (((*this).value) != (0));
    }
}
pub unsafe fn test_2() {
    let mut on: p2_explicit_conversion_function_Flag =
        p2_explicit_conversion_function_Flag { value: 1 };
    let mut off: p2_explicit_conversion_function_Flag =
        p2_explicit_conversion_function_Flag { value: 0 };
    assert!((unsafe { p2_explicit_conversion_function_Flag::to_bool(&raw const on,) }));
    assert!(!(unsafe { p2_explicit_conversion_function_Flag::to_bool(&raw const off,) }));
    let mut cast: bool = (unsafe { p2_explicit_conversion_function_Flag::to_bool(&raw const on) });
    assert!(cast);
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
pub struct p1_conversion_function_to_reference_Holder {
    pub value: i32,
}
impl p1_conversion_function_to_reference_Holder {
    pub unsafe fn to_pmuti32(this: *mut Self) -> *mut i32 {
        return &mut (*this).value;
    }
}
pub unsafe fn test_3() {
    let mut holder: p1_conversion_function_to_reference_Holder =
        p1_conversion_function_to_reference_Holder { value: 1 };
    let ref_: *mut i32 =
        (unsafe { p1_conversion_function_to_reference_Holder::to_pmuti32(&raw mut holder) });
    (*ref_) = 5;
    assert!(((holder.value) == (5)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    (unsafe { test_0() });
    (unsafe { test_1() });
    (unsafe { test_2() });
    (unsafe { test_3() });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
