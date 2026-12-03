extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
impl p1_template_constructor_from_own_type_Probe {
    pub fn construct_1(this: Ptr<Self>, u: Ptr<p1_template_constructor_from_own_type_Probe>) {
        field!(this, value).write((u.with(|__s| __s.value) + 1));
    }
}
#[derive(
    Copy,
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
#[cpp_from(i32, construct_2, value)]
#[byte_size(4)]
pub struct p1_template_constructor_from_own_type_Probe {
    #[offset(0)]
    pub value: i32,
}
impl p1_template_constructor_from_own_type_Probe {
    pub fn construct_2(this: Ptr<Self>, mut v: i32) {
        field!(this, value).write(v);
    }
}
pub fn test_0() {
    object!(
        probe,
        p1_template_constructor_from_own_type_Probe::construct_2(22)
    );
    object!(
        converted,
        p1_template_constructor_from_own_type_Probe::construct_1(probe.as_pointer())
    );
    assert!(({ (*converted.borrow()).value } == 23));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
