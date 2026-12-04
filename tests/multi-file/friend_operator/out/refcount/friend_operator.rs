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
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s1: Value<S> = Rc::new(RefCell::new(S { a: 1, b: 2 }));
    let s2: Value<S> = Rc::new(RefCell::new(S { a: 1, b: 2 }));
    let s3: Value<S> = Rc::new(RefCell::new(S { a: 1, b: 3 }));
    assert!(({ WeaklyEqualityComparableWith::equal(s1.as_pointer(), s2.as_pointer(),) }));
    assert!(({ WeaklyEqualityComparableWith::not_equal(s1.as_pointer(), s3.as_pointer(),) }));
    assert!(!({ WeaklyEqualityComparableWith::equal(s1.as_pointer(), s3.as_pointer(),) }));
    assert!(({ LessThanComparable::less(s1.as_pointer(), s3.as_pointer(),) }));
    assert!(!({ LessThanComparable::less(s3.as_pointer(), s1.as_pointer(),) }));
    assert!((({ compare_0(s1.as_pointer(), s3.as_pointer(),) }) == -1_i32));
    assert!((({ compare_0(s3.as_pointer(), s1.as_pointer(),) }) == 1));
    assert!((({ compare_0(s1.as_pointer(), s2.as_pointer(),) }) == 0));
    return 0;
}
impl LessThanComparable for S {
    fn less(x: Ptr<S>, y: Ptr<S>) -> bool {
        return ({ x.with(|__s| __s.a) } < { y.with(|__s| __s.a) })
            || (({ x.with(|__s| __s.a) } == { y.with(|__s| __s.a) })
                && ({ x.with(|__s| __s.b) } < { y.with(|__s| __s.b) }));
    }
}
pub fn compare_0(x: Ptr<S>, y: Ptr<S>) -> i32 {
    if ({ LessThanComparable::less((x).clone(), (y).clone()) }) {
        return -1_i32;
    }
    if ({ LessThanComparable::less((y).clone(), (x).clone()) }) {
        return 1;
    }
    return 0;
}
impl WeaklyEqualityComparableWith for S {
    fn equal(x: Ptr<S>, y: Ptr<S>) -> bool {
        return ({ x.with(|__s| __s.a) } == { y.with(|__s| __s.a) })
            && ({ x.with(|__s| __s.b) } == { y.with(|__s| __s.b) });
    }
    fn not_equal(x: Ptr<S>, y: Ptr<S>) -> bool {
        return !({ WeaklyEqualityComparableWith::equal((x).clone(), (y).clone()) });
    }
}
pub fn __cpp2rust_init_globals() {}
