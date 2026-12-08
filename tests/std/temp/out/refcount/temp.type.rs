extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p2_6_pointer_to_member_argument_HasTwoInts {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub second: i32,
}
impl IsNothrowMoveConstructible for p2_6_pointer_to_member_argument_HasTwoInts {
    type Type = TrueType;
}
impl IsCopyConstructible for p2_6_pointer_to_member_argument_HasTwoInts {
    type Type = TrueType;
}
thread_local!(
    pub static count_0: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct p2_6_pointer_to_member_argument_CountsPerMember_refp2_6_pointer_to_member_argument_HasTwoInts_first_
{}
impl IsNothrowMoveConstructible for p2_6_pointer_to_member_argument_CountsPerMember_refp2_6_pointer_to_member_argument_HasTwoInts_first_ { type Type = TrueType; }
impl IsCopyConstructible for p2_6_pointer_to_member_argument_CountsPerMember_refp2_6_pointer_to_member_argument_HasTwoInts_first_ { type Type = TrueType; }
thread_local!(
    pub static count_1: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct p2_6_pointer_to_member_argument_CountsPerMember_refp2_6_pointer_to_member_argument_HasTwoInts_second_
{}
impl IsNothrowMoveConstructible for p2_6_pointer_to_member_argument_CountsPerMember_refp2_6_pointer_to_member_argument_HasTwoInts_second_ { type Type = TrueType; }
impl IsCopyConstructible for p2_6_pointer_to_member_argument_CountsPerMember_refp2_6_pointer_to_member_argument_HasTwoInts_second_ { type Type = TrueType; }
thread_local!(
    pub static count_2: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct p2_6_pointer_to_member_argument_CountsPerMember_nullptr_ {}
impl IsNothrowMoveConstructible for p2_6_pointer_to_member_argument_CountsPerMember_nullptr_ {
    type Type = TrueType;
}
impl IsCopyConstructible for p2_6_pointer_to_member_argument_CountsPerMember_nullptr_ {
    type Type = TrueType;
}
pub fn test_3() {
    (*count_0.with(Value::clone).borrow_mut()).prefix_inc();
    assert!((count_0.with(|rc| *rc.borrow()) == 1));
    assert!((count_1.with(|rc| *rc.borrow()) == 0));
    assert!((count_2.with(|rc| *rc.borrow()) == 0));
    count_1.with(|rc| *rc.borrow_mut() += 2);
    assert!((count_0.with(|rc| *rc.borrow()) == 1));
    assert!((count_1.with(|rc| *rc.borrow()) == 2));
    assert!((count_2.with(|rc| *rc.borrow()) == 0));
    count_2.with(|rc| *rc.borrow_mut() += 3);
    assert!((count_0.with(|rc| *rc.borrow()) == 1));
    assert!((count_1.with(|rc| *rc.borrow()) == 2));
    assert!((count_2.with(|rc| *rc.borrow()) == 3));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_3() });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = count_0.with(|_| ());
    let _ = count_1.with(|_| ());
    let _ = count_2.with(|_| ());
}
