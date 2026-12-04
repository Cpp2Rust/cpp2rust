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
#[byte_size(4)]
pub struct X {
    #[offset(0)]
    pub v: i32,
}
impl Cpp17EqualityComparable for X {
    type EqualResult = i32;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<X>>,
        __rhs: LvalueRef<Const<X>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({
                operator_eq_0({ (*__lhs.upgrade().deref()) }, {
                    (*__rhs.upgrade().deref())
                })
            }),
        );
    }
    fn is_equal(__lhs: LvalueRef<Const<X>>, __rhs: LvalueRef<Const<X>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return (({
            operator_eq_0({ (*__lhs.upgrade().deref()) }, {
                (*__rhs.upgrade().deref())
            })
        }) != 0);
    }
}
impl WeaklyEqualityComparableWith for X {
    type NotEqualResult = i32;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<X>>,
        __rhs: LvalueRef<Const<X>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({
                operator_ne_1({ (*__lhs.upgrade().deref()) }, {
                    (*__rhs.upgrade().deref())
                })
            }),
        );
    }
    fn is_not_equal(__lhs: LvalueRef<Const<X>>, __rhs: LvalueRef<Const<X>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return (({
            operator_ne_1({ (*__lhs.upgrade().deref()) }, {
                (*__rhs.upgrade().deref())
            })
        }) != 0);
    }
}
impl LessThanComparable for X {
    type Result = i32;
    fn less(__return: Ptr<Self::Result>, __lhs: LvalueRef<Const<X>>, __rhs: LvalueRef<Const<X>>) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({
                operator_lt_2({ (*__lhs.upgrade().deref()) }, {
                    (*__rhs.upgrade().deref())
                })
            }),
        );
    }
    fn is_less(__lhs: LvalueRef<Const<X>>, __rhs: LvalueRef<Const<X>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return (({
            operator_lt_2({ (*__lhs.upgrade().deref()) }, {
                (*__rhs.upgrade().deref())
            })
        }) != 0);
    }
}
impl PartiallyOrderedWith for X {
    type LessResult = i32;
    fn less(
        __return: Ptr<Self::LessResult>,
        __lhs: LvalueRef<Const<X>>,
        __rhs: LvalueRef<Const<X>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({
                operator_lt_2({ (*__lhs.upgrade().deref()) }, {
                    (*__rhs.upgrade().deref())
                })
            }),
        );
    }
    fn is_less(__lhs: LvalueRef<Const<X>>, __rhs: LvalueRef<Const<X>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return (({
            operator_lt_2({ (*__lhs.upgrade().deref()) }, {
                (*__rhs.upgrade().deref())
            })
        }) != 0);
    }
    type GreaterResult = i32;
    fn greater(
        __return: Ptr<Self::GreaterResult>,
        __lhs: LvalueRef<Const<X>>,
        __rhs: LvalueRef<Const<X>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({
                operator_gt_3({ (*__lhs.upgrade().deref()) }, {
                    (*__rhs.upgrade().deref())
                })
            }),
        );
    }
    fn is_greater(__lhs: LvalueRef<Const<X>>, __rhs: LvalueRef<Const<X>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return (({
            operator_gt_3({ (*__lhs.upgrade().deref()) }, {
                (*__rhs.upgrade().deref())
            })
        }) != 0);
    }
    type LessEqualResult = i32;
    fn less_equal(
        __return: Ptr<Self::LessEqualResult>,
        __lhs: LvalueRef<Const<X>>,
        __rhs: LvalueRef<Const<X>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({
                operator_le_4({ (*__lhs.upgrade().deref()) }, {
                    (*__rhs.upgrade().deref())
                })
            }),
        );
    }
    fn is_less_equal(__lhs: LvalueRef<Const<X>>, __rhs: LvalueRef<Const<X>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return (({
            operator_le_4({ (*__lhs.upgrade().deref()) }, {
                (*__rhs.upgrade().deref())
            })
        }) != 0);
    }
    type GreaterEqualResult = i32;
    fn greater_equal(
        __return: Ptr<Self::GreaterEqualResult>,
        __lhs: LvalueRef<Const<X>>,
        __rhs: LvalueRef<Const<X>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({
                operator_ge_5({ (*__lhs.upgrade().deref()) }, {
                    (*__rhs.upgrade().deref())
                })
            }),
        );
    }
    fn is_greater_equal(__lhs: LvalueRef<Const<X>>, __rhs: LvalueRef<Const<X>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return (({
            operator_ge_5({ (*__lhs.upgrade().deref()) }, {
                (*__rhs.upgrade().deref())
            })
        }) != 0);
    }
}
pub fn operator_eq_0(mut a: X, mut b: X) -> i32 {
    return if (a.v == b.v) { 2 } else { 0 };
}
pub fn operator_ne_1(mut a: X, mut b: X) -> i32 {
    return if (a.v != b.v) { 3 } else { 0 };
}
pub fn operator_lt_2(mut a: X, mut b: X) -> i32 {
    return if (a.v < b.v) { 4 } else { 0 };
}
pub fn operator_gt_3(mut a: X, mut b: X) -> i32 {
    return if (a.v > b.v) { 5 } else { 0 };
}
pub fn operator_le_4(mut a: X, mut b: X) -> i32 {
    return if (a.v <= b.v) { 6 } else { 0 };
}
pub fn operator_ge_5(mut a: X, mut b: X) -> i32 {
    return if (a.v >= b.v) { 7 } else { 0 };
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
pub struct Result {
    #[offset(0)]
    pub r: i32,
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
pub struct Custom {
    #[offset(0)]
    pub v: i32,
}
impl Custom {
    pub fn operator_cmp(this: Ptr<Self>, o: Ptr<Custom>) -> Result {
        return Result {
            r: ({ this.with(|__s| __s.v) } - { o.with(|__s| __s.v) }),
        };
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
pub struct Mixed {
    #[offset(0)]
    pub v: i32,
}
impl Mixed {
    pub fn operator_cmp(this: Ptr<Self>, o: Ptr<Mixed>) -> Result {
        return Result {
            r: ({ this.with(|__s| __s.v) } - { o.with(|__s| __s.v) }),
        };
    }
    pub fn operator_lt(this: Ptr<Self>, o: Ptr<Mixed>) -> i32 {
        return if ({ this.with(|__s| __s.v) } < { o.with(|__s| __s.v) }) {
            8
        } else {
            0
        };
    }
    pub fn operator_eq(this: Ptr<Self>, o: Ptr<Mixed>) -> i32 {
        return if ({ this.with(|__s| __s.v) } == { o.with(|__s| __s.v) }) {
            9
        } else {
            0
        };
    }
}
impl Cpp17EqualityComparable for Mixed {
    type EqualResult = i32;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<Mixed>>,
        __rhs: LvalueRef<Const<Mixed>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ Mixed::operator_eq((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_equal(__lhs: LvalueRef<Const<Mixed>>, __rhs: LvalueRef<Const<Mixed>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return (({ Mixed::operator_eq((__lhs).clone(), (__rhs).clone()) }) != 0);
    }
}
impl LessThanComparable for Mixed {
    type Result = i32;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<Mixed>>,
        __rhs: LvalueRef<Const<Mixed>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ Mixed::operator_lt((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_less(__lhs: LvalueRef<Const<Mixed>>, __rhs: LvalueRef<Const<Mixed>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return (({ Mixed::operator_lt((__lhs).clone(), (__rhs).clone()) }) != 0);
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
    DefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[constructor(constructor_1, explicit, bool)]
#[conversion_function(to_bool, LvalueRef<Const<MyBool >>, bool )]
#[byte_size(1)]
pub struct MyBool {
    #[offset(0)]
    pub value: bool,
}
impl MyBool {
    pub fn constructor_1(this: Ptr<Self>, mut v: bool) {
        field!(this, value).write(v);
    }
    pub fn to_bool(this: Ptr<Self>) -> bool {
        return this.with(|__s| __s.value);
    }
}
impl Cpp17EqualityComparable for MyBool {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<MyBool>>,
        __rhs: LvalueRef<Const<MyBool>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ (({ MyBool::to_bool((__lhs).clone()) }) as i32) } == {
                (({ MyBool::to_bool((__rhs).clone()) }) as i32)
            }),
        );
    }
    fn is_equal(__lhs: LvalueRef<Const<MyBool>>, __rhs: LvalueRef<Const<MyBool>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ (({ MyBool::to_bool((__lhs).clone()) }) as i32) } == {
            (({ MyBool::to_bool((__rhs).clone()) }) as i32)
        });
    }
}
impl WeaklyEqualityComparableWith for MyBool {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<MyBool>>,
        __rhs: LvalueRef<Const<MyBool>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ (({ MyBool::to_bool((__lhs).clone()) }) as i32) } != {
                (({ MyBool::to_bool((__rhs).clone()) }) as i32)
            }),
        );
    }
    fn is_not_equal(__lhs: LvalueRef<Const<MyBool>>, __rhs: LvalueRef<Const<MyBool>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ (({ MyBool::to_bool((__lhs).clone()) }) as i32) } != {
            (({ MyBool::to_bool((__rhs).clone()) }) as i32)
        });
    }
}
impl LessThanComparable for MyBool {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<MyBool>>,
        __rhs: LvalueRef<Const<MyBool>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ (({ MyBool::to_bool((__lhs).clone()) }) as i32) } < {
                (({ MyBool::to_bool((__rhs).clone()) }) as i32)
            }),
        );
    }
    fn is_less(__lhs: LvalueRef<Const<MyBool>>, __rhs: LvalueRef<Const<MyBool>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ (({ MyBool::to_bool((__lhs).clone()) }) as i32) } < {
            (({ MyBool::to_bool((__rhs).clone()) }) as i32)
        });
    }
}
impl PartiallyOrderedWith for MyBool {
    type LessResult = bool;
    fn less(
        __return: Ptr<Self::LessResult>,
        __lhs: LvalueRef<Const<MyBool>>,
        __rhs: LvalueRef<Const<MyBool>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ (({ MyBool::to_bool((__lhs).clone()) }) as i32) } < {
                (({ MyBool::to_bool((__rhs).clone()) }) as i32)
            }),
        );
    }
    fn is_less(__lhs: LvalueRef<Const<MyBool>>, __rhs: LvalueRef<Const<MyBool>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ (({ MyBool::to_bool((__lhs).clone()) }) as i32) } < {
            (({ MyBool::to_bool((__rhs).clone()) }) as i32)
        });
    }
    type GreaterResult = bool;
    fn greater(
        __return: Ptr<Self::GreaterResult>,
        __lhs: LvalueRef<Const<MyBool>>,
        __rhs: LvalueRef<Const<MyBool>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ (({ MyBool::to_bool((__lhs).clone()) }) as i32) } > {
                (({ MyBool::to_bool((__rhs).clone()) }) as i32)
            }),
        );
    }
    fn is_greater(__lhs: LvalueRef<Const<MyBool>>, __rhs: LvalueRef<Const<MyBool>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ (({ MyBool::to_bool((__lhs).clone()) }) as i32) } > {
            (({ MyBool::to_bool((__rhs).clone()) }) as i32)
        });
    }
    type LessEqualResult = bool;
    fn less_equal(
        __return: Ptr<Self::LessEqualResult>,
        __lhs: LvalueRef<Const<MyBool>>,
        __rhs: LvalueRef<Const<MyBool>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ (({ MyBool::to_bool((__lhs).clone()) }) as i32) } <= {
                (({ MyBool::to_bool((__rhs).clone()) }) as i32)
            }),
        );
    }
    fn is_less_equal(__lhs: LvalueRef<Const<MyBool>>, __rhs: LvalueRef<Const<MyBool>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ (({ MyBool::to_bool((__lhs).clone()) }) as i32) } <= {
            (({ MyBool::to_bool((__rhs).clone()) }) as i32)
        });
    }
    type GreaterEqualResult = bool;
    fn greater_equal(
        __return: Ptr<Self::GreaterEqualResult>,
        __lhs: LvalueRef<Const<MyBool>>,
        __rhs: LvalueRef<Const<MyBool>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ (({ MyBool::to_bool((__lhs).clone()) }) as i32) } >= {
                (({ MyBool::to_bool((__rhs).clone()) }) as i32)
            }),
        );
    }
    fn is_greater_equal(__lhs: LvalueRef<Const<MyBool>>, __rhs: LvalueRef<Const<MyBool>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ (({ MyBool::to_bool((__lhs).clone()) }) as i32) } >= {
            (({ MyBool::to_bool((__rhs).clone()) }) as i32)
        });
    }
}
impl ThreeWayComparable for MyBool {
    type Category = libcc2rs::StrongOrdering;
    fn three_way(
        __lhs: LvalueRef<Const<MyBool>>,
        __rhs: LvalueRef<Const<MyBool>>,
    ) -> Self::Category {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(({ MyBool::to_bool((__lhs).clone()) }) as i32),
            &(({ MyBool::to_bool((__rhs).clone()) }) as i32),
        ));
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
pub struct Boolish {
    #[offset(0)]
    pub v: i32,
}
impl Cpp17EqualityComparable for Boolish {
    type EqualResult = MyBool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<Boolish>>,
        __rhs: LvalueRef<Const<Boolish>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({
                operator_eq_6({ (*__lhs.upgrade().deref()) }, {
                    (*__rhs.upgrade().deref())
                })
            }),
        );
    }
    fn is_equal(__lhs: LvalueRef<Const<Boolish>>, __rhs: LvalueRef<Const<Boolish>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            MyBool::to_bool(
                Rc::new(RefCell::new(
                    ({
                        operator_eq_6({ (*__lhs.upgrade().deref()) }, {
                            (*__rhs.upgrade().deref())
                        })
                    }),
                ))
                .as_pointer(),
            )
        });
    }
}
impl LessThanComparable for Boolish {
    type Result = MyBool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<Boolish>>,
        __rhs: LvalueRef<Const<Boolish>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({
                operator_lt_7({ (*__lhs.upgrade().deref()) }, {
                    (*__rhs.upgrade().deref())
                })
            }),
        );
    }
    fn is_less(__lhs: LvalueRef<Const<Boolish>>, __rhs: LvalueRef<Const<Boolish>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            MyBool::to_bool(
                Rc::new(RefCell::new(
                    ({
                        operator_lt_7({ (*__lhs.upgrade().deref()) }, {
                            (*__rhs.upgrade().deref())
                        })
                    }),
                ))
                .as_pointer(),
            )
        });
    }
}
pub fn operator_eq_6(mut a: Boolish, mut b: Boolish) -> MyBool {
    return {
        let __v: Value<MyBool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        MyBool::constructor_1(__v.as_pointer(), (a.v == b.v));
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn operator_lt_7(mut a: Boolish, mut b: Boolish) -> MyBool {
    return {
        let __v: Value<MyBool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        MyBool::constructor_1(__v.as_pointer(), (a.v < b.v));
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    FnPtrArg,
    DefaultInitializable,
    Memberwise,
    MoveAssignable,
    Default,
)]
#[memberwise(copy_assign)]
#[derive(Conversions)]
#[constructor(constructor_1, explicit, bool)]
#[conversion_function(to_bool, LvalueRef<Const<RefBool >>, bool )]
#[byte_size(1)]
pub struct RefBool {
    #[offset(0)]
    pub value: bool,
}
impl RefBool {
    pub fn constructor_1(this: Ptr<Self>, mut v: bool) {
        field!(this, value).write(v);
    }
    pub fn to_bool(this: Ptr<Self>) -> bool {
        return this.with(|__s| __s.value);
    }
}
impl Cpp17EqualityComparable for RefBool {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<RefBool>>,
        __rhs: LvalueRef<Const<RefBool>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ (({ RefBool::to_bool((__lhs).clone()) }) as i32) } == {
                (({ RefBool::to_bool((__rhs).clone()) }) as i32)
            }),
        );
    }
    fn is_equal(__lhs: LvalueRef<Const<RefBool>>, __rhs: LvalueRef<Const<RefBool>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ (({ RefBool::to_bool((__lhs).clone()) }) as i32) } == {
            (({ RefBool::to_bool((__rhs).clone()) }) as i32)
        });
    }
}
impl WeaklyEqualityComparableWith for RefBool {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<RefBool>>,
        __rhs: LvalueRef<Const<RefBool>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ (({ RefBool::to_bool((__lhs).clone()) }) as i32) } != {
                (({ RefBool::to_bool((__rhs).clone()) }) as i32)
            }),
        );
    }
    fn is_not_equal(__lhs: LvalueRef<Const<RefBool>>, __rhs: LvalueRef<Const<RefBool>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ (({ RefBool::to_bool((__lhs).clone()) }) as i32) } != {
            (({ RefBool::to_bool((__rhs).clone()) }) as i32)
        });
    }
}
impl LessThanComparable for RefBool {
    type Result = bool;
    fn less(
        __return: Ptr<Self::Result>,
        __lhs: LvalueRef<Const<RefBool>>,
        __rhs: LvalueRef<Const<RefBool>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ (({ RefBool::to_bool((__lhs).clone()) }) as i32) } < {
                (({ RefBool::to_bool((__rhs).clone()) }) as i32)
            }),
        );
    }
    fn is_less(__lhs: LvalueRef<Const<RefBool>>, __rhs: LvalueRef<Const<RefBool>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ (({ RefBool::to_bool((__lhs).clone()) }) as i32) } < {
            (({ RefBool::to_bool((__rhs).clone()) }) as i32)
        });
    }
}
impl PartiallyOrderedWith for RefBool {
    type LessResult = bool;
    fn less(
        __return: Ptr<Self::LessResult>,
        __lhs: LvalueRef<Const<RefBool>>,
        __rhs: LvalueRef<Const<RefBool>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ (({ RefBool::to_bool((__lhs).clone()) }) as i32) } < {
                (({ RefBool::to_bool((__rhs).clone()) }) as i32)
            }),
        );
    }
    fn is_less(__lhs: LvalueRef<Const<RefBool>>, __rhs: LvalueRef<Const<RefBool>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ (({ RefBool::to_bool((__lhs).clone()) }) as i32) } < {
            (({ RefBool::to_bool((__rhs).clone()) }) as i32)
        });
    }
    type GreaterResult = bool;
    fn greater(
        __return: Ptr<Self::GreaterResult>,
        __lhs: LvalueRef<Const<RefBool>>,
        __rhs: LvalueRef<Const<RefBool>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ (({ RefBool::to_bool((__lhs).clone()) }) as i32) } > {
                (({ RefBool::to_bool((__rhs).clone()) }) as i32)
            }),
        );
    }
    fn is_greater(__lhs: LvalueRef<Const<RefBool>>, __rhs: LvalueRef<Const<RefBool>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ (({ RefBool::to_bool((__lhs).clone()) }) as i32) } > {
            (({ RefBool::to_bool((__rhs).clone()) }) as i32)
        });
    }
    type LessEqualResult = bool;
    fn less_equal(
        __return: Ptr<Self::LessEqualResult>,
        __lhs: LvalueRef<Const<RefBool>>,
        __rhs: LvalueRef<Const<RefBool>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ (({ RefBool::to_bool((__lhs).clone()) }) as i32) } <= {
                (({ RefBool::to_bool((__rhs).clone()) }) as i32)
            }),
        );
    }
    fn is_less_equal(__lhs: LvalueRef<Const<RefBool>>, __rhs: LvalueRef<Const<RefBool>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ (({ RefBool::to_bool((__lhs).clone()) }) as i32) } <= {
            (({ RefBool::to_bool((__rhs).clone()) }) as i32)
        });
    }
    type GreaterEqualResult = bool;
    fn greater_equal(
        __return: Ptr<Self::GreaterEqualResult>,
        __lhs: LvalueRef<Const<RefBool>>,
        __rhs: LvalueRef<Const<RefBool>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({ (({ RefBool::to_bool((__lhs).clone()) }) as i32) } >= {
                (({ RefBool::to_bool((__rhs).clone()) }) as i32)
            }),
        );
    }
    fn is_greater_equal(
        __lhs: LvalueRef<Const<RefBool>>,
        __rhs: LvalueRef<Const<RefBool>>,
    ) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ (({ RefBool::to_bool((__lhs).clone()) }) as i32) } >= {
            (({ RefBool::to_bool((__rhs).clone()) }) as i32)
        });
    }
}
impl ThreeWayComparable for RefBool {
    type Category = libcc2rs::StrongOrdering;
    fn three_way(
        __lhs: LvalueRef<Const<RefBool>>,
        __rhs: LvalueRef<Const<RefBool>>,
    ) -> Self::Category {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(({ RefBool::to_bool((__lhs).clone()) }) as i32),
            &(({ RefBool::to_bool((__rhs).clone()) }) as i32),
        ));
    }
}
thread_local!(
    pub static ref_true_8: Value<RefBool> = Rc::new(RefCell::new({
        let __v: Value<RefBool> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        RefBool::constructor_1(__v.as_pointer(), true);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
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
pub struct RefInt {
    #[offset(0)]
    pub v: i32,
}
impl RefInt {
    pub fn operator_eq(this: Ptr<Self>, _a0: Ptr<RefInt>) -> Ptr<RefBool> {
        return ref_true_8.with(|v| v.as_pointer());
    }
}
impl Cpp17EqualityComparable for RefInt {
    type EqualResult = LvalueRef<RefBool>;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<RefInt>>,
        __rhs: LvalueRef<Const<RefInt>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(LvalueRef::bind(
            ({ RefInt::operator_eq((__lhs).clone(), (__rhs).clone()) }),
        ));
    }
    fn is_equal(__lhs: LvalueRef<Const<RefInt>>, __rhs: LvalueRef<Const<RefInt>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ RefBool::to_bool(({ RefInt::operator_eq((__lhs).clone(), (__rhs).clone()) })) });
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut a: X = X { v: 1 };
    let mut b: X = X { v: 2 };
    let mut c: X = X { v: 1 };
    assert!((({ operator_eq_0(a, c,) }) == 2));
    assert!((({ operator_eq_0(a, b,) }) == 0));
    assert!((({ operator_ne_1(a, b,) }) == 3));
    assert!((({ operator_lt_2(a, b,) }) == 4));
    assert!((({ operator_gt_3(b, a,) }) == 5));
    assert!((({ operator_le_4(a, c,) }) == 6));
    assert!((({ operator_ge_5(a, c,) }) == 7));
    let xs: Value<Box<[X]>> = Rc::new(RefCell::new(Box::new([X { v: 3 }, X { v: 1 }, X { v: 2 }])));
    {
        let mut __tmp_0 = { xs.decay() };
        let __n = xs.decay().offset((3) as isize).iter_distance(&__tmp_0);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| cpp_cmp(&__tmp_0.iter_at(__x), &__tmp_0.iter_at(__y)));
        reorder(__order, |__i| __tmp_0.iter_at(__i));
    };
    assert!(
        (({ (*xs.borrow())[(0) as usize].v } == 1) && ({ (*xs.borrow())[(1) as usize].v } == 2))
            && ({ (*xs.borrow())[(2) as usize].v } == 3)
    );
    let p: Value<Custom> = Rc::new(RefCell::new(Custom { v: 5 }));
    let q: Value<Custom> = Rc::new(RefCell::new(Custom { v: 2 }));
    let mut r: Result = ({ Custom::operator_cmp(p.as_pointer(), q.as_pointer()) });
    assert!((r.r == 3));
    let m: Value<Mixed> = Rc::new(RefCell::new(Mixed { v: 4 }));
    let n: Value<Mixed> = Rc::new(RefCell::new(Mixed { v: 4 }));
    assert!((({ Mixed::operator_eq(m.as_pointer(), n.as_pointer(),) }) == 9));
    assert!(({ ({ Mixed::operator_cmp(m.as_pointer(), n.as_pointer(),) }).r } == 0));
    let ms: Value<Box<[Mixed]>> = Rc::new(RefCell::new(Box::new([
        Mixed { v: 6 },
        Mixed { v: 4 },
        Mixed { v: 5 },
    ])));
    {
        let mut __tmp_1 = { ms.decay() };
        let __n = ms.decay().offset((3) as isize).iter_distance(&__tmp_1);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| cpp_cmp(&__tmp_1.iter_at(__x), &__tmp_1.iter_at(__y)));
        reorder(__order, |__i| __tmp_1.iter_at(__i));
    };
    assert!(
        (({ (*ms.borrow())[(0) as usize].v } == 4) && ({ (*ms.borrow())[(1) as usize].v } == 5))
            && ({ (*ms.borrow())[(2) as usize].v } == 6)
    );
    assert!((({ Mixed::operator_lt(ms.decay().offset(0), ms.decay().offset(1),) }) == 8));
    let mut b1: Boolish = Boolish { v: 1 };
    let mut b2: Boolish = Boolish { v: 2 };
    assert!(
        ({
            MyBool::to_bool(
                Rc::new(RefCell::new(({ operator_eq_6(b1, Boolish { v: 1 }) }))).as_pointer(),
            )
        })
    );
    assert!(
        !({ MyBool::to_bool(Rc::new(RefCell::new(({ operator_lt_7(b2, b1,) }))).as_pointer(),) })
    );
    let mut lt: MyBool = ({ operator_lt_7(b1, b2) });
    assert!(lt.value);
    let bs: Value<Box<[Boolish]>> = Rc::new(RefCell::new(Box::new([
        Boolish { v: 3 },
        Boolish { v: 1 },
        Boolish { v: 2 },
    ])));
    {
        let mut __tmp_2 = { bs.decay() };
        let __n = bs.decay().offset((3) as isize).iter_distance(&__tmp_2);
        let mut __order: Vec<isize> = (0..__n).collect();
        __order.sort_by(|&__x, &__y| cpp_cmp(&__tmp_2.iter_at(__x), &__tmp_2.iter_at(__y)));
        reorder(__order, |__i| __tmp_2.iter_at(__i));
    };
    assert!(
        (({ (*bs.borrow())[(0) as usize].v } == 1) && ({ (*bs.borrow())[(1) as usize].v } == 2))
            && ({ (*bs.borrow())[(2) as usize].v } == 3)
    );
    let ri1: Value<RefInt> = Rc::new(RefCell::new(RefInt { v: 1 }));
    let ri2: Value<RefInt> = Rc::new(RefCell::new(RefInt { v: 2 }));
    assert!(
        ({ RefBool::to_bool(({ RefInt::operator_eq(ri1.as_pointer(), ri2.as_pointer(),) }),) })
    );
    let ris: Value<Box<[RefInt]>> =
        Rc::new(RefCell::new(Box::new([RefInt { v: 1 }, RefInt { v: 2 }])));
    assert!(
        ({
            let __it: Value<Ptr<RefInt>> = Rc::new(RefCell::new(ris.decay()));
            let __last: Value<Ptr<RefInt>> =
                Rc::new(RefCell::new(ris.decay().offset((2) as isize)));
            while <Ptr<RefInt> as WeaklyEqualityComparableWith>::is_not_equal(
                LvalueRef::<Const<Ptr<RefInt>>>::bind(__it.as_pointer()),
                LvalueRef::<Const<Ptr<RefInt>>>::bind(__last.as_pointer()),
            ) && !<RefInt as Cpp17EqualityComparable<RefInt>>::is_equal(
                LvalueRef::<Const<RefInt>>::bind(__it.borrow().iter_deref()),
                LvalueRef::<Const<RefInt>>::bind(ri2.as_pointer().clone()),
            ) {
                __it.borrow_mut().iter_inc();
            }
            __it.borrow().clone()
        } == ris.decay())
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = ref_true_8.with(|_| ());
}
