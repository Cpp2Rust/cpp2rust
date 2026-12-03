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
    pub fn operator_not(this: Ptr<Self>) -> bool {
        return (this.with(|__s| __s.v) == 0);
    }
    pub fn operator_and(this: Ptr<Self>, o: Ptr<S>) -> bool {
        return (this.with(|__s| __s.v) != 0) && (o.with(|__s| __s.v) != 0);
    }
    pub fn operator_or(this: Ptr<Self>, o: Ptr<S>) -> bool {
        return (this.with(|__s| __s.v) != 0) || (o.with(|__s| __s.v) != 0);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let t: Value<S> = Rc::new(RefCell::new(S { v: 1 }));
    let f: Value<S> = Rc::new(RefCell::new(S { v: 0 }));
    assert!(({ S::operator_not(f.as_pointer(),) }));
    assert!(!({ S::operator_not(t.as_pointer(),) }));
    assert!(({ S::operator_and(t.as_pointer(), t.as_pointer(),) }));
    assert!(!({ S::operator_and(t.as_pointer(), f.as_pointer(),) }));
    assert!(({ S::operator_or(t.as_pointer(), f.as_pointer(),) }));
    assert!(!({ S::operator_or(f.as_pointer(), f.as_pointer(),) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
