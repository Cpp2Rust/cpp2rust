#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut balance_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 50;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut balance_0))
        });
        __static
    }
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
pub struct p1_member_hides_namespace_variable_HasBalance {
    pub balance: i32,
}
impl p1_member_hides_namespace_variable_HasBalance {
    pub unsafe fn deposit(this: *mut Self, mut amount: i32) -> i32 {
        (*this).balance += amount;
        return (*this).balance;
    }
    pub unsafe fn deposit_globally(this: *mut Self, mut amount: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut balance_0)) += amount;
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut balance_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p1_member_hides_namespace_variable_HasBalance {
    fn default() -> Self {
        unsafe { p1_member_hides_namespace_variable_HasBalance { balance: 7 } }
    }
}
pub unsafe fn test_1() {
    let mut object: p1_member_hides_namespace_variable_HasBalance =
        <p1_member_hides_namespace_variable_HasBalance>::default();
    assert!(
        ((p1_member_hides_namespace_variable_HasBalance::deposit(&raw mut object, 3,)) == (10))
    );
    assert!(((object.balance) == (10)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut balance_0)) == (50)));
    assert!(
        ((p1_member_hides_namespace_variable_HasBalance::deposit_globally(&raw mut object, 4,))
            == (54))
    );
    assert!(((object.balance) == (10)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut balance_0)) == (54)));
}
pub static mut initial_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 100;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut initial_2))
        });
        __static
    }
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
pub struct p1_out_of_class_definition_is_in_class_scope_HasStaticTotal {
    pub held: i32,
}
impl p1_out_of_class_definition_is_in_class_scope_HasStaticTotal {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p1_out_of_class_definition_is_in_class_scope_HasStaticTotal {
    fn default() -> Self {
        unsafe { p1_out_of_class_definition_is_in_class_scope_HasStaticTotal { held: 1 } }
    }
}
pub static mut initial_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 6;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut initial_3))
        });
        __static
    }
});
pub static mut total_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut initial_3)) + (1));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut total_4))
        });
        __static
    }
});
impl p1_out_of_class_definition_is_in_class_scope_HasStaticTotal {
    pub unsafe fn add(this: *mut Self, mut amount: i32) -> i32 {
        (*this).held += amount;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut total_4)) +=
            (*std::cell::LazyCell::force_mut(&mut *&raw mut initial_3));
        return (*this).held;
    }
}
pub unsafe fn test_5() {
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut total_4)) == (7)));
    let mut object: p1_out_of_class_definition_is_in_class_scope_HasStaticTotal =
        <p1_out_of_class_definition_is_in_class_scope_HasStaticTotal>::default();
    assert!(
        ((p1_out_of_class_definition_is_in_class_scope_HasStaticTotal::add(&raw mut object, 4,))
            == (5))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut total_4)) == (13)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut initial_3)) == (6)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut initial_2)) == (100)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_1();
    test_5();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const balance_0);
    std::cell::LazyCell::force(&*&raw const initial_2);
    std::cell::LazyCell::force(&*&raw const initial_3);
    std::cell::LazyCell::force(&*&raw const total_4);
}
