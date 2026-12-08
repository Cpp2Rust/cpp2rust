#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, i32)]
pub struct p1_default_member_initializer_names_object_Holder {
    pub self_: *mut p1_default_member_initializer_names_object_Holder,
    pub value: i32,
}
impl p1_default_member_initializer_names_object_Holder {
    pub unsafe fn constructor_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).self_).write(this);
        (&raw mut (*this).value).write(value);
        assert!((((*this).self_) == (this)));
        assert!((((*(*this).self_).value) == (value)));
    }
}
impl IsNothrowMoveConstructible for p1_default_member_initializer_names_object_Holder {
    type Type = TrueType;
}
impl IsCopyConstructible for p1_default_member_initializer_names_object_Holder {
    type Type = TrueType;
}
pub unsafe fn test_0() {
    object!(
        holder,
        p1_default_member_initializer_names_object_Holder::constructor_1(4)
    );
    assert!(((holder.value) == (4)));
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, i32)]
pub struct p1_mem_initializer_names_object_Holder {
    pub self_: *mut p1_mem_initializer_names_object_Holder,
    pub value: i32,
}
impl p1_mem_initializer_names_object_Holder {
    pub unsafe fn constructor_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).self_).write(this);
        (&raw mut (*this).value).write(value);
        assert!((((*this).self_) == (this)));
        (*(*this).self_).value += 1;
        assert!((((*this).value) == ((value) + (1))));
    }
}
impl IsNothrowMoveConstructible for p1_mem_initializer_names_object_Holder {
    type Type = TrueType;
}
impl IsCopyConstructible for p1_mem_initializer_names_object_Holder {
    type Type = TrueType;
}
pub unsafe fn test_1() {
    object!(
        holder,
        p1_mem_initializer_names_object_Holder::constructor_1(4)
    );
    assert!(((holder.value) == (5)));
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_this_is_a_copy_of_the_pointer_Node {
    pub value: i32,
    pub next: *mut p1_this_is_a_copy_of_the_pointer_Node,
}
impl p1_this_is_a_copy_of_the_pointer_Node {
    pub unsafe fn advance(
        this: *mut Self,
        cursor: *mut *mut p1_this_is_a_copy_of_the_pointer_Node,
    ) -> i32 {
        (*cursor) = (*this).next;
        return (*this).value;
    }
}
impl IsNothrowMoveConstructible for p1_this_is_a_copy_of_the_pointer_Node {
    type Type = TrueType;
}
impl IsCopyConstructible for p1_this_is_a_copy_of_the_pointer_Node {
    type Type = TrueType;
}
pub unsafe fn test_2() {
    let mut second: p1_this_is_a_copy_of_the_pointer_Node = p1_this_is_a_copy_of_the_pointer_Node {
        value: 2,
        next: std::ptr::null_mut(),
    };
    let mut first: p1_this_is_a_copy_of_the_pointer_Node = p1_this_is_a_copy_of_the_pointer_Node {
        value: 1,
        next: (&mut second as *mut p1_this_is_a_copy_of_the_pointer_Node),
    };
    let mut cursor: *mut p1_this_is_a_copy_of_the_pointer_Node =
        (&mut first as *mut p1_this_is_a_copy_of_the_pointer_Node);
    assert!(
        (({
            let _cursor: *mut *mut p1_this_is_a_copy_of_the_pointer_Node = &mut cursor;
            p1_this_is_a_copy_of_the_pointer_Node::advance(&raw mut (*cursor), _cursor)
        }) == (1))
    );
    assert!(((cursor) == (&mut second as *mut p1_this_is_a_copy_of_the_pointer_Node)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_0();
    test_1();
    test_2();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
