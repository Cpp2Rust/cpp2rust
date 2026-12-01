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
    CppFrom,
    Destructible,
    TriviallyCopyable,
    Copyable,
    Default,
)]
#[cpp_from(i32, construct_2, value)]
#[byte_size(4)]
pub struct p1_template_constructor_from_own_type_Probe {
    #[offset(0)]
    pub value: i32,
}
pub fn test_0() {
    let probe: Value<p1_template_constructor_from_own_type_Probe> = Rc::new(RefCell::new(
        <p1_template_constructor_from_own_type_Probe>::zero_init(),
    ));
    p1_template_constructor_from_own_type_ProbeImpl::construct_2(&probe.as_pointer(), { 22 });
    let converted: Value<p1_template_constructor_from_own_type_Probe> = Rc::new(RefCell::new(
        <p1_template_constructor_from_own_type_Probe>::zero_init(),
    ));
    p1_template_constructor_from_own_type_ProbeImpl::construct_1(&converted.as_pointer(), {
        probe.as_pointer()
    });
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
pub trait p1_template_constructor_from_own_type_ProbeImpl {
    fn construct_1(&self, u: Ptr<p1_template_constructor_from_own_type_Probe>);
    fn construct_2(&self, v: i32);
}
impl p1_template_constructor_from_own_type_ProbeImpl
    for Ptr<p1_template_constructor_from_own_type_Probe>
{
    fn construct_1(&self, u: Ptr<p1_template_constructor_from_own_type_Probe>) {
        field!((*self), value).write((u.with(|__s| __s.value) + 1));
    }
    fn construct_2(&self, mut v: i32) {
        field!((*self), value).write(v);
    }
}
pub fn __cpp2rust_init_globals() {}
