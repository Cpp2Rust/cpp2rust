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
    comparison!(
        Cpp17EqualityComparable,
        equal,
        is_equal,
        EqualResult = bool,
        S,
        |__lhs, __rhs| { ({ operator_eq_0((__lhs).clone(), (__rhs).clone(),) }) }
    );
}
impl NotEqualComparable for S {
    comparison!(
        NotEqualComparable,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        S,
        |__lhs, __rhs| { ({ operator_ne_1((__lhs).clone(), (__rhs).clone(),) }) }
    );
}
impl LessThanComparable for S {
    comparison!(
        LessThanComparable,
        less,
        is_less,
        Result = bool,
        S,
        |__lhs, __rhs| { ({ operator_lt_2((__lhs).clone(), (__rhs).clone(),) }) }
    );
}
impl GreaterThanComparable for S {
    comparison!(
        GreaterThanComparable,
        greater,
        is_greater,
        GreaterResult = bool,
        S,
        |__lhs, __rhs| { ({ operator_gt_3((__lhs).clone(), (__rhs).clone(),) }) }
    );
}
impl LessEqualComparable for S {
    comparison!(
        LessEqualComparable,
        less_equal,
        is_less_equal,
        LessEqualResult = bool,
        S,
        |__lhs, __rhs| { ({ operator_le_4((__lhs).clone(), (__rhs).clone(),) }) }
    );
}
impl GreaterEqualComparable for S {
    comparison!(
        GreaterEqualComparable,
        greater_equal,
        is_greater_equal,
        GreaterEqualResult = bool,
        S,
        |__lhs, __rhs| { ({ operator_ge_5((__lhs).clone(), (__rhs).clone(),) }) }
    );
}
impl LessThanComparable<i32> for S {
    comparison!(
        LessThanComparable<i32>,
        less,
        is_less,
        Result = bool,
        i32,
        |__lhs, __rhs| { ({ operator_lt_6((__lhs).clone(), (__rhs.read()),) }) }
    );
}
impl LessThanComparable<S> for i32 {
    comparison!(
        LessThanComparable<S>,
        less,
        is_less,
        Result = bool,
        S,
        |__lhs, __rhs| { ({ operator_lt_7((__lhs.read()), (__rhs).clone(),) }) }
    );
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
    comparison!(
        Cpp17EqualityComparable,
        equal,
        is_equal,
        EqualResult = bool,
        V,
        |__lhs, __rhs| {
            ({
                operator_eq_8({ (*__lhs.upgrade().deref()) }, {
                    (*__rhs.upgrade().deref())
                })
            })
        }
    );
}
impl NotEqualComparable for V {
    comparison!(
        NotEqualComparable,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        V,
        |__lhs, __rhs| {
            ({
                operator_ne_9({ (*__lhs.upgrade().deref()) }, {
                    (*__rhs.upgrade().deref())
                })
            })
        }
    );
}
impl LessThanComparable for V {
    comparison!(
        LessThanComparable,
        less,
        is_less,
        Result = bool,
        V,
        |__lhs, __rhs| {
            ({
                operator_lt_10({ (*__lhs.upgrade().deref()) }, {
                    (*__rhs.upgrade().deref())
                })
            })
        }
    );
}
impl GreaterThanComparable for V {
    comparison!(
        GreaterThanComparable,
        greater,
        is_greater,
        GreaterResult = bool,
        V,
        |__lhs, __rhs| {
            ({
                operator_gt_11({ (*__lhs.upgrade().deref()) }, {
                    (*__rhs.upgrade().deref())
                })
            })
        }
    );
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
