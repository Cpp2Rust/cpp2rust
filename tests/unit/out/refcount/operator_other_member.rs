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
#[byte_size(1)]
pub struct Static {}
impl Static {
    pub fn operator_call(mut a: i32, mut b: i32) -> i32 {
        return (a * b);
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
#[conversion_function(to_i32, LvalueRef<Const<S >>, i32 )]
#[conversion_function(to_bool, LvalueRef<Const<S >>, bool , explicit)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub v: i32,
}
impl S {
    pub fn operator_call_1(this: Ptr<Self>) -> i32 {
        return this.with(|__s| __s.v);
    }
    pub fn operator_call_2(this: Ptr<Self>, mut a: i32) -> i32 {
        return (this.with(|__s| __s.v) + a);
    }
    pub fn operator_call_3(this: Ptr<Self>, mut a: i32, mut b: i32) -> i32 {
        return ((this.with(|__s| __s.v) + a) + b);
    }
    pub fn operator_comma(this: Ptr<Self>, o: Ptr<S>) -> S {
        return S {
            v: ({ (this.with(|__s| __s.v) * 10) } + { o.with(|__s| __s.v) }),
        };
    }
    pub fn to_i32(this: Ptr<Self>) -> i32 {
        return this.with(|__s| __s.v);
    }
    pub fn to_bool(this: Ptr<Self>) -> bool {
        return (this.with(|__s| __s.v) != 0);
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
        __return
            .write(({ ({ S::to_i32((__lhs).clone()) }) } == { ({ S::to_i32((__rhs).clone()) }) }));
    }
    fn is_equal(__lhs: LvalueRef<Const<S>>, __rhs: LvalueRef<Const<S>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ ({ S::to_i32((__lhs).clone()) }) } == { ({ S::to_i32((__rhs).clone()) }) });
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
        __return
            .write(({ ({ S::to_i32((__lhs).clone()) }) } != { ({ S::to_i32((__rhs).clone()) }) }));
    }
    fn is_not_equal(__lhs: LvalueRef<Const<S>>, __rhs: LvalueRef<Const<S>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ ({ S::to_i32((__lhs).clone()) }) } != { ({ S::to_i32((__rhs).clone()) }) });
    }
}
impl LessThanComparable for S {
    type Result = bool;
    fn less(__return: Ptr<Self::Result>, __lhs: LvalueRef<Const<S>>, __rhs: LvalueRef<Const<S>>) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return
            .write(({ ({ S::to_i32((__lhs).clone()) }) } < { ({ S::to_i32((__rhs).clone()) }) }));
    }
    fn is_less(__lhs: LvalueRef<Const<S>>, __rhs: LvalueRef<Const<S>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ ({ S::to_i32((__lhs).clone()) }) } < { ({ S::to_i32((__rhs).clone()) }) });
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
        __return
            .write(({ ({ S::to_i32((__lhs).clone()) }) } < { ({ S::to_i32((__rhs).clone()) }) }));
    }
    fn is_less(__lhs: LvalueRef<Const<S>>, __rhs: LvalueRef<Const<S>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ ({ S::to_i32((__lhs).clone()) }) } < { ({ S::to_i32((__rhs).clone()) }) });
    }
    type GreaterResult = bool;
    fn greater(
        __return: Ptr<Self::GreaterResult>,
        __lhs: LvalueRef<Const<S>>,
        __rhs: LvalueRef<Const<S>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return
            .write(({ ({ S::to_i32((__lhs).clone()) }) } > { ({ S::to_i32((__rhs).clone()) }) }));
    }
    fn is_greater(__lhs: LvalueRef<Const<S>>, __rhs: LvalueRef<Const<S>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ ({ S::to_i32((__lhs).clone()) }) } > { ({ S::to_i32((__rhs).clone()) }) });
    }
    type LessEqualResult = bool;
    fn less_equal(
        __return: Ptr<Self::LessEqualResult>,
        __lhs: LvalueRef<Const<S>>,
        __rhs: LvalueRef<Const<S>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return
            .write(({ ({ S::to_i32((__lhs).clone()) }) } <= { ({ S::to_i32((__rhs).clone()) }) }));
    }
    fn is_less_equal(__lhs: LvalueRef<Const<S>>, __rhs: LvalueRef<Const<S>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ ({ S::to_i32((__lhs).clone()) }) } <= { ({ S::to_i32((__rhs).clone()) }) });
    }
    type GreaterEqualResult = bool;
    fn greater_equal(
        __return: Ptr<Self::GreaterEqualResult>,
        __lhs: LvalueRef<Const<S>>,
        __rhs: LvalueRef<Const<S>>,
    ) {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        __return
            .write(({ ({ S::to_i32((__lhs).clone()) }) } >= { ({ S::to_i32((__rhs).clone()) }) }));
    }
    fn is_greater_equal(__lhs: LvalueRef<Const<S>>, __rhs: LvalueRef<Const<S>>) -> bool {
        let __lhs = __lhs.as_pointer();
        let __rhs = __rhs.as_pointer();
        return ({ ({ S::to_i32((__lhs).clone()) }) } >= { ({ S::to_i32((__rhs).clone()) }) });
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<S> = Rc::new(RefCell::new(S { v: 3 }));
    let t: Value<S> = Rc::new(RefCell::new(S { v: 4 }));
    assert!((({ S::operator_call_1(s.as_pointer(),) }) == 3));
    assert!((({ S::operator_call_2(s.as_pointer(), 1,) }) == 4));
    assert!((({ S::operator_call_3(s.as_pointer(), 1, 2,) }) == 6));
    assert!(({ ({ S::operator_comma(s.as_pointer(), t.as_pointer(),) }).v } == 34));
    let mut i: i32 = ({ S::to_i32(s.as_pointer()) });
    assert!((i == 3));
    assert!(((({ S::to_i32(s.as_pointer(),) }) + 1) == 4));
    if ({ S::to_bool(s.as_pointer()) }) {
        assert!(({ S::to_bool(s.as_pointer(),) }));
    } else {
        assert!(false);
    }
    let z: Value<S> = Rc::new(RefCell::new(S { v: 0 }));
    assert!(({ S::to_bool(s.as_pointer(),) }));
    assert!(!({ S::to_bool(z.as_pointer(),) }));
    assert!(({ S::to_bool(s.as_pointer(),) }) && (!({ S::to_bool(z.as_pointer(),) })));
    let st: Value<Static> = Rc::new(RefCell::new(<Static>::default()));
    assert!((({ Static::operator_call(6, 7,) }) == 42));
    assert!((({ S::operator_call_1(Rc::new(RefCell::new(S { v: 5 })).as_pointer(),) }) == 5));
    assert!((({ S::operator_call_3(Rc::new(RefCell::new(S { v: 5 })).as_pointer(), 1, 1,) }) == 7));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
