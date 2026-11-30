extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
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
)]
#[cpp_from(i32, construct, value)]
pub struct p1_default_member_initializer_names_object_Holder {
    pub self_: *mut p1_default_member_initializer_names_object_Holder,
    pub value: i32,
}
impl p1_default_member_initializer_names_object_Holder {
    pub unsafe fn construct(&mut self, mut value: i32) {
        (&raw mut self.self_)
            .write((self as *mut p1_default_member_initializer_names_object_Holder));
        (&raw mut self.value).write(value);
        assert!(((self.self_) == (self as *mut p1_default_member_initializer_names_object_Holder)));
        assert!((((*self.self_).value) == (value)));
    }
}
impl Default for p1_default_member_initializer_names_object_Holder {
    fn default() -> Self {
        unsafe { <p1_default_member_initializer_names_object_Holder>::zero_init() }
    }
}
pub unsafe fn test_0() {
    let mut holder: p1_default_member_initializer_names_object_Holder = {
        let mut __v: p1_default_member_initializer_names_object_Holder =
            <p1_default_member_initializer_names_object_Holder>::zero_init();
        p1_default_member_initializer_names_object_Holder::construct(&mut __v, { 4 });
        __v
    };
    assert!(((holder.value) == (4)));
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
#[cpp_from(i32, construct, value)]
pub struct p1_mem_initializer_names_object_Holder {
    pub self_: *mut p1_mem_initializer_names_object_Holder,
    pub value: i32,
}
impl p1_mem_initializer_names_object_Holder {
    pub unsafe fn construct(&mut self, mut value: i32) {
        (&raw mut self.self_).write((self as *mut p1_mem_initializer_names_object_Holder));
        (&raw mut self.value).write(value);
        assert!(((self.self_) == (self as *mut p1_mem_initializer_names_object_Holder)));
        (*self.self_).value += 1;
        assert!(((self.value) == ((value) + (1))));
    }
}
pub unsafe fn test_1() {
    let mut holder: p1_mem_initializer_names_object_Holder = {
        let mut __v: p1_mem_initializer_names_object_Holder =
            <p1_mem_initializer_names_object_Holder>::zero_init();
        p1_mem_initializer_names_object_Holder::construct(&mut __v, { 4 });
        __v
    };
    assert!(((holder.value) == (5)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    (unsafe { test_0() });
    (unsafe { test_1() });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
