extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct p2_reference_does_not_instantiate_Member {
    #[offset(0)]
    pub value: i32,
}
impl DefaultConstructible for p2_reference_does_not_instantiate_Member {
    fn default_constructor(this: &Ptr<Self>) {
        field!((*this), value).write(1);
    }
}
impl Default for p2_reference_does_not_instantiate_Member {
    fn default() -> Self {
        { p2_reference_does_not_instantiate_Member { value: 1 } }
    }
}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, Destructible, Memberwise, Default)]
#[memberwise(move_constructor)]
#[byte_size(4)]
pub struct p2_reference_does_not_instantiate_Holder {
    #[offset(0)]
    #[byte_size(4)]
    pub member: p2_reference_does_not_instantiate_Member,
}
impl DefaultConstructible for p2_reference_does_not_instantiate_Holder {
    fn default_constructor(this: &Ptr<Self>) {
        DefaultConstructible::default_constructor(&field_ptr!(this, member));
    }
}
pub fn test_0() {
    let holder: Value<p2_reference_does_not_instantiate_Holder> = Rc::new(RefCell::new(
        <p2_reference_does_not_instantiate_Holder>::zero_init(),
    ));
    DefaultConstructible::default_constructor(&holder.as_pointer());
    assert!(({ (*holder.borrow()).member.value } == 1));
    (*holder.borrow_mut()).member.value = 3;
    assert!(({ (*holder.borrow()).member.value } == 3));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    return 0;
}
#[derive(Clone, Copy, Default, ByteRepr, VaArg, FnPtrArg)]
#[byte_size(1)]
pub struct p2_reference_does_not_instantiate_Wrapper_int_;
pub trait p2_reference_does_not_instantiate_MemberImpl {
    fn construct_1(&self, _a0: Ptr<p2_reference_does_not_instantiate_Wrapper_int_>);
}
impl p2_reference_does_not_instantiate_MemberImpl
    for Ptr<p2_reference_does_not_instantiate_Member>
{
    fn construct_1(&self, _a0: Ptr<p2_reference_does_not_instantiate_Wrapper_int_>) {
        field!((*self), value).write(2);
    }
}
pub fn __cpp2rust_init_globals() {}
