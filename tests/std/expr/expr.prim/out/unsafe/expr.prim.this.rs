extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
#[cpp_from(i32, construct, value)]
pub struct p1_default_member_initializer_names_object_Holder {
    pub self_: *mut p1_default_member_initializer_names_object_Holder,
    pub value: i32,
}
impl p1_default_member_initializer_names_object_Holder {
    pub unsafe fn construct(&mut self, mut value: i32) {
        (&raw mut self.self_)
            .write((self as *mut p1_default_member_initializer_names_object_Holder));
        (&raw mut self.value).write(value);
        assert!(((self.self_) == (self as *mut p1_default_member_initializer_names_object_Holder)));
        assert!((((*self.self_).value) == (value)));
    }
}
impl Default for p1_default_member_initializer_names_object_Holder {
    fn default() -> Self {
        unsafe { <p1_default_member_initializer_names_object_Holder>::zero_init() }
    }
}
pub unsafe fn test_0() {
    object_unsafe!(holder, p1_default_member_initializer_names_object_Holder(4));
    assert!(((holder.value) == (4)));
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[cpp_from(i32, construct, value)]
pub struct p1_mem_initializer_names_object_Holder {
    pub self_: *mut p1_mem_initializer_names_object_Holder,
    pub value: i32,
}
impl p1_mem_initializer_names_object_Holder {
    pub unsafe fn construct(&mut self, mut value: i32) {
        (&raw mut self.self_).write((self as *mut p1_mem_initializer_names_object_Holder));
        (&raw mut self.value).write(value);
        assert!(((self.self_) == (self as *mut p1_mem_initializer_names_object_Holder)));
        (*self.self_).value += 1;
        assert!(((self.value) == ((value) + (1))));
    }
}
pub unsafe fn test_1() {
    object_unsafe!(holder, p1_mem_initializer_names_object_Holder(4));
    assert!(((holder.value) == (5)));
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct p1_this_is_a_copy_of_the_pointer_Node {
    pub value: i32,
    pub next: *mut p1_this_is_a_copy_of_the_pointer_Node,
}
impl p1_this_is_a_copy_of_the_pointer_Node {
    pub unsafe fn advance(
        &mut self,
        cursor: *mut *mut p1_this_is_a_copy_of_the_pointer_Node,
    ) -> i32 {
        (*cursor) = self.next;
        return self.value;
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
        ((unsafe {
            let _cursor: *mut *mut p1_this_is_a_copy_of_the_pointer_Node = &mut cursor;
            p1_this_is_a_copy_of_the_pointer_Node::advance(&mut (*cursor), _cursor)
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
    (unsafe { test_0() });
    (unsafe { test_1() });
    (unsafe { test_2() });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const global_2);
    std::cell::LazyCell::force(&*&raw const detachable_3);
}
