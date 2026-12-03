extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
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
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyCopyableUnsafe,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct p7_1_function_body_names_later_member_HasLaterMembers {
    pub stock: i32,
}
impl p7_1_function_body_names_later_member_HasLaterMembers {
    pub unsafe fn take(this: *mut Self, mut amount: i32) -> i32 {
        (*this).stock -= amount;
        return ((((*this).stock)
            + (unsafe {
                p7_1_function_body_names_later_member_HasLaterMembers::minimum((this).cast_const())
            }))
            + (anon_2_reserve as i32));
    }
    pub unsafe fn minimum(this: *const Self) -> i32 {
        return 2;
    }
}
impl ConstructibleFromUnsafe<()> for p7_1_function_body_names_later_member_HasLaterMembers {
    unsafe fn constructor(this: *mut Self, _: ()) {
        (&raw mut (*this).stock).write(9);
    }
}
impl Default for p7_1_function_body_names_later_member_HasLaterMembers {
    fn default() -> Self {
        unsafe { p7_1_function_body_names_later_member_HasLaterMembers { stock: 9 } }
    }
}
pub unsafe fn test_3() {
    object_unsafe!(
        object,
        p7_1_function_body_names_later_member_HasLaterMembers
    );
    assert!(
        ((unsafe {
            p7_1_function_body_names_later_member_HasLaterMembers::take(&raw mut object, 3)
        }) == (38))
    );
    assert!(((object.stock) == (6)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut stock_0)) == (100)));
}
pub static mut step_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 100 });
pub static mut step_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 4 });
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyCopyableUnsafe,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct p7_2_default_argument_names_later_member_HasLaterStaticStep {
    pub total: i32,
}
impl p7_2_default_argument_names_later_member_HasLaterStaticStep {
    pub unsafe fn advance(this: *mut Self, mut amount: i32) -> i32 {
        (*this).total += amount;
        return (*this).total;
    }
}
impl ConstructibleFromUnsafe<()> for p7_2_default_argument_names_later_member_HasLaterStaticStep {
    unsafe fn constructor(this: *mut Self, _: ()) {
        (&raw mut (*this).total).write(1);
    }
}
impl Default for p7_2_default_argument_names_later_member_HasLaterStaticStep {
    fn default() -> Self {
        unsafe { p7_2_default_argument_names_later_member_HasLaterStaticStep { total: 1 } }
    }
}
pub unsafe fn test_6() {
    object_unsafe!(
        object,
        p7_2_default_argument_names_later_member_HasLaterStaticStep
    );
    assert!(
        ((unsafe {
            p7_2_default_argument_names_later_member_HasLaterStaticStep::advance(
                &raw mut object,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut step_5)),
            )
        }) == (5))
    );
    assert!(
        ((unsafe {
            p7_2_default_argument_names_later_member_HasLaterStaticStep::advance(&raw mut object, 2)
        }) == (7))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut step_4)) == (100)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    (unsafe { test_3() });
    (unsafe { test_6() });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const stock_0);
    std::cell::LazyCell::force(&*&raw const step_4);
    std::cell::LazyCell::force(&*&raw const step_5);
}
