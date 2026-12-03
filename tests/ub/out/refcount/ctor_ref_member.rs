extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CppFrom,
    DefaultConstructible,
    TriviallyCopyable,
    Default,
)]
#[cpp_from(i32, construct, ptr)]
#[byte_size(8)]
pub struct S {
    #[offset(0)]
    #[byte_size(8)]
    pub r: Ptr<i32>,
}
impl S {
    pub fn construct(this: Ptr<Self>, x: Ptr<i32>) {
        field!(this, r).write((x).clone());
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(s, S, |s| {
        let __tmp_0: Value<i32> = Rc::new(RefCell::new(5));
        S::construct(s.clone(), __tmp_0.as_pointer())
    });
    assert!((({ (*s.borrow()).r.clone() }.read()) == 5));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
