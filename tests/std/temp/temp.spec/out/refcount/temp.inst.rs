extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
#[constructor(constructor_2, LvalueRef<Const<p2_reference_does_not_instantiate_Wrapper_int_ >>)]
#[byte_size(4)]
pub struct p2_reference_does_not_instantiate_Member {
    #[offset(0)]
    pub value: i32,
}
impl p2_reference_does_not_instantiate_Member {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<p2_reference_does_not_instantiate_Wrapper_int_>>,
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
impl IsNothrowMoveConstructible for p2_reference_does_not_instantiate_Member {
    type Type = TrueType;
}
impl IsCopyConstructible for p2_reference_does_not_instantiate_Member {
    type Type = TrueType;
}
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_constructor)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[byte_size(4)]
pub struct p2_reference_does_not_instantiate_Holder {
    #[offset(0)]
    #[byte_size(4)]
    pub member: p2_reference_does_not_instantiate_Member,
}
impl p2_reference_does_not_instantiate_Holder {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p2_reference_does_not_instantiate_Holder {
    fn default() -> Self {
        {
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
pub fn test_0() {
    let mut holder: p2_reference_does_not_instantiate_Holder =
        <p2_reference_does_not_instantiate_Holder>::default();
    assert!((holder.member.value == 1));
    holder.member.value = 3;
    assert!((holder.member.value == 3));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    return 0;
}
#[derive(Clone, Copy, Default, ByteRepr, VaArg, FnPtrArg, ZeroInitialization, Destructible)]
#[byte_size(1)]
pub struct p2_reference_does_not_instantiate_Wrapper_int_;
pub fn __cpp2rust_init_globals() {}
