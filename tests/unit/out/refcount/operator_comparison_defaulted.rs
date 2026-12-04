extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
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
pub struct Eq {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
}
impl Eq {
    pub fn operator_eq(this: Ptr<Self>, _a0: Ptr<Eq>) -> bool {
        return ({ this.with(|__s| __s.a) } == { _a0.with(|__s| __s.a) })
            && ({ this.with(|__s| __s.b) } == { _a0.with(|__s| __s.b) });
    }
}
impl Cpp17EqualityComparable for Eq {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<Eq>>,
        __rhs: LvalueRef<Const<Eq>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ Eq::operator_eq((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_equal(__lhs: LvalueRef<Const<Eq>>, __rhs: LvalueRef<Const<Eq>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ Eq::operator_eq((__lhs).clone(), (__rhs).clone()) });
    }
}
impl WeaklyEqualityComparableWith for Eq {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<Eq>>,
        __rhs: LvalueRef<Const<Eq>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(!({ Eq::operator_eq((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_not_equal(__lhs: LvalueRef<Const<Eq>>, __rhs: LvalueRef<Const<Eq>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return !({ Eq::operator_eq((__lhs).clone(), (__rhs).clone()) });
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
#[byte_size(8)]
pub struct Cmp {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
}
impl Cmp {
    pub fn operator_cmp(this: Ptr<Self>, _a0: Ptr<Cmp>) -> libcc2rs::StrongOrdering {
        {
            let cmp: Value<libcc2rs::StrongOrdering> =
                Rc::new(RefCell::new(libcc2rs::StrongOrdering::from(
                    std::cmp::Ord::cmp(&(this.with(|__s| __s.a)), &(_a0.with(|__s| __s.a))),
                )));
            if !(libcc2rs::is_eq(({ (*cmp.borrow()) }))) {
                return (*cmp.borrow_mut());
            }
        }
        {
            let cmp: Value<libcc2rs::StrongOrdering> =
                Rc::new(RefCell::new(libcc2rs::StrongOrdering::from(
                    std::cmp::Ord::cmp(&(this.with(|__s| __s.b)), &(_a0.with(|__s| __s.b))),
                )));
            if !(libcc2rs::is_eq(({ (*cmp.borrow()) }))) {
                return (*cmp.borrow_mut());
            }
        }
        return (*libcc2rs::strong_ordering_equal().upgrade().deref());
    }
    pub fn operator_eq(this: Ptr<Self>, _a0: Ptr<Cmp>) -> bool {
        return ({ this.with(|__s| __s.a) } == { _a0.with(|__s| __s.a) })
            && ({ this.with(|__s| __s.b) } == { _a0.with(|__s| __s.b) });
    }
}
impl Cpp17EqualityComparable for Cmp {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<Cmp>>,
        __rhs: LvalueRef<Const<Cmp>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ Cmp::operator_eq((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_equal(__lhs: LvalueRef<Const<Cmp>>, __rhs: LvalueRef<Const<Cmp>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ Cmp::operator_eq((__lhs).clone(), (__rhs).clone()) });
    }
}
impl WeaklyEqualityComparableWith for Cmp {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<Cmp>>,
        __rhs: LvalueRef<Const<Cmp>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(!({ Cmp::operator_eq((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_not_equal(__lhs: LvalueRef<Const<Cmp>>, __rhs: LvalueRef<Const<Cmp>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return !({ Cmp::operator_eq((__lhs).clone(), (__rhs).clone()) });
    }
}
impl LessThanComparable for Cmp {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<Cmp>>,
        __rhs: LvalueRef<Const<Cmp>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({ Cmp::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_less(__lhs: LvalueRef<Const<Cmp>>, __rhs: LvalueRef<Const<Cmp>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(({ Cmp::operator_cmp((__lhs).clone(), (__rhs).clone()) }));
    }
}
impl PartiallyOrderedWith for Cmp {
    type LessResult = bool;
    fn less(
        __return: Ptr<Self::LessResult>,
        __lhs: LvalueRef<Const<Cmp>>,
        __rhs: LvalueRef<Const<Cmp>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({ Cmp::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_less(__lhs: LvalueRef<Const<Cmp>>, __rhs: LvalueRef<Const<Cmp>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(({ Cmp::operator_cmp((__lhs).clone(), (__rhs).clone()) }));
    }
    type GreaterResult = bool;
    fn greater(
        __return: Ptr<Self::GreaterResult>,
        __lhs: LvalueRef<Const<Cmp>>,
        __rhs: LvalueRef<Const<Cmp>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gt(
            ({ Cmp::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_greater(__lhs: LvalueRef<Const<Cmp>>, __rhs: LvalueRef<Const<Cmp>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gt(({ Cmp::operator_cmp((__lhs).clone(), (__rhs).clone()) }));
    }
    type LessEqualResult = bool;
    fn less_equal(
        __return: Ptr<Self::LessEqualResult>,
        __lhs: LvalueRef<Const<Cmp>>,
        __rhs: LvalueRef<Const<Cmp>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lteq(
            ({ Cmp::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_less_equal(__lhs: LvalueRef<Const<Cmp>>, __rhs: LvalueRef<Const<Cmp>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lteq(({ Cmp::operator_cmp((__lhs).clone(), (__rhs).clone()) }));
    }
    type GreaterEqualResult = bool;
    fn greater_equal(
        __return: Ptr<Self::GreaterEqualResult>,
        __lhs: LvalueRef<Const<Cmp>>,
        __rhs: LvalueRef<Const<Cmp>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gteq(
            ({ Cmp::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_greater_equal(__lhs: LvalueRef<Const<Cmp>>, __rhs: LvalueRef<Const<Cmp>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gteq(({ Cmp::operator_cmp((__lhs).clone(), (__rhs).clone()) }));
    }
}
impl ThreeWayComparable for Cmp {
    type Category = libcc2rs::StrongOrdering;
    fn three_way(__lhs: LvalueRef<Const<Cmp>>, __rhs: LvalueRef<Const<Cmp>>) -> Self::Category {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ Cmp::operator_cmp((__lhs).clone(), (__rhs).clone()) });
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
pub struct Both {
    #[offset(0)]
    pub a: i32,
}
impl Both {
    pub fn operator_eq(this: Ptr<Self>, _a0: Ptr<Both>) -> bool {
        return ({ this.with(|__s| __s.a) } == { _a0.with(|__s| __s.a) });
    }
    pub fn operator_cmp(this: Ptr<Self>, _a0: Ptr<Both>) -> libcc2rs::StrongOrdering {
        {
            let cmp: Value<libcc2rs::StrongOrdering> =
                Rc::new(RefCell::new(libcc2rs::StrongOrdering::from(
                    std::cmp::Ord::cmp(&(this.with(|__s| __s.a)), &(_a0.with(|__s| __s.a))),
                )));
            if !(libcc2rs::is_eq(({ (*cmp.borrow()) }))) {
                return (*cmp.borrow_mut());
            }
        }
        return (*libcc2rs::strong_ordering_equal().upgrade().deref());
    }
}
impl Cpp17EqualityComparable for Both {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<Both>>,
        __rhs: LvalueRef<Const<Both>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ Both::operator_eq((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_equal(__lhs: LvalueRef<Const<Both>>, __rhs: LvalueRef<Const<Both>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ Both::operator_eq((__lhs).clone(), (__rhs).clone()) });
    }
}
impl WeaklyEqualityComparableWith for Both {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<Both>>,
        __rhs: LvalueRef<Const<Both>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(!({ Both::operator_eq((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_not_equal(__lhs: LvalueRef<Const<Both>>, __rhs: LvalueRef<Const<Both>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return !({ Both::operator_eq((__lhs).clone(), (__rhs).clone()) });
    }
}
impl LessThanComparable for Both {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<Both>>,
        __rhs: LvalueRef<Const<Both>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({ Both::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_less(__lhs: LvalueRef<Const<Both>>, __rhs: LvalueRef<Const<Both>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(({ Both::operator_cmp((__lhs).clone(), (__rhs).clone()) }));
    }
}
impl PartiallyOrderedWith for Both {
    type LessResult = bool;
    fn less(
        __return: Ptr<Self::LessResult>,
        __lhs: LvalueRef<Const<Both>>,
        __rhs: LvalueRef<Const<Both>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({ Both::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_less(__lhs: LvalueRef<Const<Both>>, __rhs: LvalueRef<Const<Both>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(({ Both::operator_cmp((__lhs).clone(), (__rhs).clone()) }));
    }
    type GreaterResult = bool;
    fn greater(
        __return: Ptr<Self::GreaterResult>,
        __lhs: LvalueRef<Const<Both>>,
        __rhs: LvalueRef<Const<Both>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gt(
            ({ Both::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_greater(__lhs: LvalueRef<Const<Both>>, __rhs: LvalueRef<Const<Both>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gt(({ Both::operator_cmp((__lhs).clone(), (__rhs).clone()) }));
    }
    type LessEqualResult = bool;
    fn less_equal(
        __return: Ptr<Self::LessEqualResult>,
        __lhs: LvalueRef<Const<Both>>,
        __rhs: LvalueRef<Const<Both>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lteq(
            ({ Both::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_less_equal(__lhs: LvalueRef<Const<Both>>, __rhs: LvalueRef<Const<Both>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lteq(({ Both::operator_cmp((__lhs).clone(), (__rhs).clone()) }));
    }
    type GreaterEqualResult = bool;
    fn greater_equal(
        __return: Ptr<Self::GreaterEqualResult>,
        __lhs: LvalueRef<Const<Both>>,
        __rhs: LvalueRef<Const<Both>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gteq(
            ({ Both::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_greater_equal(__lhs: LvalueRef<Const<Both>>, __rhs: LvalueRef<Const<Both>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gteq(({ Both::operator_cmp((__lhs).clone(), (__rhs).clone()) }));
    }
}
impl ThreeWayComparable for Both {
    type Category = libcc2rs::StrongOrdering;
    fn three_way(__lhs: LvalueRef<Const<Both>>, __rhs: LvalueRef<Const<Both>>) -> Self::Category {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ Both::operator_cmp((__lhs).clone(), (__rhs).clone()) });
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
pub struct OrdOnly {
    #[offset(0)]
    pub a: i32,
}
impl OrdOnly {
    pub fn operator_cmp(this: Ptr<Self>, _a0: Ptr<OrdOnly>) -> libcc2rs::StrongOrdering {
        {
            let cmp: Value<libcc2rs::StrongOrdering> =
                Rc::new(RefCell::new(libcc2rs::StrongOrdering::from(
                    std::cmp::Ord::cmp(&(this.with(|__s| __s.a)), &(_a0.with(|__s| __s.a))),
                )));
            if !(libcc2rs::is_eq(({ (*cmp.borrow()) }))) {
                return (*cmp.borrow_mut());
            }
        }
        return (*libcc2rs::strong_ordering_equal().upgrade().deref());
    }
}
impl LessThanComparable for OrdOnly {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<OrdOnly>>,
        __rhs: LvalueRef<Const<OrdOnly>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({ OrdOnly::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_less(__lhs: LvalueRef<Const<OrdOnly>>, __rhs: LvalueRef<Const<OrdOnly>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(({ OrdOnly::operator_cmp((__lhs).clone(), (__rhs).clone()) }));
    }
}
impl PartiallyOrderedWith for OrdOnly {
    type LessResult = bool;
    fn less(
        __return: Ptr<Self::LessResult>,
        __lhs: LvalueRef<Const<OrdOnly>>,
        __rhs: LvalueRef<Const<OrdOnly>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({ OrdOnly::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_less(__lhs: LvalueRef<Const<OrdOnly>>, __rhs: LvalueRef<Const<OrdOnly>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(({ OrdOnly::operator_cmp((__lhs).clone(), (__rhs).clone()) }));
    }
    type GreaterResult = bool;
    fn greater(
        __return: Ptr<Self::GreaterResult>,
        __lhs: LvalueRef<Const<OrdOnly>>,
        __rhs: LvalueRef<Const<OrdOnly>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gt(
            ({ OrdOnly::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_greater(__lhs: LvalueRef<Const<OrdOnly>>, __rhs: LvalueRef<Const<OrdOnly>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gt(({ OrdOnly::operator_cmp((__lhs).clone(), (__rhs).clone()) }));
    }
    type LessEqualResult = bool;
    fn less_equal(
        __return: Ptr<Self::LessEqualResult>,
        __lhs: LvalueRef<Const<OrdOnly>>,
        __rhs: LvalueRef<Const<OrdOnly>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lteq(
            ({ OrdOnly::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_less_equal(__lhs: LvalueRef<Const<OrdOnly>>, __rhs: LvalueRef<Const<OrdOnly>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lteq(({ OrdOnly::operator_cmp((__lhs).clone(), (__rhs).clone()) }));
    }
    type GreaterEqualResult = bool;
    fn greater_equal(
        __return: Ptr<Self::GreaterEqualResult>,
        __lhs: LvalueRef<Const<OrdOnly>>,
        __rhs: LvalueRef<Const<OrdOnly>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gteq(
            ({ OrdOnly::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_greater_equal(
        __lhs: LvalueRef<Const<OrdOnly>>,
        __rhs: LvalueRef<Const<OrdOnly>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gteq(({ OrdOnly::operator_cmp((__lhs).clone(), (__rhs).clone()) }));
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
pub struct Inner {
    #[offset(0)]
    pub x: i32,
}
impl Inner {
    pub fn operator_cmp(this: Ptr<Self>, _a0: Ptr<Inner>) -> libcc2rs::StrongOrdering {
        {
            let cmp: Value<libcc2rs::StrongOrdering> =
                Rc::new(RefCell::new(libcc2rs::StrongOrdering::from(
                    std::cmp::Ord::cmp(&(this.with(|__s| __s.x)), &(_a0.with(|__s| __s.x))),
                )));
            if !(libcc2rs::is_eq(({ (*cmp.borrow()) }))) {
                return (*cmp.borrow_mut());
            }
        }
        return (*libcc2rs::strong_ordering_equal().upgrade().deref());
    }
    pub fn operator_eq(this: Ptr<Self>, _a0: Ptr<Inner>) -> bool {
        return ({ this.with(|__s| __s.x) } == { _a0.with(|__s| __s.x) });
    }
}
impl Cpp17EqualityComparable for Inner {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<Inner>>,
        __rhs: LvalueRef<Const<Inner>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ Inner::operator_eq((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_equal(__lhs: LvalueRef<Const<Inner>>, __rhs: LvalueRef<Const<Inner>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ Inner::operator_eq((__lhs).clone(), (__rhs).clone()) });
    }
}
impl WeaklyEqualityComparableWith for Inner {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<Inner>>,
        __rhs: LvalueRef<Const<Inner>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(!({ Inner::operator_eq((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_not_equal(__lhs: LvalueRef<Const<Inner>>, __rhs: LvalueRef<Const<Inner>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return !({ Inner::operator_eq((__lhs).clone(), (__rhs).clone()) });
    }
}
impl LessThanComparable for Inner {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<Inner>>,
        __rhs: LvalueRef<Const<Inner>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({ Inner::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_less(__lhs: LvalueRef<Const<Inner>>, __rhs: LvalueRef<Const<Inner>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(({ Inner::operator_cmp((__lhs).clone(), (__rhs).clone()) }));
    }
}
impl PartiallyOrderedWith for Inner {
    type LessResult = bool;
    fn less(
        __return: Ptr<Self::LessResult>,
        __lhs: LvalueRef<Const<Inner>>,
        __rhs: LvalueRef<Const<Inner>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({ Inner::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_less(__lhs: LvalueRef<Const<Inner>>, __rhs: LvalueRef<Const<Inner>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(({ Inner::operator_cmp((__lhs).clone(), (__rhs).clone()) }));
    }
    type GreaterResult = bool;
    fn greater(
        __return: Ptr<Self::GreaterResult>,
        __lhs: LvalueRef<Const<Inner>>,
        __rhs: LvalueRef<Const<Inner>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gt(
            ({ Inner::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_greater(__lhs: LvalueRef<Const<Inner>>, __rhs: LvalueRef<Const<Inner>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gt(({ Inner::operator_cmp((__lhs).clone(), (__rhs).clone()) }));
    }
    type LessEqualResult = bool;
    fn less_equal(
        __return: Ptr<Self::LessEqualResult>,
        __lhs: LvalueRef<Const<Inner>>,
        __rhs: LvalueRef<Const<Inner>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lteq(
            ({ Inner::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_less_equal(__lhs: LvalueRef<Const<Inner>>, __rhs: LvalueRef<Const<Inner>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lteq(({ Inner::operator_cmp((__lhs).clone(), (__rhs).clone()) }));
    }
    type GreaterEqualResult = bool;
    fn greater_equal(
        __return: Ptr<Self::GreaterEqualResult>,
        __lhs: LvalueRef<Const<Inner>>,
        __rhs: LvalueRef<Const<Inner>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gteq(
            ({ Inner::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_greater_equal(__lhs: LvalueRef<Const<Inner>>, __rhs: LvalueRef<Const<Inner>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gteq(({ Inner::operator_cmp((__lhs).clone(), (__rhs).clone()) }));
    }
}
impl ThreeWayComparable for Inner {
    type Category = libcc2rs::StrongOrdering;
    fn three_way(__lhs: LvalueRef<Const<Inner>>, __rhs: LvalueRef<Const<Inner>>) -> Self::Category {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ Inner::operator_cmp((__lhs).clone(), (__rhs).clone()) });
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
#[byte_size(8)]
pub struct Outer {
    #[offset(0)]
    #[byte_size(4)]
    pub i: Inner,
    #[offset(4)]
    pub y: i32,
}
impl Outer {
    pub fn operator_cmp(this: Ptr<Self>, _a0: Ptr<Outer>) -> libcc2rs::StrongOrdering {
        {
            let cmp: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(
                ({ Inner::operator_cmp(field_ptr!(this, i), field_ptr!(_a0, i)) }),
            ));
            if !(libcc2rs::is_eq(({ (*cmp.borrow()) }))) {
                return (*cmp.borrow_mut());
            }
        }
        {
            let cmp: Value<libcc2rs::StrongOrdering> =
                Rc::new(RefCell::new(libcc2rs::StrongOrdering::from(
                    std::cmp::Ord::cmp(&(this.with(|__s| __s.y)), &(_a0.with(|__s| __s.y))),
                )));
            if !(libcc2rs::is_eq(({ (*cmp.borrow()) }))) {
                return (*cmp.borrow_mut());
            }
        }
        return (*libcc2rs::strong_ordering_equal().upgrade().deref());
    }
    pub fn operator_eq(this: Ptr<Self>, _a0: Ptr<Outer>) -> bool {
        return ({ Inner::operator_eq(field_ptr!(this, i), field_ptr!(_a0, i)) })
            && ({ this.with(|__s| __s.y) } == { _a0.with(|__s| __s.y) });
    }
}
impl Cpp17EqualityComparable for Outer {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<Outer>>,
        __rhs: LvalueRef<Const<Outer>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ Outer::operator_eq((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_equal(__lhs: LvalueRef<Const<Outer>>, __rhs: LvalueRef<Const<Outer>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ Outer::operator_eq((__lhs).clone(), (__rhs).clone()) });
    }
}
impl WeaklyEqualityComparableWith for Outer {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<Outer>>,
        __rhs: LvalueRef<Const<Outer>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(!({ Outer::operator_eq((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_not_equal(__lhs: LvalueRef<Const<Outer>>, __rhs: LvalueRef<Const<Outer>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return !({ Outer::operator_eq((__lhs).clone(), (__rhs).clone()) });
    }
}
impl LessThanComparable for Outer {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<Outer>>,
        __rhs: LvalueRef<Const<Outer>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({ Outer::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_less(__lhs: LvalueRef<Const<Outer>>, __rhs: LvalueRef<Const<Outer>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(({ Outer::operator_cmp((__lhs).clone(), (__rhs).clone()) }));
    }
}
impl PartiallyOrderedWith for Outer {
    type LessResult = bool;
    fn less(
        __return: Ptr<Self::LessResult>,
        __lhs: LvalueRef<Const<Outer>>,
        __rhs: LvalueRef<Const<Outer>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({ Outer::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_less(__lhs: LvalueRef<Const<Outer>>, __rhs: LvalueRef<Const<Outer>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(({ Outer::operator_cmp((__lhs).clone(), (__rhs).clone()) }));
    }
    type GreaterResult = bool;
    fn greater(
        __return: Ptr<Self::GreaterResult>,
        __lhs: LvalueRef<Const<Outer>>,
        __rhs: LvalueRef<Const<Outer>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gt(
            ({ Outer::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_greater(__lhs: LvalueRef<Const<Outer>>, __rhs: LvalueRef<Const<Outer>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gt(({ Outer::operator_cmp((__lhs).clone(), (__rhs).clone()) }));
    }
    type LessEqualResult = bool;
    fn less_equal(
        __return: Ptr<Self::LessEqualResult>,
        __lhs: LvalueRef<Const<Outer>>,
        __rhs: LvalueRef<Const<Outer>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lteq(
            ({ Outer::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_less_equal(__lhs: LvalueRef<Const<Outer>>, __rhs: LvalueRef<Const<Outer>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lteq(({ Outer::operator_cmp((__lhs).clone(), (__rhs).clone()) }));
    }
    type GreaterEqualResult = bool;
    fn greater_equal(
        __return: Ptr<Self::GreaterEqualResult>,
        __lhs: LvalueRef<Const<Outer>>,
        __rhs: LvalueRef<Const<Outer>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gteq(
            ({ Outer::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_greater_equal(__lhs: LvalueRef<Const<Outer>>, __rhs: LvalueRef<Const<Outer>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gteq(({ Outer::operator_cmp((__lhs).clone(), (__rhs).clone()) }));
    }
}
impl ThreeWayComparable for Outer {
    type Category = libcc2rs::StrongOrdering;
    fn three_way(__lhs: LvalueRef<Const<Outer>>, __rhs: LvalueRef<Const<Outer>>) -> Self::Category {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ Outer::operator_cmp((__lhs).clone(), (__rhs).clone()) });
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
pub struct Secondary {
    #[offset(0)]
    pub a: i32,
}
impl Secondary {
    pub fn operator_eq(this: Ptr<Self>, _a0: Ptr<Secondary>) -> bool {
        return ({ this.with(|__s| __s.a) } == { _a0.with(|__s| __s.a) });
    }
    pub fn operator_ne(this: Ptr<Self>, _a0: Ptr<Secondary>) -> bool {
        return !({ Secondary::operator_eq((this).clone(), (_a0).clone()) });
    }
    pub fn operator_cmp(this: Ptr<Self>, _a0: Ptr<Secondary>) -> libcc2rs::StrongOrdering {
        {
            let cmp: Value<libcc2rs::StrongOrdering> =
                Rc::new(RefCell::new(libcc2rs::StrongOrdering::from(
                    std::cmp::Ord::cmp(&(this.with(|__s| __s.a)), &(_a0.with(|__s| __s.a))),
                )));
            if !(libcc2rs::is_eq(({ (*cmp.borrow()) }))) {
                return (*cmp.borrow_mut());
            }
        }
        return (*libcc2rs::strong_ordering_equal().upgrade().deref());
    }
    pub fn operator_lt(this: Ptr<Self>, _a0: Ptr<Secondary>) -> bool {
        return libcc2rs::is_lt(({ Secondary::operator_cmp((this).clone(), (_a0).clone()) }));
    }
    pub fn operator_ge(this: Ptr<Self>, _a0: Ptr<Secondary>) -> bool {
        return libcc2rs::is_gteq(({ Secondary::operator_cmp((this).clone(), (_a0).clone()) }));
    }
}
impl Cpp17EqualityComparable for Secondary {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<Secondary>>,
        __rhs: LvalueRef<Const<Secondary>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ Secondary::operator_eq((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_equal(__lhs: LvalueRef<Const<Secondary>>, __rhs: LvalueRef<Const<Secondary>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ Secondary::operator_eq((__lhs).clone(), (__rhs).clone()) });
    }
}
impl WeaklyEqualityComparableWith for Secondary {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<Secondary>>,
        __rhs: LvalueRef<Const<Secondary>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ Secondary::operator_ne((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_not_equal(
        __lhs: LvalueRef<Const<Secondary>>,
        __rhs: LvalueRef<Const<Secondary>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ Secondary::operator_ne((__lhs).clone(), (__rhs).clone()) });
    }
}
impl LessThanComparable for Secondary {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<Secondary>>,
        __rhs: LvalueRef<Const<Secondary>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ Secondary::operator_lt((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_less(__lhs: LvalueRef<Const<Secondary>>, __rhs: LvalueRef<Const<Secondary>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ Secondary::operator_lt((__lhs).clone(), (__rhs).clone()) });
    }
}
impl PartiallyOrderedWith for Secondary {
    type LessResult = bool;
    fn less(
        __return: Ptr<Self::LessResult>,
        __lhs: LvalueRef<Const<Secondary>>,
        __rhs: LvalueRef<Const<Secondary>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ Secondary::operator_lt((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_less(__lhs: LvalueRef<Const<Secondary>>, __rhs: LvalueRef<Const<Secondary>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ Secondary::operator_lt((__lhs).clone(), (__rhs).clone()) });
    }
    type GreaterResult = bool;
    fn greater(
        __return: Ptr<Self::GreaterResult>,
        __lhs: LvalueRef<Const<Secondary>>,
        __rhs: LvalueRef<Const<Secondary>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gt(
            ({ Secondary::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_greater(__lhs: LvalueRef<Const<Secondary>>, __rhs: LvalueRef<Const<Secondary>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gt(({ Secondary::operator_cmp((__lhs).clone(), (__rhs).clone()) }));
    }
    type LessEqualResult = bool;
    fn less_equal(
        __return: Ptr<Self::LessEqualResult>,
        __lhs: LvalueRef<Const<Secondary>>,
        __rhs: LvalueRef<Const<Secondary>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lteq(
            ({ Secondary::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_less_equal(
        __lhs: LvalueRef<Const<Secondary>>,
        __rhs: LvalueRef<Const<Secondary>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lteq(({ Secondary::operator_cmp((__lhs).clone(), (__rhs).clone()) }));
    }
    type GreaterEqualResult = bool;
    fn greater_equal(
        __return: Ptr<Self::GreaterEqualResult>,
        __lhs: LvalueRef<Const<Secondary>>,
        __rhs: LvalueRef<Const<Secondary>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ Secondary::operator_ge((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_greater_equal(
        __lhs: LvalueRef<Const<Secondary>>,
        __rhs: LvalueRef<Const<Secondary>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ Secondary::operator_ge((__lhs).clone(), (__rhs).clone()) });
    }
}
impl ThreeWayComparable for Secondary {
    type Category = libcc2rs::StrongOrdering;
    fn three_way(
        __lhs: LvalueRef<Const<Secondary>>,
        __rhs: LvalueRef<Const<Secondary>>,
    ) -> Self::Category {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ Secondary::operator_cmp((__lhs).clone(), (__rhs).clone()) });
    }
}
#[derive(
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
pub struct PtrMember {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<i32>,
}
impl PtrMember {
    pub fn operator_cmp(this: Ptr<Self>, _a0: Ptr<PtrMember>) -> libcc2rs::StrongOrdering {
        {
            let cmp: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(
                libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
                    &(this.with(|__s| __s.p.clone())),
                    &(_a0.with(|__s| __s.p.clone())),
                )),
            ));
            if !(libcc2rs::is_eq(({ (*cmp.borrow()) }))) {
                return (*cmp.borrow_mut());
            }
        }
        return (*libcc2rs::strong_ordering_equal().upgrade().deref());
    }
    pub fn operator_eq(this: Ptr<Self>, _a0: Ptr<PtrMember>) -> bool {
        return ({ this.with(|__s| __s.p.clone()) } == { _a0.with(|__s| __s.p.clone()) });
    }
}
impl Cpp17EqualityComparable for PtrMember {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<PtrMember>>,
        __rhs: LvalueRef<Const<PtrMember>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ PtrMember::operator_eq((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_equal(__lhs: LvalueRef<Const<PtrMember>>, __rhs: LvalueRef<Const<PtrMember>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ PtrMember::operator_eq((__lhs).clone(), (__rhs).clone()) });
    }
}
impl WeaklyEqualityComparableWith for PtrMember {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<PtrMember>>,
        __rhs: LvalueRef<Const<PtrMember>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(!({ PtrMember::operator_eq((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_not_equal(
        __lhs: LvalueRef<Const<PtrMember>>,
        __rhs: LvalueRef<Const<PtrMember>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return !({ PtrMember::operator_eq((__lhs).clone(), (__rhs).clone()) });
    }
}
impl LessThanComparable for PtrMember {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<PtrMember>>,
        __rhs: LvalueRef<Const<PtrMember>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({ PtrMember::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_less(__lhs: LvalueRef<Const<PtrMember>>, __rhs: LvalueRef<Const<PtrMember>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(({ PtrMember::operator_cmp((__lhs).clone(), (__rhs).clone()) }));
    }
}
impl PartiallyOrderedWith for PtrMember {
    type LessResult = bool;
    fn less(
        __return: Ptr<Self::LessResult>,
        __lhs: LvalueRef<Const<PtrMember>>,
        __rhs: LvalueRef<Const<PtrMember>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({ PtrMember::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_less(__lhs: LvalueRef<Const<PtrMember>>, __rhs: LvalueRef<Const<PtrMember>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lt(({ PtrMember::operator_cmp((__lhs).clone(), (__rhs).clone()) }));
    }
    type GreaterResult = bool;
    fn greater(
        __return: Ptr<Self::GreaterResult>,
        __lhs: LvalueRef<Const<PtrMember>>,
        __rhs: LvalueRef<Const<PtrMember>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gt(
            ({ PtrMember::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_greater(__lhs: LvalueRef<Const<PtrMember>>, __rhs: LvalueRef<Const<PtrMember>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gt(({ PtrMember::operator_cmp((__lhs).clone(), (__rhs).clone()) }));
    }
    type LessEqualResult = bool;
    fn less_equal(
        __return: Ptr<Self::LessEqualResult>,
        __lhs: LvalueRef<Const<PtrMember>>,
        __rhs: LvalueRef<Const<PtrMember>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_lteq(
            ({ PtrMember::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_less_equal(
        __lhs: LvalueRef<Const<PtrMember>>,
        __rhs: LvalueRef<Const<PtrMember>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_lteq(({ PtrMember::operator_cmp((__lhs).clone(), (__rhs).clone()) }));
    }
    type GreaterEqualResult = bool;
    fn greater_equal(
        __return: Ptr<Self::GreaterEqualResult>,
        __lhs: LvalueRef<Const<PtrMember>>,
        __rhs: LvalueRef<Const<PtrMember>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(libcc2rs::is_gteq(
            ({ PtrMember::operator_cmp((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_greater_equal(
        __lhs: LvalueRef<Const<PtrMember>>,
        __rhs: LvalueRef<Const<PtrMember>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::is_gteq(({ PtrMember::operator_cmp((__lhs).clone(), (__rhs).clone()) }));
    }
}
impl ThreeWayComparable for PtrMember {
    type Category = libcc2rs::StrongOrdering;
    fn three_way(
        __lhs: LvalueRef<Const<PtrMember>>,
        __rhs: LvalueRef<Const<PtrMember>>,
    ) -> Self::Category {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ PtrMember::operator_cmp((__lhs).clone(), (__rhs).clone()) });
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let e1: Value<Eq> = Rc::new(RefCell::new(Eq { a: 1, b: 2 }));
    let e2: Value<Eq> = Rc::new(RefCell::new(Eq { a: 1, b: 2 }));
    let e3: Value<Eq> = Rc::new(RefCell::new(Eq { a: 1, b: 3 }));
    assert!(({ Eq::operator_eq(e1.as_pointer(), e2.as_pointer(),) }));
    assert!(!({ Eq::operator_eq(e1.as_pointer(), e3.as_pointer(),) }));
    let c1: Value<Cmp> = Rc::new(RefCell::new(Cmp { a: 1, b: 2 }));
    let c2: Value<Cmp> = Rc::new(RefCell::new(Cmp { a: 1, b: 3 }));
    let c3: Value<Cmp> = Rc::new(RefCell::new(Cmp { a: 2, b: 0 }));
    let c4: Value<Cmp> = Rc::new(RefCell::new(Cmp { a: 1, b: 9 }));
    assert!(libcc2rs::is_lt(
        ({ Cmp::operator_cmp(c1.as_pointer(), c2.as_pointer(),) })
    ));
    assert!(libcc2rs::is_gt(
        ({ Cmp::operator_cmp(c3.as_pointer(), c4.as_pointer(),) })
    ));
    assert!(({ Cmp::operator_eq(c1.as_pointer(), c1.as_pointer(),) }));
    assert!({
        let __a = libcc2rs::PartialOrdering::from(
            ({ Cmp::operator_cmp(c1.as_pointer(), c2.as_pointer()) }),
        );
        let __b = libcc2rs::PartialOrdering::from(
            ({ (*libcc2rs::strong_ordering_less().upgrade().deref()) }),
        );
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    let b1: Value<Both> = Rc::new(RefCell::new(Both { a: 1 }));
    let b2: Value<Both> = Rc::new(RefCell::new(Both { a: 2 }));
    assert!(libcc2rs::is_lt(
        ({ Both::operator_cmp(b1.as_pointer(), b2.as_pointer(),) })
    ));
    assert!(({ Both::operator_eq(b2.as_pointer(), b2.as_pointer(),) }));
    let o1: Value<OrdOnly> = Rc::new(RefCell::new(OrdOnly { a: 1 }));
    let o2: Value<OrdOnly> = Rc::new(RefCell::new(OrdOnly { a: 2 }));
    assert!(libcc2rs::is_lt(
        ({ OrdOnly::operator_cmp(o1.as_pointer(), o2.as_pointer(),) })
    ));
    assert!({
        let __a = libcc2rs::PartialOrdering::from(
            ({ OrdOnly::operator_cmp(o2.as_pointer(), o1.as_pointer()) }),
        );
        let __b = libcc2rs::PartialOrdering::from(
            ({ (*libcc2rs::strong_ordering_greater().upgrade().deref()) }),
        );
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    let x1: Value<Outer> = Rc::new(RefCell::new(Outer {
        i: Inner { x: 1 },
        y: 9,
    }));
    let x2: Value<Outer> = Rc::new(RefCell::new(Outer {
        i: Inner { x: 2 },
        y: 0,
    }));
    let x3: Value<Outer> = Rc::new(RefCell::new(Outer {
        i: Inner { x: 1 },
        y: 9,
    }));
    assert!(libcc2rs::is_lt(
        ({ Outer::operator_cmp(x1.as_pointer(), x2.as_pointer(),) })
    ));
    assert!(({ Outer::operator_eq(x1.as_pointer(), x3.as_pointer(),) }));
    assert!({
        let __a = libcc2rs::PartialOrdering::from(
            ({ Outer::operator_cmp(x2.as_pointer(), x1.as_pointer()) }),
        );
        let __b = libcc2rs::PartialOrdering::from(
            ({ (*libcc2rs::strong_ordering_greater().upgrade().deref()) }),
        );
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    let s1: Value<Secondary> = Rc::new(RefCell::new(Secondary { a: 1 }));
    let s2: Value<Secondary> = Rc::new(RefCell::new(Secondary { a: 2 }));
    assert!(({ Secondary::operator_ne(s1.as_pointer(), s2.as_pointer(),) }));
    assert!(({ Secondary::operator_lt(s1.as_pointer(), s2.as_pointer(),) }));
    assert!(({ Secondary::operator_ge(s2.as_pointer(), s1.as_pointer(),) }));
    assert!(!({ Secondary::operator_lt(s2.as_pointer(), s1.as_pointer(),) }));
    let arr: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([0, 0])));
    let p1: Value<PtrMember> = Rc::new(RefCell::new(PtrMember { p: arr.decay() }));
    let p2: Value<PtrMember> = Rc::new(RefCell::new(PtrMember {
        p: arr.decay().offset((1) as isize),
    }));
    let p3: Value<PtrMember> = Rc::new(RefCell::new(PtrMember { p: arr.decay() }));
    assert!(libcc2rs::is_lt(
        ({ PtrMember::operator_cmp(p1.as_pointer(), p2.as_pointer(),) })
    ));
    assert!(({ PtrMember::operator_eq(p1.as_pointer(), p3.as_pointer(),) }));
    assert!({
        let __a = libcc2rs::PartialOrdering::from(
            ({ PtrMember::operator_cmp(p2.as_pointer(), p1.as_pointer()) }),
        );
        let __b = libcc2rs::PartialOrdering::from(
            ({ (*libcc2rs::strong_ordering_greater().upgrade().deref()) }),
        );
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
