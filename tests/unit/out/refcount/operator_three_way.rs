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
    pub fn operator_cmp(this: Ptr<Self>, o: Ptr<S>) -> libcc2rs::StrongOrdering {
        if ({ this.with(|__s| __s.v) } < { o.with(|__s| __s.v) }) {
            return (*libcc2rs::strong_ordering_less().upgrade().deref());
        }
        if ({ this.with(|__s| __s.v) } > { o.with(|__s| __s.v) }) {
            return (*libcc2rs::strong_ordering_greater().upgrade().deref());
        }
        return (*libcc2rs::strong_ordering_equal().upgrade().deref());
    }
    pub fn operator_eq(this: Ptr<Self>, o: Ptr<S>) -> bool {
        return ({ this.with(|__s| __s.v) } == { o.with(|__s| __s.v) });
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
impl WeaklyEqualityComparableWith for S {
    comparison!(
        WeaklyEqualityComparableWith,
        not_equal,
        is_not_equal,
        NotEqualResult = bool,
        S,
        |__lhs, __rhs| { !({ S::operator_eq((__lhs).clone(), (__rhs).clone(),) }) }
    );
}
impl LessThanComparable for S {
    comparison!(
        LessThanComparable,
        less,
        is_less,
        Result = bool,
        S,
        |__lhs, __rhs| {
            libcc2rs::is_lt(({ S::operator_cmp((__lhs).clone(), (__rhs).clone()) }))
        }
    );
}
impl PartiallyOrderedWith for S {
    comparison!(
        PartiallyOrderedWith,
        less,
        is_less,
        LessResult = bool,
        S,
        |__lhs, __rhs| {
            libcc2rs::is_lt(({ S::operator_cmp((__lhs).clone(), (__rhs).clone()) }))
        }
    );
    comparison!(
        PartiallyOrderedWith,
        greater,
        is_greater,
        GreaterResult = bool,
        S,
        |__lhs, __rhs| {
            libcc2rs::is_gt(({ S::operator_cmp((__lhs).clone(), (__rhs).clone()) }))
        }
    );
    comparison!(
        PartiallyOrderedWith,
        less_equal,
        is_less_equal,
        LessEqualResult = bool,
        S,
        |__lhs, __rhs| {
            libcc2rs::is_lteq(({ S::operator_cmp((__lhs).clone(), (__rhs).clone()) }))
        }
    );
    comparison!(
        PartiallyOrderedWith,
        greater_equal,
        is_greater_equal,
        GreaterEqualResult = bool,
        S,
        |__lhs, __rhs| {
            libcc2rs::is_gteq(({ S::operator_cmp((__lhs).clone(), (__rhs).clone()) }))
        }
    );
}
impl ThreeWayComparable for S {
    comparison!(
        ThreeWayComparable,
        three_way,
        Category = libcc2rs::StrongOrdering,
        |__lhs, __rhs| { ({ S::operator_cmp((__lhs).clone(), (__rhs).clone(),) }) }
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<S> = Rc::new(RefCell::new(S { v: 1 }));
    let b: Value<S> = Rc::new(RefCell::new(S { v: 2 }));
    assert!(libcc2rs::is_lt(
        ({ S::operator_cmp(a.as_pointer(), b.as_pointer(),) })
    ));
    assert!(libcc2rs::is_gt(
        ({ S::operator_cmp(b.as_pointer(), a.as_pointer(),) })
    ));
    assert!(libcc2rs::is_lteq(
        ({ S::operator_cmp(a.as_pointer(), b.as_pointer(),) })
    ));
    assert!(libcc2rs::is_gteq(
        ({ S::operator_cmp(b.as_pointer(), a.as_pointer(),) })
    ));
    assert!(!({ S::operator_eq(a.as_pointer(), b.as_pointer(),) }));
    assert!({
        let __a =
            libcc2rs::PartialOrdering::from(({ S::operator_cmp(a.as_pointer(), b.as_pointer()) }));
        let __b = libcc2rs::PartialOrdering::from(
            ({ (*libcc2rs::strong_ordering_less().upgrade().deref()) }),
        );
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
