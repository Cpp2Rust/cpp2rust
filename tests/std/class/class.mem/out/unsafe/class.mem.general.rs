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
pub static mut stock_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 100 });
pub unsafe fn minimum_1() -> i32 {
    return 50;
}
pub type anon_2 = u32;
pub const anon_2_reserve: anon_2 = 30;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct p7_1_function_body_names_later_member_HasLaterMembers {
    pub stock: i32,
}
impl p7_1_function_body_names_later_member_HasLaterMembers {
    pub unsafe fn take(self: LvalueRef<Self>, mut amount: i32) -> i32 {
        let this = (self.as_ptr() as *mut p7_1_function_body_names_later_member_HasLaterMembers);
        (*this).stock -= amount;
        return ((((*this).stock) + ((this).cast_const().bind_lvalue_const().minimum()))
            + (anon_2_reserve as i32));
    }
    pub unsafe fn minimum(self: LvalueRef<Const<Self>>) -> i32 {
        let this = (self.as_ptr() as *const p7_1_function_body_names_later_member_HasLaterMembers);
        return 2;
    }
    pub unsafe fn constructor_1(self: *mut Self) {
        self.write(<Self as Default>::default());
    }
}
impl Default for p7_1_function_body_names_later_member_HasLaterMembers {
    fn default() -> Self {
        unsafe { p7_1_function_body_names_later_member_HasLaterMembers { stock: 9 } }
    }
}
pub unsafe fn test_3() {
    let mut object: p7_1_function_body_names_later_member_HasLaterMembers =
        <p7_1_function_body_names_later_member_HasLaterMembers>::default();
    assert!((((&raw mut object).bind_lvalue().take(3,)) == (38)));
    assert!(((object.stock) == (6)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut stock_0)) == (100)));
}
pub static mut step_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 100 });
pub static mut step_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 4 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct p7_2_default_argument_names_later_member_HasLaterStaticStep {
    pub total: i32,
}
impl p7_2_default_argument_names_later_member_HasLaterStaticStep {
    pub unsafe fn advance(self: LvalueRef<Self>, mut amount: i32) -> i32 {
        let this =
            (self.as_ptr() as *mut p7_2_default_argument_names_later_member_HasLaterStaticStep);
        (*this).total += amount;
        return (*this).total;
    }
    pub unsafe fn constructor_1(self: *mut Self) {
        self.write(<Self as Default>::default());
    }
}
impl Default for p7_2_default_argument_names_later_member_HasLaterStaticStep {
    fn default() -> Self {
        unsafe { p7_2_default_argument_names_later_member_HasLaterStaticStep { total: 1 } }
    }
}
pub unsafe fn test_6() {
    let mut object: p7_2_default_argument_names_later_member_HasLaterStaticStep =
        <p7_2_default_argument_names_later_member_HasLaterStaticStep>::default();
    assert!(
        (((&raw mut object)
            .bind_lvalue()
            .advance((*std::cell::LazyCell::force_mut(&mut *&raw mut step_5)),))
            == (5))
    );
    assert!((((&raw mut object).bind_lvalue().advance(2,)) == (7)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut step_4)) == (100)));
}
pub static mut member_calls_7: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut base_8: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 100 });
pub unsafe fn scaled_9(mut amount: i32) -> i32 {
    return ((amount) * (1000));
}
pub static mut base_10: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 4 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct p7_5_default_member_initializer_names_later_member_HasLaterInitializerOperands {
    pub first: i32,
    pub second: i32,
}
impl p7_5_default_member_initializer_names_later_member_HasLaterInitializerOperands {
    pub unsafe fn scaled(self: LvalueRef<Const<Self>>, mut amount: i32) -> i32 {
        let this = (self.as_ptr() as *const p7_5_default_member_initializer_names_later_member_HasLaterInitializerOperands );
        (*std::cell::LazyCell::force_mut(&mut *&raw mut member_calls_7)).prefix_inc();
        return ((amount) * (10));
    }
    pub unsafe fn constructor_1(self: *mut Self) {
        (&raw mut (*self).first)
            .write(((*std::cell::LazyCell::force_mut(&mut *&raw mut base_10)) + (1)));
        (&raw mut (*self).second).write(
            ({
                let _amount: i32 = (*self).first;
                (self).cast_const().bind_lvalue_const().scaled(_amount)
            }),
        );
    }
}
pub unsafe fn test_11() {
    object!(object, p7_5_default_member_initializer_names_later_member_HasLaterInitializerOperands::constructor_1());
    assert!(((object.first) == (5)));
    assert!(((object.second) == (50)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut member_calls_7)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut base_8)) == (100)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_3();
    test_6();
    test_11();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const stock_0);
    std::cell::LazyCell::force(&*&raw const step_4);
    std::cell::LazyCell::force(&*&raw const step_5);
    std::cell::LazyCell::force(&*&raw const member_calls_7);
    std::cell::LazyCell::force(&*&raw const base_8);
    std::cell::LazyCell::force(&*&raw const base_10);
}
