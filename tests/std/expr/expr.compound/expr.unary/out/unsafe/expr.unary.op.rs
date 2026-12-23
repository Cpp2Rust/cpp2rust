#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut shared_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 3 });
pub static mut calls_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p3_2_static_member_is_ordinary_pointer_HasStaticMembers {
    __empty: u8,
}
impl p3_2_static_member_is_ordinary_pointer_HasStaticMembers {
    pub unsafe fn run() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_1)).prefix_inc();
    }
}
pub unsafe fn test_2() {
    let mut object_pointer: *mut i32 =
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut shared_0)) as *mut i32);
    assert!(((*object_pointer) == (3)));
    (*object_pointer) = 4;
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut shared_0)) == (4)));
    let mut function_pointer: Option<unsafe fn()> =
        (Some(p3_2_static_member_is_ordinary_pointer_HasStaticMembers::run as unsafe fn()));
    (function_pointer).unwrap()();
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_1)) == (1)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p3_2_explicit_object_member_is_ordinary_pointer_HasExplicitObjectMember {
    pub base: i32,
}
impl p3_2_explicit_object_member_is_ordinary_pointer_HasExplicitObjectMember {
    pub unsafe fn add(
        self_: LvalueRef<
            Const<p3_2_explicit_object_member_is_ordinary_pointer_HasExplicitObjectMember>,
        >,
        mut amount: i32,
    ) -> i32 {
        let self_ = (self_.as_ptr()
            as *const p3_2_explicit_object_member_is_ordinary_pointer_HasExplicitObjectMember);
        return (((*self_).base) + (amount));
    }
}
pub unsafe fn test_3() {
    let mut function_pointer: Option<
        unsafe fn(
            LvalueRef<
                Const<p3_2_explicit_object_member_is_ordinary_pointer_HasExplicitObjectMember>,
            >,
            i32,
        ) -> i32,
    > = (Some(
        p3_2_explicit_object_member_is_ordinary_pointer_HasExplicitObjectMember::add
            as unsafe fn(
                LvalueRef<
                    Const<p3_2_explicit_object_member_is_ordinary_pointer_HasExplicitObjectMember>,
                >,
                i32,
            ) -> i32,
    ));
    let mut object: p3_2_explicit_object_member_is_ordinary_pointer_HasExplicitObjectMember =
        p3_2_explicit_object_member_is_ordinary_pointer_HasExplicitObjectMember { base: 3 };
    assert!((((function_pointer).unwrap()(LvalueRef::bind(&object), 4,)) == (7)));
    object.base = 5;
    assert!((((function_pointer).unwrap()(LvalueRef::bind(&object), 1,)) == (6)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p4_parenthesized_qualified_id_is_object_pointer_TakesAddressOfOwnMember {
    pub value: i32,
}
impl p4_parenthesized_qualified_id_is_object_pointer_TakesAddressOfOwnMember {
    pub unsafe fn parenthesized(this: LvalueRef<Self>) -> *mut i32 {
        let this = (this.as_ptr()
            as *mut p4_parenthesized_qualified_id_is_object_pointer_TakesAddressOfOwnMember);
        return (&mut ((*this).value) as *mut i32);
    }
    pub unsafe fn unqualified(this: LvalueRef<Self>) -> *mut i32 {
        let this = (this.as_ptr()
            as *mut p4_parenthesized_qualified_id_is_object_pointer_TakesAddressOfOwnMember);
        return (&mut (*this).value as *mut i32);
    }
}
pub unsafe fn test_4() {
    let mut first: p4_parenthesized_qualified_id_is_object_pointer_TakesAddressOfOwnMember =
        p4_parenthesized_qualified_id_is_object_pointer_TakesAddressOfOwnMember { value: 3 };
    let mut second: p4_parenthesized_qualified_id_is_object_pointer_TakesAddressOfOwnMember =
        p4_parenthesized_qualified_id_is_object_pointer_TakesAddressOfOwnMember { value: 4 };
    let mut p: *mut i32 =
        p4_parenthesized_qualified_id_is_object_pointer_TakesAddressOfOwnMember::parenthesized(
            LvalueRef::bind(&raw mut first),
        );
    assert!(((p) == (&mut first.value as *mut i32)));
    (*p) = 5;
    assert!(((first.value) == (5)));
    assert!(((second.value) == (4)));
    let mut q: *mut i32 =
        p4_parenthesized_qualified_id_is_object_pointer_TakesAddressOfOwnMember::unqualified(
            LvalueRef::bind(&raw mut second),
        );
    assert!(((q) == (&mut second.value as *mut i32)));
    (*q) = 6;
    assert!(((first.value) == (5)));
    assert!(((second.value) == (6)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_2();
    test_3();
    test_4();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const shared_0);
    std::cell::LazyCell::force(&*&raw const calls_1);
}
