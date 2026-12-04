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
    PartiallyOrderedWith,
)]
#[three_way(ThreeWayComparable::three_way)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub v: i32,
}
impl ThreeWayComparable for S {
    type Category = libcc2rs::StrongOrdering;
    fn three_way(this: Ptr<Self>, o: Ptr<S>) -> libcc2rs::StrongOrdering {
        if ({ this.with(|__s| __s.v) } < { o.with(|__s| __s.v) }) {
            return (*libcc2rs::strong_ordering_less().upgrade().deref());
        }
        if ({ this.with(|__s| __s.v) } > { o.with(|__s| __s.v) }) {
            return (*libcc2rs::strong_ordering_greater().upgrade().deref());
        }
        return (*libcc2rs::strong_ordering_equal().upgrade().deref());
    }
}
impl LessThanComparable for S {
    fn less(this: Ptr<Self>, o: Ptr<Self>) -> bool {
        libcc2rs::is_lt(ThreeWayComparable::three_way(this.clone(), o.clone()))
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<S> = Rc::new(RefCell::new(S { v: 1 }));
    let b: Value<S> = Rc::new(RefCell::new(S { v: 2 }));
    assert!(libcc2rs::is_lt(
        ({ ThreeWayComparable::three_way(a.as_pointer(), b.as_pointer(),) })
    ));
    assert!(libcc2rs::is_gt(
        ({ ThreeWayComparable::three_way(b.as_pointer(), a.as_pointer(),) })
    ));
    assert!(libcc2rs::is_lteq(
        ({ ThreeWayComparable::three_way(a.as_pointer(), b.as_pointer(),) })
    ));
    assert!(libcc2rs::is_gteq(
        ({ ThreeWayComparable::three_way(b.as_pointer(), a.as_pointer(),) })
    ));
    assert!(!({ WeaklyEqualityComparableWith::equal(a.as_pointer(), b.as_pointer(),) }));
    assert!({
        let __a = libcc2rs::PartialOrdering::from(
            ({ ThreeWayComparable::three_way(a.as_pointer(), b.as_pointer()) }),
        );
        let __b = libcc2rs::PartialOrdering::from(
            ({ (*libcc2rs::strong_ordering_less().upgrade().deref()) }),
        );
        libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
            && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
            && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
    });
    return 0;
}
impl WeaklyEqualityComparableWith for S {
    fn equal(this: Ptr<Self>, o: Ptr<S>) -> bool {
        return ({ this.with(|__s| __s.v) } == { o.with(|__s| __s.v) });
    }
}
pub fn __cpp2rust_init_globals() {}
