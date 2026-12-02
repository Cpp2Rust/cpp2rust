extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct p2_reference_does_not_instantiate_Member {
    pub value: i32,
}
impl p2_reference_does_not_instantiate_Member {
    pub unsafe fn construct_1(&mut self) {
        (&raw mut self.value).write(1);
    }
    pub unsafe fn construct_2(
        &mut self,
        _a0: *const p2_reference_does_not_instantiate_Wrapper_int_,
    ) {
        (&raw mut self.value).write(2);
    }
}
impl DefaultConstructibleUnsafe for p2_reference_does_not_instantiate_Member {
    unsafe fn default_constructor(&mut self) {
        unsafe {
            p2_reference_does_not_instantiate_Member::construct_1(&mut *self);
        }
    }
}
impl Default for p2_reference_does_not_instantiate_Member {
    fn default() -> Self {
        unsafe { p2_reference_does_not_instantiate_Member { value: 1 } }
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, MemberwiseUnsafe, Default)]
#[memberwise(move_constructor)]
pub struct p2_reference_does_not_instantiate_Holder {
    pub member: p2_reference_does_not_instantiate_Member,
}
impl p2_reference_does_not_instantiate_Holder {
    pub unsafe fn construct_1(&mut self) {
        p2_reference_does_not_instantiate_Member::construct_1(&mut self.member);
    }
}
impl DefaultConstructibleUnsafe for p2_reference_does_not_instantiate_Holder {
    unsafe fn default_constructor(&mut self) {
        unsafe {
            p2_reference_does_not_instantiate_Holder::construct_1(&mut *self);
        }
    }
}
pub unsafe fn test_0() {
    let mut holder: p2_reference_does_not_instantiate_Holder =
        <p2_reference_does_not_instantiate_Holder>::zero_init();
    p2_reference_does_not_instantiate_Holder::construct_1(&mut holder);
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
    (unsafe { test_0() });
    return 0;
}
#[derive(Clone, Copy, Default, VaArg, FnPtrArg)]
pub struct p2_reference_does_not_instantiate_Wrapper_int_;
pub unsafe fn __cpp2rust_init_globals() {}
