extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
impl p1_template_constructor_from_own_type_Probe {}
#[derive(Copy, Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, CppFrom, Default)]
#[cpp_from(i32, new_2, value)]
#[byte_size(4)]
pub struct p1_template_constructor_from_own_type_Probe {
    #[offset(0)]
    pub value: i32,
}
pub fn test_0() {
    let probe: Value<p1_template_constructor_from_own_type_Probe> = Rc::new(RefCell::new({
        let __v: Value<p1_template_constructor_from_own_type_Probe> = Rc::new(RefCell::new(
            <p1_template_constructor_from_own_type_Probe>::zero_init(),
        ));
        p1_template_constructor_from_own_type_ProbeImpl::new_2(&__v.as_pointer(), { 22 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let mut converted: p1_template_constructor_from_own_type_Probe = {
        let __v: Value<p1_template_constructor_from_own_type_Probe> = Rc::new(RefCell::new(
            <p1_template_constructor_from_own_type_Probe>::zero_init(),
        ));
        p1_template_constructor_from_own_type_ProbeImpl::new_1(&__v.as_pointer(), {
            probe.as_pointer()
        });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((converted.value == 23));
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
    fn new_1(&self, u: Ptr<p1_template_constructor_from_own_type_Probe>);
    fn new_2(&self, v: i32);
}
impl p1_template_constructor_from_own_type_ProbeImpl
    for Ptr<p1_template_constructor_from_own_type_Probe>
{
    fn new_1(&self, u: Ptr<p1_template_constructor_from_own_type_Probe>) {
        self.write(p1_template_constructor_from_own_type_Probe {
            value: (u.with(|__s| __s.value) + 1),
        });
    }
    fn new_2(&self, mut v: i32) {
        self.write(p1_template_constructor_from_own_type_Probe { value: v });
    }
}
pub fn __cpp2rust_init_globals() {}
