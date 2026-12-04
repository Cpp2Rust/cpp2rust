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
impl LessThanComparable for S {
    fn less(a: Ptr<S>, b: Ptr<S>) -> bool {
        return ({ a.with(|__s| __s.v) } < { b.with(|__s| __s.v) });
    }
}
pub fn operator_lt_0(a: Ptr<S>, mut b: i32) -> bool {
    return ({ a.with(|__s| __s.v) } < { b });
}
pub fn operator_lt_1(mut a: i32, b: Ptr<S>) -> bool {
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
impl LessThanComparable for V {
    fn less(a: Ptr<Self>, b: Ptr<Self>) -> bool {
        operator_lt_3(a.read(), b.read())
    }
}
pub fn operator_eq_4(mut a: V, mut b: V) -> bool {
    return (a.v == b.v);
}
pub fn operator_ne_2(mut a: V, mut b: V) -> bool {
    return (a.v != b.v);
}
pub fn operator_lt_3(mut a: V, mut b: V) -> bool {
    return (a.v < b.v);
}
pub fn operator_gt_5(mut a: V, mut b: V) -> bool {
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
    assert!(({ operator_eq_4(x, z,) }));
    assert!(({ operator_ne_2(x, y,) }));
    assert!(({ operator_lt_3(x, y,) }));
    assert!(({ operator_gt_5(y, x,) }));
    assert!(!({ operator_lt_3(y, x,) }));
    let a: Value<S> = Rc::new(RefCell::new(S { v: 1 }));
    let b: Value<S> = Rc::new(RefCell::new(S { v: 2 }));
    let c: Value<S> = Rc::new(RefCell::new(S { v: 1 }));
    assert!(({ WeaklyEqualityComparableWith::equal(a.as_pointer(), c.as_pointer(),) }));
    assert!(({ WeaklyEqualityComparableWith::not_equal(a.as_pointer(), b.as_pointer(),) }));
    assert!(({ LessThanComparable::less(a.as_pointer(), b.as_pointer(),) }));
    assert!(({ PartiallyOrderedWith::greater(b.as_pointer(), a.as_pointer(),) }));
    assert!(({ PartiallyOrderedWith::less_equal(a.as_pointer(), c.as_pointer(),) }));
    assert!(({ PartiallyOrderedWith::greater_equal(a.as_pointer(), c.as_pointer(),) }));
    assert!(!({ LessThanComparable::less(b.as_pointer(), a.as_pointer(),) }));
    assert!(({ operator_lt_0(a.as_pointer(), 5,) }));
    assert!(({ operator_lt_1(0, a.as_pointer(),) }));
    return 0;
}
impl PartiallyOrderedWith for S {
    fn less(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        <Self as LessThanComparable>::less(lhs, rhs)
    }
    fn greater(a: Ptr<S>, b: Ptr<S>) -> bool {
        return ({ a.with(|__s| __s.v) } > { b.with(|__s| __s.v) });
    }
    fn less_equal(a: Ptr<S>, b: Ptr<S>) -> bool {
        return ({ a.with(|__s| __s.v) } <= { b.with(|__s| __s.v) });
    }
    fn greater_equal(a: Ptr<S>, b: Ptr<S>) -> bool {
        return ({ a.with(|__s| __s.v) } >= { b.with(|__s| __s.v) });
    }
}
impl WeaklyEqualityComparableWith for S {
    fn equal(a: Ptr<S>, b: Ptr<S>) -> bool {
        return ({ a.with(|__s| __s.v) } == { b.with(|__s| __s.v) });
    }
    fn not_equal(a: Ptr<S>, b: Ptr<S>) -> bool {
        return ({ a.with(|__s| __s.v) } != { b.with(|__s| __s.v) });
    }
}
impl WeaklyEqualityComparableWith for V {
    fn not_equal(a: Ptr<Self>, b: Ptr<Self>) -> bool {
        operator_ne_2(a.read(), b.read())
    }
    fn equal(a: Ptr<Self>, b: Ptr<Self>) -> bool {
        operator_eq_4(a.read(), b.read())
    }
}
pub fn __cpp2rust_init_globals() {}
