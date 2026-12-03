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
impl ConstructibleFromUnsafe<()> for p2_reference_does_not_instantiate_Member {
    unsafe fn constructor(this: *mut Self, _: ()) {
        (&raw mut (*this).value).write(1);
    }
}
impl
    ConstructibleFromUnsafe<(
        LvalueRefUnsafe<Const<p2_reference_does_not_instantiate_Wrapper_int_>>,
    )> for p2_reference_does_not_instantiate_Member
{
    unsafe fn constructor(
        this: *mut Self,
        (_a0,): (LvalueRefUnsafe<Const<p2_reference_does_not_instantiate_Wrapper_int_>>,),
    ) {
        let _a0 = (_a0.as_ptr() as *const p2_reference_does_not_instantiate_Wrapper_int_);
        (&raw mut (*this).value).write(2);
    }
}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<p2_reference_does_not_instantiate_Wrapper_int_>,)>
    for p2_reference_does_not_instantiate_Member
{
    unsafe fn constructor(
        this: *mut Self,
        (src,): (RvalueRefUnsafe<p2_reference_does_not_instantiate_Wrapper_int_>,),
    ) {
        unsafe {
            <p2_reference_does_not_instantiate_Member as ConstructibleFromUnsafe<(
                LvalueRefUnsafe<Const<p2_reference_does_not_instantiate_Wrapper_int_>>,
            )>>::constructor(this, (src.into(),))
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
impl ConstructibleFromUnsafe<()> for p2_reference_does_not_instantiate_Holder {
    unsafe fn constructor(this: *mut Self, _: ()) {
        <p2_reference_does_not_instantiate_Member as ConstructibleFromUnsafe<()>>::constructor(
            &raw mut (*this).member,
            (),
        );
    }
}
pub unsafe fn test_0() {
    object_unsafe!(holder, p2_reference_does_not_instantiate_Holder);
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
