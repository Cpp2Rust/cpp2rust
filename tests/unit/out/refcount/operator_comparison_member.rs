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
    comparison!(
        Cpp17EqualityComparable,
        equal,
        is_equal,
        EqualResult = bool,
        S,
        |__lhs, __rhs| { ({ S::operator_eq((__lhs).clone(), (__rhs).clone(),) }) }
    );
}
impl NotEqualComparable for S {
    comparison!(
        NotEqualComparable,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        S,
        |__lhs, __rhs| { ({ S::operator_ne((__lhs).clone(), (__rhs).clone(),) }) }
    );
}
impl LessThanComparable for S {
    comparison!(
        LessThanComparable,
        less,
        is_less,
        Result = bool,
        S,
        |__lhs, __rhs| { ({ S::operator_lt_3((__lhs).clone(), (__rhs).clone(),) }) }
    );
}
impl GreaterThanComparable for S {
    comparison!(
        GreaterThanComparable,
        greater,
        is_greater,
        GreaterResult = bool,
        S,
        |__lhs, __rhs| { ({ S::operator_gt((__lhs).clone(), (__rhs).clone(),) }) }
    );
}
impl LessEqualComparable for S {
    comparison!(
        LessEqualComparable,
        less_equal,
        is_less_equal,
        LessEqualResult = bool,
        S,
        |__lhs, __rhs| { ({ S::operator_le((__lhs).clone(), (__rhs).clone(),) }) }
    );
}
impl GreaterEqualComparable for S {
    comparison!(
        GreaterEqualComparable,
        greater_equal,
        is_greater_equal,
        GreaterEqualResult = bool,
        S,
        |__lhs, __rhs| { ({ S::operator_ge((__lhs).clone(), (__rhs).clone(),) }) }
    );
}
impl LessThanComparable<i32> for S {
    comparison!(
        LessThanComparable<i32>,
        less,
        is_less,
        Result = bool,
        i32,
        |__lhs, __rhs| { ({ S::operator_lt_7((__lhs).clone(), (__rhs.read()),) }) }
    );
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
