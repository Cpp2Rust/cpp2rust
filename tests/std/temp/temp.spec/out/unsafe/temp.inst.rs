#![feature(arbitrary_self_types, arbitrary_self_types_pointers)]
#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct p2_reference_does_not_instantiate_Member {
    pub value: i32,
}
impl p2_reference_does_not_instantiate_Member {
    pub unsafe fn constructor_1(self: *mut Self) {
        self.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        self: *mut Self,
        _a0: LvalueRef<Const<p2_reference_does_not_instantiate_Wrapper_int_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const p2_reference_does_not_instantiate_Wrapper_int_);
        (&raw mut (*self).value).write(2);
    }
}
impl Default for p2_reference_does_not_instantiate_Member {
    fn default() -> Self {
        unsafe { p2_reference_does_not_instantiate_Member { value: 1 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct p2_reference_does_not_instantiate_Holder {
    pub member: p2_reference_does_not_instantiate_Member,
}
impl p2_reference_does_not_instantiate_Holder {
    pub unsafe fn constructor_1(self: *mut Self) {
        self.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(
        self: *mut Self,
        _a0: RvalueRef<p2_reference_does_not_instantiate_Holder>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut p2_reference_does_not_instantiate_Holder);
        (&raw mut (*self).member).write((*_a0).member);
    }
}
impl Default for p2_reference_does_not_instantiate_Holder {
    fn default() -> Self {
        unsafe {
            p2_reference_does_not_instantiate_Holder {
                member: <p2_reference_does_not_instantiate_Member>::default(),
            }
        }
    }
}
pub unsafe fn test_0() {
    let mut holder: p2_reference_does_not_instantiate_Holder =
        <p2_reference_does_not_instantiate_Holder>::default();
    assert!(((holder.member.value) == (1)));
    holder.member.value = 3;
    assert!(((holder.member.value) == (3)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_0();
    return 0;
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct p2_reference_does_not_instantiate_Wrapper_int_;
pub unsafe fn __cpp2rust_init_globals() {}
