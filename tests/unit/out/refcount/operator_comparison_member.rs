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
impl S {
    pub fn operator_eq(this: Ptr<Self>, o: Ptr<S>) -> bool {
        return ({ this.with(|__s| __s.v) } == { o.with(|__s| __s.v) });
    }
    pub fn operator_ne(this: Ptr<Self>, o: Ptr<S>) -> bool {
        return ({ this.with(|__s| __s.v) } != { o.with(|__s| __s.v) });
    }
    pub fn operator_lt_3(this: Ptr<Self>, o: Ptr<S>) -> bool {
        return ({ this.with(|__s| __s.v) } < { o.with(|__s| __s.v) });
    }
    pub fn operator_gt(this: Ptr<Self>, o: Ptr<S>) -> bool {
        return ({ this.with(|__s| __s.v) } > { o.with(|__s| __s.v) });
    }
    pub fn operator_le(this: Ptr<Self>, o: Ptr<S>) -> bool {
        return ({ this.with(|__s| __s.v) } <= { o.with(|__s| __s.v) });
    }
    pub fn operator_ge(this: Ptr<Self>, o: Ptr<S>) -> bool {
        return ({ this.with(|__s| __s.v) } >= { o.with(|__s| __s.v) });
    }
    pub fn operator_lt_7(this: Ptr<Self>, mut o: i32) -> bool {
        return (this.with(|__s| __s.v) < o);
    }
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
        __return.write(({ S::operator_eq((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_equal(__lhs: LvalueRef<Const<S>>, __rhs: LvalueRef<Const<S>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ S::operator_eq((__lhs).clone(), (__rhs).clone()) });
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
        __return.write(({ S::operator_ne((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_not_equal(__lhs: LvalueRef<Const<S>>, __rhs: LvalueRef<Const<S>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ S::operator_ne((__lhs).clone(), (__rhs).clone()) });
    }
}
impl LessThanComparable for S {
    type Result = bool;
    fn less(__return: Ptr<Self::Result>, __lhs: LvalueRef<Const<S>>, __rhs: LvalueRef<Const<S>>) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ S::operator_lt_3((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_less(__lhs: LvalueRef<Const<S>>, __rhs: LvalueRef<Const<S>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ S::operator_lt_3((__lhs).clone(), (__rhs).clone()) });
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
        __return.write(({ S::operator_lt_3((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_less(__lhs: LvalueRef<Const<S>>, __rhs: LvalueRef<Const<S>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ S::operator_lt_3((__lhs).clone(), (__rhs).clone()) });
    }
    type GreaterResult = bool;
    fn greater(
        __return: Ptr<Self::GreaterResult>,
        __lhs: LvalueRef<Const<S>>,
        __rhs: LvalueRef<Const<S>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ S::operator_gt((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_greater(__lhs: LvalueRef<Const<S>>, __rhs: LvalueRef<Const<S>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ S::operator_gt((__lhs).clone(), (__rhs).clone()) });
    }
    type LessEqualResult = bool;
    fn less_equal(
        __return: Ptr<Self::LessEqualResult>,
        __lhs: LvalueRef<Const<S>>,
        __rhs: LvalueRef<Const<S>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ S::operator_le((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_less_equal(__lhs: LvalueRef<Const<S>>, __rhs: LvalueRef<Const<S>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ S::operator_le((__lhs).clone(), (__rhs).clone()) });
    }
    type GreaterEqualResult = bool;
    fn greater_equal(
        __return: Ptr<Self::GreaterEqualResult>,
        __lhs: LvalueRef<Const<S>>,
        __rhs: LvalueRef<Const<S>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return.write(({ S::operator_ge((__lhs).clone(), (__rhs).clone()) }));
    }
    fn is_greater_equal(__lhs: LvalueRef<Const<S>>, __rhs: LvalueRef<Const<S>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ S::operator_ge((__lhs).clone(), (__rhs).clone()) });
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<S> = Rc::new(RefCell::new(S { v: 1 }));
    let b: Value<S> = Rc::new(RefCell::new(S { v: 2 }));
    let c: Value<S> = Rc::new(RefCell::new(S { v: 1 }));
    assert!(({ S::operator_eq(a.as_pointer(), c.as_pointer(),) }));
    assert!(({ S::operator_ne(a.as_pointer(), b.as_pointer(),) }));
    assert!(({ S::operator_lt_3(a.as_pointer(), b.as_pointer(),) }));
    assert!(({ S::operator_gt(b.as_pointer(), a.as_pointer(),) }));
    assert!(({ S::operator_le(a.as_pointer(), c.as_pointer(),) }));
    assert!(({ S::operator_ge(a.as_pointer(), c.as_pointer(),) }));
    assert!(!({ S::operator_lt_3(b.as_pointer(), a.as_pointer(),) }));
    assert!(({ S::operator_lt_7(a.as_pointer(), 5,) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
