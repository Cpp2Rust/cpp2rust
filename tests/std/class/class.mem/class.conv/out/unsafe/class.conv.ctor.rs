extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
impl p1_template_constructor_from_own_type_Probe {
    pub unsafe fn construct_1(&mut self, u: *mut p1_template_constructor_from_own_type_Probe) {
        (&raw mut self.value).write((((*u).value) + (1)));
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    Default,
)]
#[cpp_from(i32, construct_2, value)]
pub struct p1_template_constructor_from_own_type_Probe {
    pub value: i32,
}
impl p1_template_constructor_from_own_type_Probe {
    pub unsafe fn construct_2(&mut self, mut v: i32) {
        (&raw mut self.value).write(v);
    }
}
pub unsafe fn test_0() {
    let mut probe: p1_template_constructor_from_own_type_Probe = {
        let mut __v: p1_template_constructor_from_own_type_Probe =
            <p1_template_constructor_from_own_type_Probe>::zero_init();
        p1_template_constructor_from_own_type_Probe::construct_2(&mut __v, { 22 });
        __v
    };
    let mut converted: p1_template_constructor_from_own_type_Probe = {
        let mut __v: p1_template_constructor_from_own_type_Probe =
            <p1_template_constructor_from_own_type_Probe>::zero_init();
        p1_template_constructor_from_own_type_Probe::construct_1(&mut __v, { &mut probe });
        __v
    };
    assert!(((converted.value) == (23)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    (unsafe { test_0() });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
