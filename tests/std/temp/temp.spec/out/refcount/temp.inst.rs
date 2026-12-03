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
    TriviallyCopyable,
    Conversions,
)]
#[conversions(copy, move)]
#[constructor(
    explicit,
    const_lvalue_ref(p2_reference_does_not_instantiate_Wrapper_int_)
)]
#[byte_size(4)]
pub struct p2_reference_does_not_instantiate_Member {
    #[offset(0)]
    pub value: i32,
}
impl ConstructibleFrom<()> for p2_reference_does_not_instantiate_Member {
    fn constructor(this: Ptr<Self>, _: ()) {
        field!(this, value).write(1);
    }
}
impl ConstructibleFrom<(LvalueRef<Const<p2_reference_does_not_instantiate_Wrapper_int_>>,)>
    for p2_reference_does_not_instantiate_Member
{
    fn constructor(
        this: Ptr<Self>,
        (_a0,): (LvalueRef<Const<p2_reference_does_not_instantiate_Wrapper_int_>>,),
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, value).write(2);
    }
}
impl Default for p2_reference_does_not_instantiate_Member {
    fn default() -> Self {
        { p2_reference_does_not_instantiate_Member { value: 1 } }
    }
}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, Destructible, Memberwise, Default)]
#[memberwise(move_constructor)]
#[derive(Conversions)]
#[conversions(move)]
#[byte_size(4)]
pub struct p2_reference_does_not_instantiate_Holder {
    #[offset(0)]
    #[byte_size(4)]
    pub member: p2_reference_does_not_instantiate_Member,
}
impl ConstructibleFrom<()> for p2_reference_does_not_instantiate_Holder {
    fn constructor(this: Ptr<Self>, _: ()) {
        <p2_reference_does_not_instantiate_Member as ConstructibleFrom<()>>::constructor(
            field_ptr!(this, member),
            (),
        );
    }
}
pub fn test_0() {
    object!(holder, p2_reference_does_not_instantiate_Holder);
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
impl libcc2rs::overload::Conversions for p2_reference_does_not_instantiate_Wrapper_int_ {
    fn table() -> libcc2rs::overload::Table<AnyPtr> {
        libcc2rs::overload::Table {
            id: ::std::any::TypeId::of::<p2_reference_does_not_instantiate_Wrapper_int_>(),
            name: "p2_reference_does_not_instantiate_Wrapper_int_",
            arithmetic: None,
            storage: || Ptr::alloc(p2_reference_does_not_instantiate_Wrapper_int_).to_any(),
            release: |ptr| {
                ptr.downcast::<p2_reference_does_not_instantiate_Wrapper_int_>()
                    .delete()
            },
            copy: |_, _| {},
            move_from: |_, _| {},
            constructors: vec![],
            conversion_functions: vec![],
        }
    }
}
pub fn __cpp2rust_init_globals() {}
