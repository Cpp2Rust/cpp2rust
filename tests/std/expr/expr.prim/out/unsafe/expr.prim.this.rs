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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct p1_default_member_initializer_names_object_Holder {
    pub self_: *mut p1_default_member_initializer_names_object_Holder,
    pub value: i32,
}
impl p1_default_member_initializer_names_object_Holder {
    pub unsafe fn constructor_1(self: *mut Self, mut value: i32) {
        (&raw mut (*self).self_).write(self);
        (&raw mut (*self).value).write(value);
        assert!((((*self).self_) == (self)));
        assert!((((*(*self).self_).value) == (value)));
    }
}
pub unsafe fn test_0() {
    object!(
        holder,
        p1_default_member_initializer_names_object_Holder::constructor_1(4)
    );
    assert!(((holder.value) == (4)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct p1_mem_initializer_names_object_Holder {
    pub self_: *mut p1_mem_initializer_names_object_Holder,
    pub value: i32,
}
impl p1_mem_initializer_names_object_Holder {
    pub unsafe fn constructor_1(self: *mut Self, mut value: i32) {
        (&raw mut (*self).self_).write(self);
        (&raw mut (*self).value).write(value);
        assert!((((*self).self_) == (self)));
        (*(*self).self_).value += 1;
        assert!((((*self).value) == ((value) + (1))));
    }
}
pub unsafe fn test_1() {
    object!(
        holder,
        p1_mem_initializer_names_object_Holder::constructor_1(4)
    );
    assert!(((holder.value) == (5)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_this_is_a_copy_of_the_pointer_Node {
    pub value: i32,
    pub next: *mut p1_this_is_a_copy_of_the_pointer_Node,
}
impl p1_this_is_a_copy_of_the_pointer_Node {
    pub unsafe fn advance(
        self: LvalueRef<Self>,
        cursor: LvalueRef<*mut p1_this_is_a_copy_of_the_pointer_Node>,
    ) -> i32 {
        let this = (self.as_ptr() as *mut p1_this_is_a_copy_of_the_pointer_Node);
        let cursor = (cursor.as_ptr() as *mut *mut p1_this_is_a_copy_of_the_pointer_Node);
        (*cursor) = (*this).next;
        return (*this).value;
    }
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
            (&raw mut (*cursor))
                .bind_lvalue()
                .advance(LvalueRef::bind(_cursor))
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
