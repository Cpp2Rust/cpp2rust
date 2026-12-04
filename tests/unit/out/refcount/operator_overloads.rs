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
    pub fn operator_eq_1(this: Ptr<Self>, mut o: i32) -> i32 {
        return if (this.with(|__s| __s.v) == o) { 1 } else { 0 };
    }
    pub fn operator_eq_2(this: Ptr<Self>, mut o: i64) -> i32 {
        return if ((this.with(|__s| __s.v) as i64) == o) {
            2
        } else {
            0
        };
    }
    pub fn operator_eq_3(this: Ptr<Self>, mut o: f64) -> i32 {
        return if ((this.with(|__s| __s.v) as f64) == o) {
            3
        } else {
            0
        };
    }
    pub fn operator_add(this: Ptr<Self>, o: Ptr<S>) -> i32 {
        return ({ this.with(|__s| __s.v) } + { o.with(|__s| __s.v) });
    }
    pub fn operator_sub(this: Ptr<Self>, mut o: S) -> i32 {
        return (this.with(|__s| __s.v) - o.v);
    }
    pub fn operator_mul_6(this: Ptr<Self>, o: Ptr<S>) -> i32 {
        return ({ this.with(|__s| __s.v) } * { o.with(|__s| __s.v) });
    }
    pub fn operator_mul_7(this: Ptr<Self>, mut o: i32) -> i32 {
        return ((this.with(|__s| __s.v) * o) + 1);
    }
}
impl Cpp17EqualityComparable<i32> for S {
    comparison!(
        Cpp17EqualityComparable<i32>,
        equal,
        is_equal,
        EqualResult = i32,
        i32,
        |__return, __lhs, __rhs| {
            __return.write(({ S::operator_eq_1((__lhs).clone(), (__rhs.read())) }));
        },
        |__lhs, __rhs| { (({ S::operator_eq_1((__lhs).clone(), (__rhs.read()),) }) != 0) }
    );
}
impl Cpp17EqualityComparable<S> for i32 {
    comparison!(
        Cpp17EqualityComparable<S>,
        equal,
        is_equal,
        EqualResult = i32,
        S,
        |__return, __lhs, __rhs| {
            __return.write(({ operator_eq_0((__lhs.read()), { (*__rhs.upgrade().deref()) }) }));
        },
        |__lhs, __rhs| {
            (({ operator_eq_0((__lhs.read()), { (*__rhs.upgrade().deref()) }) }) != 0)
        }
    );
}
impl Cpp17EqualityComparable<i64> for S {
    comparison!(
        Cpp17EqualityComparable<i64>,
        equal,
        is_equal,
        EqualResult = i32,
        i64,
        |__return, __lhs, __rhs| {
            __return.write(({ S::operator_eq_2((__lhs).clone(), (__rhs.read())) }));
        },
        |__lhs, __rhs| { (({ S::operator_eq_2((__lhs).clone(), (__rhs.read()),) }) != 0) }
    );
}
impl Cpp17EqualityComparable<S> for i64 {
    comparison!(
        Cpp17EqualityComparable<S>,
        equal,
        is_equal,
        EqualResult = i32,
        S,
        |__return, __lhs, __rhs| {
            __return.write(({ operator_eq_1((__lhs.read()), (__rhs).clone()) }));
        },
        |__lhs, __rhs| { (({ operator_eq_1((__lhs.read()), (__rhs).clone(),) }) != 0) }
    );
}
impl Cpp17EqualityComparable<f64> for S {
    comparison!(
        Cpp17EqualityComparable<f64>,
        equal,
        is_equal,
        EqualResult = i32,
        f64,
        |__return, __lhs, __rhs| {
            __return.write(({ S::operator_eq_3((__lhs).clone(), (__rhs.read())) }));
        },
        |__lhs, __rhs| { (({ S::operator_eq_3((__lhs).clone(), (__rhs.read()),) }) != 0) }
    );
}
pub fn operator_div_2(a: Ptr<S>, b: Ptr<S>) -> i32 {
    return ({ a.with(|__s| __s.v) } / { b.with(|__s| __s.v) });
}
pub fn operator_div_3(mut a: S, mut b: i32) -> i32 {
    return ((a.v / b) + 1);
}
pub fn operator_rem_4(mut a: S, mut b: S) -> i32 {
    return (a.v % b.v);
}
pub fn operator_rem_5(a: Ptr<S>, mut b: i32) -> i32 {
    return (({ a.with(|__s| __s.v) } % { b }) + 1);
}
pub fn operator_eq_0(mut a: i32, mut b: S) -> i32 {
    return if (a == b.v) { 4 } else { 0 };
}
pub fn operator_eq_1(mut a: i64, b: Ptr<S>) -> i32 {
    return if ({ a } == { (b.with(|__s| __s.v) as i64) }) {
        5
    } else {
        0
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<S> = Rc::new(RefCell::new(S { v: 6 }));
    let t: Value<S> = Rc::new(RefCell::new(S { v: 4 }));
    assert!((({ S::operator_eq_1(s.as_pointer(), 6,) }) == 1));
    assert!((({ S::operator_eq_2(s.as_pointer(), 6_i64,) }) == 2));
    assert!((({ S::operator_eq_3(s.as_pointer(), 6_f64,) }) == 3));
    assert!((({ S::operator_eq_1(s.as_pointer(), 7,) }) == 0));
    assert!((({ S::operator_add(s.as_pointer(), t.as_pointer(),) }) == 10));
    assert!((({ S::operator_sub(s.as_pointer(), { (*t.borrow()) },) }) == 2));
    assert!((({ S::operator_mul_6(s.as_pointer(), t.as_pointer(),) }) == 24));
    assert!((({ S::operator_mul_7(s.as_pointer(), 2,) }) == 13));
    assert!((({ operator_div_2(s.as_pointer(), t.as_pointer(),) }) == 1));
    assert!((({ operator_div_3({ (*s.borrow()) }, 4,) }) == 2));
    assert!((({ operator_rem_4({ (*s.borrow()) }, { (*t.borrow()) },) }) == 2));
    assert!((({ operator_rem_5(s.as_pointer(), 4,) }) == 3));
    assert!((({ operator_eq_0(6, { (*s.borrow()) },) }) == 4));
    assert!((({ operator_eq_1(6_i64, s.as_pointer(),) }) == 5));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
