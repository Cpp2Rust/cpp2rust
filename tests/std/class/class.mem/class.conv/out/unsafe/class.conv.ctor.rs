extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
impl p1_template_constructor_from_own_type_Probe {
    pub unsafe fn new_1(&mut self, u: *mut p1_template_constructor_from_own_type_Probe) {
        (self as *mut Self).write(p1_template_constructor_from_own_type_Probe {
            value: (((*u).value) + (1)),
        });
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, Default)]
#[cpp_from(i32, new_2, value)]
pub struct p1_template_constructor_from_own_type_Probe {
    pub value: i32,
}
impl p1_template_constructor_from_own_type_Probe {
    pub unsafe fn new_2(&mut self, mut v: i32) {
        (self as *mut Self).write(p1_template_constructor_from_own_type_Probe { value: v });
    }
}
pub unsafe fn test_0() {
    let mut probe: p1_template_constructor_from_own_type_Probe = {
        let mut __v: p1_template_constructor_from_own_type_Probe =
            <p1_template_constructor_from_own_type_Probe>::zero_init();
        p1_template_constructor_from_own_type_Probe::new_2(&mut __v, { 22 });
        __v
    };
    let mut converted: p1_template_constructor_from_own_type_Probe = {
        let mut __v: p1_template_constructor_from_own_type_Probe =
            <p1_template_constructor_from_own_type_Probe>::zero_init();
        p1_template_constructor_from_own_type_Probe::new_1(&mut __v, { &mut probe });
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
