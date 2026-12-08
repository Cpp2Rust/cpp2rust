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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
#[constructor(constructor_2, LvalueRef<Const<p2_reference_does_not_instantiate_Wrapper_int_ >>)]
pub struct p2_reference_does_not_instantiate_Member {
    pub value: i32,
}
impl p2_reference_does_not_instantiate_Member {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<p2_reference_does_not_instantiate_Wrapper_int_>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const p2_reference_does_not_instantiate_Wrapper_int_);
        (&raw mut (*this).value).write(2);
    }
}
impl Default for p2_reference_does_not_instantiate_Member {
    fn default() -> Self {
        unsafe { p2_reference_does_not_instantiate_Member { value: 1 } }
    }
}
impl IsNothrowMoveConstructible for p2_reference_does_not_instantiate_Member {
    type Type = TrueType;
}
impl IsCopyConstructible for p2_reference_does_not_instantiate_Member {
    type Type = TrueType;
}
#[repr(C)]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_constructor)]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct p2_reference_does_not_instantiate_Holder {
    pub member: p2_reference_does_not_instantiate_Member,
}
impl p2_reference_does_not_instantiate_Holder {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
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
impl IsNothrowMoveConstructible for p2_reference_does_not_instantiate_Holder {
    type Type = TrueType;
}
impl IsCopyConstructible for p2_reference_does_not_instantiate_Holder {
    type Type = FalseType;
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
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible)]
pub struct p2_reference_does_not_instantiate_Wrapper_int_;
pub unsafe fn __cpp2rust_init_globals() {}
