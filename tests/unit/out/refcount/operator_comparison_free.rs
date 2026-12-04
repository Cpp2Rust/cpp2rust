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
pub struct S {
    #[offset(0)]
    pub v: i32,
}
impl Cpp17EqualityComparable for S {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<S>>,
        __rhs: LvalueRef<Const<S>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ operator_eq_0((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_equal(__lhs: LvalueRef<Const<S>>, __rhs: LvalueRef<Const<S>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ operator_eq_0((__lhs).clone(), (__rhs).clone()) });
    }
}
impl WeaklyEqualityComparableWith for S {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<S>>,
        __rhs: LvalueRef<Const<S>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ operator_ne_1((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_not_equal(__lhs: LvalueRef<Const<S>>, __rhs: LvalueRef<Const<S>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ operator_ne_1((__lhs).clone(), (__rhs).clone()) });
    }
}
impl LessThanComparable for S {
    type Result = bool;
    fn less(__return: Ptr<Self::Result>, __lhs: LvalueRef<Const<S>>, __rhs: LvalueRef<Const<S>>) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ operator_lt_2((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_less(__lhs: LvalueRef<Const<S>>, __rhs: LvalueRef<Const<S>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ operator_lt_2((__lhs).clone(), (__rhs).clone()) });
    }
}
impl PartiallyOrderedWith for S {
    type LessResult = bool;
    fn less(
        __return: Ptr<Self::LessResult>,
        __lhs: LvalueRef<Const<S>>,
        __rhs: LvalueRef<Const<S>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ operator_lt_2((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_less(__lhs: LvalueRef<Const<S>>, __rhs: LvalueRef<Const<S>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ operator_lt_2((__lhs).clone(), (__rhs).clone()) });
    }
    type GreaterResult = bool;
    fn greater(
        __return: Ptr<Self::GreaterResult>,
        __lhs: LvalueRef<Const<S>>,
        __rhs: LvalueRef<Const<S>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ operator_gt_3((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_greater(__lhs: LvalueRef<Const<S>>, __rhs: LvalueRef<Const<S>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ operator_gt_3((__lhs).clone(), (__rhs).clone()) });
    }
    type LessEqualResult = bool;
    fn less_equal(
        __return: Ptr<Self::LessEqualResult>,
        __lhs: LvalueRef<Const<S>>,
        __rhs: LvalueRef<Const<S>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ operator_le_4((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_less_equal(__lhs: LvalueRef<Const<S>>, __rhs: LvalueRef<Const<S>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ operator_le_4((__lhs).clone(), (__rhs).clone()) });
    }
    type GreaterEqualResult = bool;
    fn greater_equal(
        __return: Ptr<Self::GreaterEqualResult>,
        __lhs: LvalueRef<Const<S>>,
        __rhs: LvalueRef<Const<S>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ operator_ge_5((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_greater_equal(__lhs: LvalueRef<Const<S>>, __rhs: LvalueRef<Const<S>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ operator_ge_5((__lhs).clone(), (__rhs).clone()) });
    }
}
pub fn operator_eq_0(a: Ptr<S>, b: Ptr<S>) -> bool {
    return ({ a.with(|__s| __s.v) } == { b.with(|__s| __s.v) });
}
pub fn operator_ne_1(a: Ptr<S>, b: Ptr<S>) -> bool {
    return ({ a.with(|__s| __s.v) } != { b.with(|__s| __s.v) });
}
pub fn operator_lt_2(a: Ptr<S>, b: Ptr<S>) -> bool {
    return ({ a.with(|__s| __s.v) } < { b.with(|__s| __s.v) });
}
pub fn operator_gt_3(a: Ptr<S>, b: Ptr<S>) -> bool {
    return ({ a.with(|__s| __s.v) } > { b.with(|__s| __s.v) });
}
pub fn operator_le_4(a: Ptr<S>, b: Ptr<S>) -> bool {
    return ({ a.with(|__s| __s.v) } <= { b.with(|__s| __s.v) });
}
pub fn operator_ge_5(a: Ptr<S>, b: Ptr<S>) -> bool {
    return ({ a.with(|__s| __s.v) } >= { b.with(|__s| __s.v) });
}
pub fn operator_lt_6(a: Ptr<S>, mut b: i32) -> bool {
    return ({ a.with(|__s| __s.v) } < { b });
}
pub fn operator_lt_7(mut a: i32, b: Ptr<S>) -> bool {
    return ({ a } < { b.with(|__s| __s.v) });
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
pub struct V {
    #[offset(0)]
    pub v: i32,
}
impl Cpp17EqualityComparable for V {
    type EqualResult = bool;
    fn equal(
        __return: Ptr<Self::EqualResult>,
        __lhs: LvalueRef<Const<V>>,
        __rhs: LvalueRef<Const<V>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({
                operator_eq_8({ (*__lhs.upgrade().deref()) }, {
                    (*__rhs.upgrade().deref())
                })
            }),
        );
    }
    fn is_equal(__lhs: LvalueRef<Const<V>>, __rhs: LvalueRef<Const<V>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            operator_eq_8({ (*__lhs.upgrade().deref()) }, {
                (*__rhs.upgrade().deref())
            })
        });
    }
}
impl WeaklyEqualityComparableWith for V {
    type NotEqualResult = bool;
    fn not_equal(
        __return: Ptr<Self::NotEqualResult>,
        __lhs: LvalueRef<Const<V>>,
        __rhs: LvalueRef<Const<V>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({
                operator_ne_9({ (*__lhs.upgrade().deref()) }, {
                    (*__rhs.upgrade().deref())
                })
            }),
        );
    }
    fn is_not_equal(__lhs: LvalueRef<Const<V>>, __rhs: LvalueRef<Const<V>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            operator_ne_9({ (*__lhs.upgrade().deref()) }, {
                (*__rhs.upgrade().deref())
            })
        });
    }
}
impl LessThanComparable for V {
    type Result = bool;
    fn less(__return: Ptr<Self::Result>, __lhs: LvalueRef<Const<V>>, __rhs: LvalueRef<Const<V>>) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(
            ({
                operator_lt_10({ (*__lhs.upgrade().deref()) }, {
                    (*__rhs.upgrade().deref())
                })
            }),
        );
    }
    fn is_less(__lhs: LvalueRef<Const<V>>, __rhs: LvalueRef<Const<V>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({
            operator_lt_10({ (*__lhs.upgrade().deref()) }, {
                (*__rhs.upgrade().deref())
            })
        });
    }
}
pub fn operator_eq_8(mut a: V, mut b: V) -> bool {
    return (a.v == b.v);
}
pub fn operator_ne_9(mut a: V, mut b: V) -> bool {
    return (a.v != b.v);
}
pub fn operator_lt_10(mut a: V, mut b: V) -> bool {
    return (a.v < b.v);
}
pub fn operator_gt_11(mut a: V, mut b: V) -> bool {
    return (a.v > b.v);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut x: V = V { v: 1 };
    let mut y: V = V { v: 2 };
    let mut z: V = V { v: 1 };
    assert!(({ operator_eq_8(x, z,) }));
    assert!(({ operator_ne_9(x, y,) }));
    assert!(({ operator_lt_10(x, y,) }));
    assert!(({ operator_gt_11(y, x,) }));
    assert!(!({ operator_lt_10(y, x,) }));
    let a: Value<S> = Rc::new(RefCell::new(S { v: 1 }));
    let b: Value<S> = Rc::new(RefCell::new(S { v: 2 }));
    let c: Value<S> = Rc::new(RefCell::new(S { v: 1 }));
    assert!(({ operator_eq_0(a.as_pointer(), c.as_pointer(),) }));
    assert!(({ operator_ne_1(a.as_pointer(), b.as_pointer(),) }));
    assert!(({ operator_lt_2(a.as_pointer(), b.as_pointer(),) }));
    assert!(({ operator_gt_3(b.as_pointer(), a.as_pointer(),) }));
    assert!(({ operator_le_4(a.as_pointer(), c.as_pointer(),) }));
    assert!(({ operator_ge_5(a.as_pointer(), c.as_pointer(),) }));
    assert!(!({ operator_lt_2(b.as_pointer(), a.as_pointer(),) }));
    assert!(({ operator_lt_6(a.as_pointer(), 5,) }));
    assert!(({ operator_lt_7(0, a.as_pointer(),) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
