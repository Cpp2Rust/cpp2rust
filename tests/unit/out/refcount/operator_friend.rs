extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn operator_eq_0(_a0: Ptr<Defaulted>, _a1: Ptr<Defaulted>) -> bool {
    return ({ _a0.with(|__s| __s.a) } == { _a1.with(|__s| __s.a) })
        && ({ _a0.with(|__s| __s.b) } == { _a1.with(|__s| __s.b) });
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(8)]
pub struct Defaulted {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
}
impl Cpp17EqualityComparable for Defaulted {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<Defaulted>>,
        __rhs: LvalueRef<Const<Defaulted>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ operator_eq_0((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_equal(__lhs: LvalueRef<Const<Defaulted>>, __rhs: LvalueRef<Const<Defaulted>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ operator_eq_0((__lhs).clone(), (__rhs).clone()) });
    }
}
impl WeaklyEqualityComparableWith for Defaulted {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<Defaulted>>,
        __rhs: LvalueRef<Const<Defaulted>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(!({ operator_eq_0((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_not_equal(
        __lhs: LvalueRef<Const<Defaulted>>,
        __rhs: LvalueRef<Const<Defaulted>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return !({ operator_eq_0((__lhs).clone(), (__rhs).clone()) });
    }
}
pub fn operator_cmp_1(_a0: Ptr<DefaultedOrd>, _a1: Ptr<DefaultedOrd>) -> libcc2rs::StrongOrdering {
    {
        let cmp: Value<libcc2rs::StrongOrdering> =
            Rc::new(RefCell::new(libcc2rs::StrongOrdering::from(
                std::cmp::Ord::cmp(&(_a0.with(|__s| __s.a)), &(_a1.with(|__s| __s.a))),
            )));
        if !(libcc2rs::is_eq(({ (*cmp.borrow()) }))) {
            return (*cmp.borrow_mut());
        }
    }
    return (*libcc2rs::strong_ordering_equal().upgrade().deref());
}
pub fn operator_eq_2(_a0: Ptr<DefaultedOrd>, _a1: Ptr<DefaultedOrd>) -> bool {
    return ({ _a0.with(|__s| __s.a) } == { _a1.with(|__s| __s.a) });
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct DefaultedOrd {
    #[offset(0)]
    pub a: i32,
}
impl Cpp17EqualityComparable for DefaultedOrd {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<DefaultedOrd>>,
        __rhs: LvalueRef<Const<DefaultedOrd>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ operator_eq_2((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_equal(
        __lhs: LvalueRef<Const<DefaultedOrd>>,
        __rhs: LvalueRef<Const<DefaultedOrd>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ operator_eq_2((__lhs).clone(), (__rhs).clone()) });
    }
}
impl WeaklyEqualityComparableWith for DefaultedOrd {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<DefaultedOrd>>,
        __rhs: LvalueRef<Const<DefaultedOrd>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(!({ operator_eq_2((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_not_equal(
        __lhs: LvalueRef<Const<DefaultedOrd>>,
        __rhs: LvalueRef<Const<DefaultedOrd>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return !({ operator_eq_2((__lhs).clone(), (__rhs).clone()) });
    }
}
impl LessThanComparable for DefaultedOrd {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<DefaultedOrd>>,
        __rhs: LvalueRef<Const<DefaultedOrd>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({ operator_cmp_1((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_less(
        __lhs: LvalueRef<Const<DefaultedOrd>>,
        __rhs: LvalueRef<Const<DefaultedOrd>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(({ operator_cmp_1((__lhs).clone(), (__rhs).clone()) }));
    }
}
impl PartiallyOrderedWith for DefaultedOrd {
    type LessResult = bool;
    fn less(
        __return: Ptr<Self::LessResult>,
        __lhs: LvalueRef<Const<DefaultedOrd>>,
        __rhs: LvalueRef<Const<DefaultedOrd>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({ operator_cmp_1((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_less(
        __lhs: LvalueRef<Const<DefaultedOrd>>,
        __rhs: LvalueRef<Const<DefaultedOrd>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(({ operator_cmp_1((__lhs).clone(), (__rhs).clone()) }));
    }
    type GreaterResult = bool;
    fn greater(
        __return: Ptr<Self::GreaterResult>,
        __lhs: LvalueRef<Const<DefaultedOrd>>,
        __rhs: LvalueRef<Const<DefaultedOrd>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gt(
            ({ operator_cmp_1((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_greater(
        __lhs: LvalueRef<Const<DefaultedOrd>>,
        __rhs: LvalueRef<Const<DefaultedOrd>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gt(({ operator_cmp_1((__lhs).clone(), (__rhs).clone()) }));
    }
    type LessEqualResult = bool;
    fn less_equal(
        __return: Ptr<Self::LessEqualResult>,
        __lhs: LvalueRef<Const<DefaultedOrd>>,
        __rhs: LvalueRef<Const<DefaultedOrd>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lteq(
            ({ operator_cmp_1((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_less_equal(
        __lhs: LvalueRef<Const<DefaultedOrd>>,
        __rhs: LvalueRef<Const<DefaultedOrd>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lteq(({ operator_cmp_1((__lhs).clone(), (__rhs).clone()) }));
    }
    type GreaterEqualResult = bool;
    fn greater_equal(
        __return: Ptr<Self::GreaterEqualResult>,
        __lhs: LvalueRef<Const<DefaultedOrd>>,
        __rhs: LvalueRef<Const<DefaultedOrd>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gteq(
            ({ operator_cmp_1((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_greater_equal(
        __lhs: LvalueRef<Const<DefaultedOrd>>,
        __rhs: LvalueRef<Const<DefaultedOrd>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gteq(({ operator_cmp_1((__lhs).clone(), (__rhs).clone()) }));
    }
}
impl ThreeWayComparable for DefaultedOrd {
    type Category = libcc2rs::StrongOrdering;
    fn three_way(
        __lhs: LvalueRef<Const<DefaultedOrd>>,
        __rhs: LvalueRef<Const<DefaultedOrd>>,
    ) -> Self::Category {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ operator_cmp_1((__lhs).clone(), (__rhs).clone()) });
    }
}
pub fn operator_eq_3(x: Ptr<Inline>, y: Ptr<Inline>) -> bool {
    return ({ x.with(|__s| __s.a) } == { y.with(|__s| __s.a) });
}
pub fn operator_lt_4(x: Ptr<Inline>, y: Ptr<Inline>) -> bool {
    return ({ x.with(|__s| __s.a) } < { y.with(|__s| __s.a) });
}
pub fn operator_add_5(x: Ptr<Inline>, y: Ptr<Inline>) -> Inline {
    return Inline {
        a: ({ x.with(|__s| __s.a) } + { y.with(|__s| __s.a) }),
    };
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct Inline {
    #[offset(0)]
    pub a: i32,
}
impl Cpp17EqualityComparable for Inline {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<Inline>>,
        __rhs: LvalueRef<Const<Inline>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ operator_eq_3((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_equal(__lhs: LvalueRef<Const<Inline>>, __rhs: LvalueRef<Const<Inline>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ operator_eq_3((__lhs).clone(), (__rhs).clone()) });
    }
}
impl WeaklyEqualityComparableWith for Inline {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<Inline>>,
        __rhs: LvalueRef<Const<Inline>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(!({ operator_eq_3((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_not_equal(__lhs: LvalueRef<Const<Inline>>, __rhs: LvalueRef<Const<Inline>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return !({ operator_eq_3((__lhs).clone(), (__rhs).clone()) });
    }
}
impl LessThanComparable for Inline {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<Inline>>,
        __rhs: LvalueRef<Const<Inline>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ operator_lt_4((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_less(__lhs: LvalueRef<Const<Inline>>, __rhs: LvalueRef<Const<Inline>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ operator_lt_4((__lhs).clone(), (__rhs).clone()) });
    }
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct OutOfLine {
    #[offset(0)]
    pub a: i32,
}
impl Cpp17EqualityComparable for OutOfLine {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<OutOfLine>>,
        __rhs: LvalueRef<Const<OutOfLine>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ operator_eq_6((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_equal(__lhs: LvalueRef<Const<OutOfLine>>, __rhs: LvalueRef<Const<OutOfLine>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ operator_eq_6((__lhs).clone(), (__rhs).clone()) });
    }
}
impl WeaklyEqualityComparableWith for OutOfLine {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<OutOfLine>>,
        __rhs: LvalueRef<Const<OutOfLine>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ operator_ne_7((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_not_equal(
        __lhs: LvalueRef<Const<OutOfLine>>,
        __rhs: LvalueRef<Const<OutOfLine>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ operator_ne_7((__lhs).clone(), (__rhs).clone()) });
    }
}
pub fn operator_eq_6(x: Ptr<OutOfLine>, y: Ptr<OutOfLine>) -> bool {
    return ({ x.with(|__s| __s.a) } == { y.with(|__s| __s.a) });
}
pub fn operator_ne_7(x: Ptr<OutOfLine>, y: Ptr<OutOfLine>) -> bool {
    return !({ operator_eq_6((x).clone(), (y).clone()) });
}
pub fn operator_eq_8(x: Ptr<Tmpl_int_>, y: Ptr<Tmpl_int_>) -> bool {
    return ({ x.with(|__s| __s.v) } == { y.with(|__s| __s.v) });
}
pub fn operator_lt_9(x: Ptr<Tmpl_int_>, y: Ptr<Tmpl_int_>) -> bool {
    return ({ x.with(|__s| __s.v) } < { y.with(|__s| __s.v) });
}
pub fn operator_eq_10(x: Ptr<Tmpl_int_>, y: Ptr<Tmpl_long_>) -> bool {
    return ({ (x.with(|__s| __s.v) as i64) } == { y.with(|__s| __s.v) });
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct Tmpl_int_ {
    #[offset(0)]
    pub v: i32,
}
impl Cpp17EqualityComparable for Tmpl_int_ {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<Tmpl_int_>>,
        __rhs: LvalueRef<Const<Tmpl_int_>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ operator_eq_8((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_equal(__lhs: LvalueRef<Const<Tmpl_int_>>, __rhs: LvalueRef<Const<Tmpl_int_>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ operator_eq_8((__lhs).clone(), (__rhs).clone()) });
    }
}
impl WeaklyEqualityComparableWith for Tmpl_int_ {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<Tmpl_int_>>,
        __rhs: LvalueRef<Const<Tmpl_int_>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(!({ operator_eq_8((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_not_equal(
        __lhs: LvalueRef<Const<Tmpl_int_>>,
        __rhs: LvalueRef<Const<Tmpl_int_>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return !({ operator_eq_8((__lhs).clone(), (__rhs).clone()) });
    }
}
impl LessThanComparable for Tmpl_int_ {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<Tmpl_int_>>,
        __rhs: LvalueRef<Const<Tmpl_int_>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ operator_lt_9((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_less(__lhs: LvalueRef<Const<Tmpl_int_>>, __rhs: LvalueRef<Const<Tmpl_int_>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ operator_lt_9((__lhs).clone(), (__rhs).clone()) });
    }
}
pub fn operator_eq_11(x: Ptr<Tmpl_long_>, y: Ptr<Tmpl_long_>) -> bool {
    return ({ x.with(|__s| __s.v) } == { y.with(|__s| __s.v) });
}
pub fn operator_lt_12(x: Ptr<Tmpl_long_>, y: Ptr<Tmpl_long_>) -> bool {
    return ({ x.with(|__s| __s.v) } < { y.with(|__s| __s.v) });
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(8)]
pub struct Tmpl_long_ {
    #[offset(0)]
    pub v: i64,
}
impl Cpp17EqualityComparable for Tmpl_long_ {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<Tmpl_long_>>,
        __rhs: LvalueRef<Const<Tmpl_long_>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ operator_eq_11((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_equal(__lhs: LvalueRef<Const<Tmpl_long_>>, __rhs: LvalueRef<Const<Tmpl_long_>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ operator_eq_11((__lhs).clone(), (__rhs).clone()) });
    }
}
impl WeaklyEqualityComparableWith for Tmpl_long_ {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<Tmpl_long_>>,
        __rhs: LvalueRef<Const<Tmpl_long_>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(!({ operator_eq_11((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_not_equal(
        __lhs: LvalueRef<Const<Tmpl_long_>>,
        __rhs: LvalueRef<Const<Tmpl_long_>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return !({ operator_eq_11((__lhs).clone(), (__rhs).clone()) });
    }
}
impl LessThanComparable for Tmpl_long_ {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<Tmpl_long_>>,
        __rhs: LvalueRef<Const<Tmpl_long_>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ operator_lt_12((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_less(__lhs: LvalueRef<Const<Tmpl_long_>>, __rhs: LvalueRef<Const<Tmpl_long_>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ operator_lt_12((__lhs).clone(), (__rhs).clone()) });
    }
}
pub fn operator_eq_13(_a0: Ptr<TmplDefaulted_int_>, _a1: Ptr<TmplDefaulted_int_>) -> bool {
    return ({ _a0.with(|__s| __s.v) } == { _a1.with(|__s| __s.v) });
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct TmplDefaulted_int_ {
    #[offset(0)]
    pub v: i32,
}
impl Cpp17EqualityComparable for TmplDefaulted_int_ {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<TmplDefaulted_int_>>,
        __rhs: LvalueRef<Const<TmplDefaulted_int_>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ operator_eq_13((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_equal(
        __lhs: LvalueRef<Const<TmplDefaulted_int_>>,
        __rhs: LvalueRef<Const<TmplDefaulted_int_>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ operator_eq_13((__lhs).clone(), (__rhs).clone()) });
    }
}
impl WeaklyEqualityComparableWith for TmplDefaulted_int_ {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<TmplDefaulted_int_>>,
        __rhs: LvalueRef<Const<TmplDefaulted_int_>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(!({ operator_eq_13((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_not_equal(
        __lhs: LvalueRef<Const<TmplDefaulted_int_>>,
        __rhs: LvalueRef<Const<TmplDefaulted_int_>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return !({ operator_eq_13((__lhs).clone(), (__rhs).clone()) });
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let d1: Value<Defaulted> = Rc::new(RefCell::new(Defaulted { a: 1, b: 2 }));
    let d2: Value<Defaulted> = Rc::new(RefCell::new(Defaulted { a: 1, b: 2 }));
    let d3: Value<Defaulted> = Rc::new(RefCell::new(Defaulted { a: 1, b: 3 }));
    assert!(({ operator_eq_0(d1.as_pointer(), d2.as_pointer(),) }));
    assert!(!({ operator_eq_0(d1.as_pointer(), d3.as_pointer(),) }));
    assert!(!({ operator_eq_0(d1.as_pointer(), d3.as_pointer(),) }));
    let o1: Value<DefaultedOrd> = Rc::new(RefCell::new(DefaultedOrd { a: 1 }));
    let o2: Value<DefaultedOrd> = Rc::new(RefCell::new(DefaultedOrd { a: 2 }));
    assert!(libcc2rs::is_lt(
        ({ operator_cmp_1(o1.as_pointer(), o2.as_pointer(),) })
    ));
    assert!(libcc2rs::is_gt(
        ({ operator_cmp_1(o2.as_pointer(), o1.as_pointer(),) })
    ));
    assert!(({ operator_eq_2(o1.as_pointer(), o1.as_pointer(),) }));
    assert!({
        let __a =
            libcc2rs::PartialOrdering::from(({ operator_cmp_1(o1.as_pointer(), o2.as_pointer()) }));
        let __b = libcc2rs::PartialOrdering::from(
            ({ (*libcc2rs::strong_ordering_less().upgrade().deref()) }),
        );
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    let i1: Value<Inline> = Rc::new(RefCell::new(Inline { a: 1 }));
    let i2: Value<Inline> = Rc::new(RefCell::new(Inline { a: 2 }));
    let i3: Value<Inline> = Rc::new(RefCell::new(Inline { a: 1 }));
    assert!(({ operator_eq_3(i1.as_pointer(), i3.as_pointer(),) }));
    assert!(!({ operator_eq_3(i1.as_pointer(), i2.as_pointer(),) }));
    assert!(({ operator_lt_4(i1.as_pointer(), i2.as_pointer(),) }));
    assert!(!({ operator_lt_4(i2.as_pointer(), i1.as_pointer(),) }));
    assert!(
        ({
            let _x: Value<Inline> = Rc::new(RefCell::new(
                ({ operator_add_5(i1.as_pointer(), i2.as_pointer()) }),
            ));
            let _y: Value<Inline> = Rc::new(RefCell::new(Inline { a: 3 }));
            operator_eq_3(_x.as_pointer(), _y.as_pointer())
        })
    );
    let f1: Value<OutOfLine> = Rc::new(RefCell::new(OutOfLine { a: 4 }));
    let f2: Value<OutOfLine> = Rc::new(RefCell::new(OutOfLine { a: 4 }));
    let f3: Value<OutOfLine> = Rc::new(RefCell::new(OutOfLine { a: 5 }));
    assert!(({ operator_eq_6(f1.as_pointer(), f2.as_pointer(),) }));
    assert!(({ operator_ne_7(f1.as_pointer(), f3.as_pointer(),) }));
    assert!(!({ operator_eq_6(f1.as_pointer(), f3.as_pointer(),) }));
    let t1: Value<Tmpl_int_> = Rc::new(RefCell::new(Tmpl_int_ { v: 1 }));
    let t2: Value<Tmpl_int_> = Rc::new(RefCell::new(Tmpl_int_ { v: 2 }));
    let t3: Value<Tmpl_int_> = Rc::new(RefCell::new(Tmpl_int_ { v: 1 }));
    assert!(({ operator_eq_8(t1.as_pointer(), t3.as_pointer(),) }));
    assert!(!({ operator_eq_8(t1.as_pointer(), t2.as_pointer(),) }));
    assert!(({ operator_lt_9(t1.as_pointer(), t2.as_pointer(),) }));
    let u1: Value<Tmpl_long_> = Rc::new(RefCell::new(Tmpl_long_ { v: 1_i64 }));
    let u2: Value<Tmpl_long_> = Rc::new(RefCell::new(Tmpl_long_ { v: 2_i64 }));
    assert!(({ operator_eq_10(t1.as_pointer(), u1.as_pointer(),) }));
    assert!(!({ operator_eq_10(t1.as_pointer(), u2.as_pointer(),) }));
    let v1: Value<TmplDefaulted_int_> = Rc::new(RefCell::new(TmplDefaulted_int_ { v: 7 }));
    let v2: Value<TmplDefaulted_int_> = Rc::new(RefCell::new(TmplDefaulted_int_ { v: 7 }));
    let v3: Value<TmplDefaulted_int_> = Rc::new(RefCell::new(TmplDefaulted_int_ { v: 8 }));
    assert!(({ operator_eq_13(v1.as_pointer(), v2.as_pointer(),) }));
    assert!(!({ operator_eq_13(v1.as_pointer(), v3.as_pointer(),) }));
    assert!(!({ operator_eq_13(v1.as_pointer(), v3.as_pointer(),) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
