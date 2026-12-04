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
pub struct S {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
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
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s1: Value<S> = Rc::new(RefCell::new(S { a: 1, b: 2 }));
    let s2: Value<S> = Rc::new(RefCell::new(S { a: 1, b: 2 }));
    let s3: Value<S> = Rc::new(RefCell::new(S { a: 1, b: 3 }));
    assert!(({ operator_eq_0(s1.as_pointer(), s2.as_pointer(),) }));
    assert!(({ operator_ne_1(s1.as_pointer(), s3.as_pointer(),) }));
    assert!(!({ operator_eq_0(s1.as_pointer(), s3.as_pointer(),) }));
    assert!(({ operator_lt_2(s1.as_pointer(), s3.as_pointer(),) }));
    assert!(!({ operator_lt_2(s3.as_pointer(), s1.as_pointer(),) }));
    assert!((({ compare_3(s1.as_pointer(), s3.as_pointer(),) }) == -1_i32));
    assert!((({ compare_3(s3.as_pointer(), s1.as_pointer(),) }) == 1));
    assert!((({ compare_3(s1.as_pointer(), s2.as_pointer(),) }) == 0));
    return 0;
}
pub fn operator_eq_0(x: Ptr<S>, y: Ptr<S>) -> bool {
    return ({ x.with(|__s| __s.a) } == { y.with(|__s| __s.a) })
        && ({ x.with(|__s| __s.b) } == { y.with(|__s| __s.b) });
}
pub fn operator_ne_1(x: Ptr<S>, y: Ptr<S>) -> bool {
    return !({ operator_eq_0((x).clone(), (y).clone()) });
}
pub fn operator_lt_2(x: Ptr<S>, y: Ptr<S>) -> bool {
    return ({ x.with(|__s| __s.a) } < { y.with(|__s| __s.a) })
        || (({ x.with(|__s| __s.a) } == { y.with(|__s| __s.a) })
            && ({ x.with(|__s| __s.b) } < { y.with(|__s| __s.b) }));
}
pub fn compare_3(x: Ptr<S>, y: Ptr<S>) -> i32 {
    if ({ operator_lt_2((x).clone(), (y).clone()) }) {
        return -1_i32;
    }
    if ({ operator_lt_2((y).clone(), (x).clone()) }) {
        return 1;
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
