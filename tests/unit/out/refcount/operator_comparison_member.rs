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
    pub fn operator_lt_7(this: Ptr<Self>, mut o: i32) -> bool {
        return (this.with(|__s| __s.v) < o);
    }
}
impl LessThanComparable for S {
    fn less(this: Ptr<Self>, o: Ptr<S>) -> bool {
        return ({ this.with(|__s| __s.v) } < { o.with(|__s| __s.v) });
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
    assert!(({ WeaklyEqualityComparableWith::equal(a.as_pointer(), c.as_pointer(),) }));
    assert!(({ WeaklyEqualityComparableWith::not_equal(a.as_pointer(), b.as_pointer(),) }));
    assert!(({ LessThanComparable::less(a.as_pointer(), b.as_pointer(),) }));
    assert!(({ PartiallyOrderedWith::greater(b.as_pointer(), a.as_pointer(),) }));
    assert!(({ PartiallyOrderedWith::less_equal(a.as_pointer(), c.as_pointer(),) }));
    assert!(({ PartiallyOrderedWith::greater_equal(a.as_pointer(), c.as_pointer(),) }));
    assert!(!({ LessThanComparable::less(b.as_pointer(), a.as_pointer(),) }));
    assert!(({ S::operator_lt_7(a.as_pointer(), 5,) }));
    return 0;
}
impl PartiallyOrderedWith for S {
    fn greater(this: Ptr<Self>, o: Ptr<S>) -> bool {
        return ({ this.with(|__s| __s.v) } > { o.with(|__s| __s.v) });
    }
    fn less_equal(this: Ptr<Self>, o: Ptr<S>) -> bool {
        return ({ this.with(|__s| __s.v) } <= { o.with(|__s| __s.v) });
    }
    fn greater_equal(this: Ptr<Self>, o: Ptr<S>) -> bool {
        return ({ this.with(|__s| __s.v) } >= { o.with(|__s| __s.v) });
    }
    fn less(lhs: Ptr<Self>, rhs: Ptr<Self>) -> bool {
        <Self as LessThanComparable>::less(lhs, rhs)
    }
}
impl WeaklyEqualityComparableWith for S {
    fn equal(this: Ptr<Self>, o: Ptr<S>) -> bool {
        return ({ this.with(|__s| __s.v) } == { o.with(|__s| __s.v) });
    }
    fn not_equal(this: Ptr<Self>, o: Ptr<S>) -> bool {
        return ({ this.with(|__s| __s.v) } != { o.with(|__s| __s.v) });
    }
}
pub fn __cpp2rust_init_globals() {}
