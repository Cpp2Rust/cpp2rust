#![feature(arbitrary_self_types)]
extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static stock_0: Value<i32> = Rc::new(RefCell::new(100));
);
pub fn minimum_1() -> i32 {
    return 50;
}
pub type anon_2 = u32;
pub const anon_2_reserve: anon_2 = 30;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct p7_1_function_body_names_later_member_HasLaterMembers {
    #[offset(0)]
    pub stock: i32,
}
impl p7_1_function_body_names_later_member_HasLaterMembers {
    pub fn take(self: LvalueRef<Self>, mut amount: i32) -> i32 {
        let this = self.as_pointer();
        {
            field!(this, stock).with_mut(|__v| *__v = *__v - amount)
        };
        return ((this.with(|__s| __s.stock) + ({ this.clone().bind_lvalue_const().minimum() }))
            + (anon_2_reserve as i32));
    }
    pub fn minimum(self: LvalueRef<Const<Self>>) -> i32 {
        let this = self.as_pointer();
        return 2;
    }
    pub fn constructor_1(self: Ptr<Self>) {
        self.write(<Self as Default>::default());
    }
}
impl Default for p7_1_function_body_names_later_member_HasLaterMembers {
    fn default() -> Self {
        { p7_1_function_body_names_later_member_HasLaterMembers { stock: 9 } }
    }
}
pub fn test_3() {
    let object: Value<p7_1_function_body_names_later_member_HasLaterMembers> = Rc::new(
        RefCell::new(<p7_1_function_body_names_later_member_HasLaterMembers>::default()),
    );
    assert!((({ object.as_pointer().bind_lvalue().take(3,) }) == 38));
    assert!(({ (*object.borrow()).stock } == 6));
    assert!((stock_0.with(|rc| *rc.borrow()) == 100));
}
thread_local!(
    pub static step_4: Value<i32> = Rc::new(RefCell::new(100));
);
thread_local!(
    pub static step_5: Value<i32> = Rc::new(RefCell::new(4));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct p7_2_default_argument_names_later_member_HasLaterStaticStep {
    #[offset(0)]
    pub total: i32,
}
impl p7_2_default_argument_names_later_member_HasLaterStaticStep {
    pub fn advance(self: LvalueRef<Self>, mut amount: i32) -> i32 {
        let this = self.as_pointer();
        {
            field!(this, total).with_mut(|__v| *__v = *__v + amount)
        };
        return this.with(|__s| __s.total);
    }
    pub fn constructor_1(self: Ptr<Self>) {
        self.write(<Self as Default>::default());
    }
}
impl Default for p7_2_default_argument_names_later_member_HasLaterStaticStep {
    fn default() -> Self {
        { p7_2_default_argument_names_later_member_HasLaterStaticStep { total: 1 } }
    }
}
pub fn test_6() {
    let object: Value<p7_2_default_argument_names_later_member_HasLaterStaticStep> = Rc::new(
        RefCell::new(<p7_2_default_argument_names_later_member_HasLaterStaticStep>::default()),
    );
    assert!(
        (({
            object
                .as_pointer()
                .bind_lvalue()
                .advance(step_5.with(|rc| *rc.borrow()))
        }) == 5)
    );
    assert!((({ object.as_pointer().bind_lvalue().advance(2,) }) == 7));
    assert!((step_4.with(|rc| *rc.borrow()) == 100));
}
thread_local!(
    pub static member_calls_7: Value<i32> = Rc::new(RefCell::new(0_i32));
);
thread_local!(
    pub static base_8: Value<i32> = Rc::new(RefCell::new(100));
);
pub fn scaled_9(mut amount: i32) -> i32 {
    return (amount * 1000);
}
thread_local!(
    pub static base_10: Value<i32> = Rc::new(RefCell::new(4));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct p7_5_default_member_initializer_names_later_member_HasLaterInitializerOperands {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub second: i32,
}
impl p7_5_default_member_initializer_names_later_member_HasLaterInitializerOperands {
    pub fn scaled(self: LvalueRef<Const<Self>>, mut amount: i32) -> i32 {
        let this = self.as_pointer();
        (*member_calls_7.with(Value::clone).borrow_mut()).prefix_inc();
        return (amount * 10);
    }
    pub fn constructor_1(self: Ptr<Self>) {
        field!(self, first).write((base_10.with(|rc| *rc.borrow()) + 1));
        field!(self, second).write(
            ({
                self.clone()
                    .bind_lvalue_const()
                    .scaled(self.with(|__s| __s.first))
            }),
        );
    }
}
pub fn test_11() {
    object!(object, p7_5_default_member_initializer_names_later_member_HasLaterInitializerOperands::constructor_1());
    assert!(({ (*object.borrow()).first } == 5));
    assert!(({ (*object.borrow()).second } == 50));
    assert!((member_calls_7.with(|rc| *rc.borrow()) == 1));
    assert!((base_8.with(|rc| *rc.borrow()) == 100));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_3() });
    ({ test_6() });
    ({ test_11() });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = stock_0.with(|_| ());
    let _ = step_4.with(|_| ());
    let _ = step_5.with(|_| ());
    let _ = member_calls_7.with(|_| ());
    let _ = base_8.with(|_| ());
    let _ = base_10.with(|_| ());
}
