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
)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub v: i32,
}
impl CppLess for S {
    fn less(__lhs: Ptr<Self>, __rhs: Ptr<Self>) -> bool {
        operator_lt_0(__lhs.clone(), __rhs.clone())
    }
}
impl WeaklyEqualityComparableWith for S {
    fn equal(this: Ptr<Self>, __rhs: Ptr<Self>) -> bool {
        let a: Ptr<S> = this.clone().clone();
        let b: Ptr<S> = __rhs.clone();
        return ({ a.with(|__s| __s.v) } == { b.with(|__s| __s.v) });
    }
}
pub fn operator_ne_1(a: Ptr<S>, b: Ptr<S>) -> bool {
    return ({ a.with(|__s| __s.v) } != { b.with(|__s| __s.v) });
}
pub fn operator_lt_0(a: Ptr<S>, b: Ptr<S>) -> bool {
    return ({ a.with(|__s| __s.v) } < { b.with(|__s| __s.v) });
}
pub fn operator_gt_2(a: Ptr<S>, b: Ptr<S>) -> bool {
    return ({ a.with(|__s| __s.v) } > { b.with(|__s| __s.v) });
}
pub fn operator_le_3(a: Ptr<S>, b: Ptr<S>) -> bool {
    return ({ a.with(|__s| __s.v) } <= { b.with(|__s| __s.v) });
}
pub fn operator_ge_4(a: Ptr<S>, b: Ptr<S>) -> bool {
    return ({ a.with(|__s| __s.v) } >= { b.with(|__s| __s.v) });
}
pub fn operator_lt_5(a: Ptr<S>, mut b: i32) -> bool {
    return ({ a.with(|__s| __s.v) } < { b });
}
pub fn operator_lt_6(mut a: i32, b: Ptr<S>) -> bool {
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
)]
#[byte_size(4)]
pub struct V {
    #[offset(0)]
    pub v: i32,
}
impl CppLess for V {
    fn less(__lhs: Ptr<Self>, __rhs: Ptr<Self>) -> bool {
        operator_lt_7(__lhs.read(), __rhs.read())
    }
}
impl WeaklyEqualityComparableWith for V {
    fn equal(this: Ptr<Self>, __rhs: Ptr<Self>) -> bool {
        operator_eq_8(this.clone().read(), __rhs.read())
    }
}
pub fn operator_eq_8(mut a: V, mut b: V) -> bool {
    return (a.v == b.v);
}
pub fn operator_ne_9(mut a: V, mut b: V) -> bool {
    return (a.v != b.v);
}
pub fn operator_lt_7(mut a: V, mut b: V) -> bool {
    return (a.v < b.v);
}
pub fn operator_gt_10(mut a: V, mut b: V) -> bool {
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
    assert!(({ operator_lt_7(x, y,) }));
    assert!(({ operator_gt_10(y, x,) }));
    assert!(!({ operator_lt_7(y, x,) }));
    let a: Value<S> = Rc::new(RefCell::new(S { v: 1 }));
    let b: Value<S> = Rc::new(RefCell::new(S { v: 2 }));
    let c: Value<S> = Rc::new(RefCell::new(S { v: 1 }));
    assert!(({ WeaklyEqualityComparableWith::equal(a.as_pointer(), c.as_pointer(),) }));
    assert!(({ operator_ne_1(a.as_pointer(), b.as_pointer(),) }));
    assert!(({ operator_lt_0(a.as_pointer(), b.as_pointer(),) }));
    assert!(({ operator_gt_2(b.as_pointer(), a.as_pointer(),) }));
    assert!(({ operator_le_3(a.as_pointer(), c.as_pointer(),) }));
    assert!(({ operator_ge_4(a.as_pointer(), c.as_pointer(),) }));
    assert!(!({ operator_lt_0(b.as_pointer(), a.as_pointer(),) }));
    assert!(({ operator_lt_5(a.as_pointer(), 5,) }));
    assert!(({ operator_lt_6(0, a.as_pointer(),) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
