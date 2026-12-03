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
impl S {
    pub fn operator_cmp(this: Ptr<Self>, o: Ptr<S>) -> std::cmp::Ordering {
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
impl CppLess for S {
    fn less(__lhs: Ptr<Self>, __rhs: Ptr<Self>) -> bool {
        S::operator_cmp(__lhs.clone(), __rhs.clone()) == std::cmp::Ordering::Less
    }
}
impl CppEq for S {
    fn equal(__lhs: Ptr<Self>, __rhs: Ptr<Self>) -> bool {
        S::operator_eq(__lhs.clone(), __rhs.clone())
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<S> = Rc::new(RefCell::new(S { v: 1 }));
    let b: Value<S> = Rc::new(RefCell::new(S { v: 2 }));
    assert!(({ S::operator_cmp(a.as_pointer(), b.as_pointer(),) }) == std::cmp::Ordering::Less);
    assert!(({ S::operator_cmp(b.as_pointer(), a.as_pointer(),) }) == std::cmp::Ordering::Greater);
    assert!(({ S::operator_cmp(a.as_pointer(), b.as_pointer(),) }) != std::cmp::Ordering::Greater);
    assert!(({ S::operator_cmp(b.as_pointer(), a.as_pointer(),) }) != std::cmp::Ordering::Less);
    assert!(!({ S::operator_eq(a.as_pointer(), b.as_pointer(),) }));
    assert!(
        ({ S::operator_cmp(a.as_pointer(), b.as_pointer(),) })
            == ({ (*libcc2rs::strong_ordering_less().upgrade().deref()) })
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
