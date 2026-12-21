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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct node_t {
    pub left: *mut node_t,
    pub right: *mut node_t,
    pub value: i32,
}
pub unsafe fn find_0(mut node: *mut node_t, mut value: i32) -> *mut node_t {
    if ((value) < ((*node).value)) && (!(((*node).left).is_null())) {
        return find_0((*node).left, value);
    } else if ((value) > ((*node).value)) && (!(((*node).right).is_null())) {
        return find_0((*node).right, value);
    } else if ((value) == ((*node).value)) {
        return node;
    }
    return std::ptr::null_mut();
}
pub unsafe fn insert_1(mut node: *mut node_t, mut new_node: *mut node_t) -> *mut node_t {
    if (node).is_null() {
        return new_node;
    }
    if (((*new_node).value) < ((*node).value)) {
        (*node).left = insert_1((*node).left, new_node);
    } else if (((*new_node).value) > ((*node).value)) {
        (*node).right = insert_1((*node).right, new_node);
    }
    return node;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut tree: Option<Box<node_t>> = Some(Box::new(node_t {
        left: std::ptr::null_mut(),
        right: std::ptr::null_mut(),
        value: 0,
    }));
    let _dtor_tree = std::mem::DropGuard::new(&raw mut tree, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut n1: Option<Box<node_t>> = Some(Box::new(node_t {
        left: std::ptr::null_mut(),
        right: std::ptr::null_mut(),
        value: 1,
    }));
    let _dtor_n1 = std::mem::DropGuard::new(&raw mut n1, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut n2: Option<Box<node_t>> = Some(Box::new(node_t {
        left: std::ptr::null_mut(),
        right: std::ptr::null_mut(),
        value: 2,
    }));
    let _dtor_n2 = std::mem::DropGuard::new(&raw mut n2, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut n3: Option<Box<node_t>> = Some(Box::new(node_t {
        left: std::ptr::null_mut(),
        right: std::ptr::null_mut(),
        value: 3,
    }));
    let _dtor_n3 = std::mem::DropGuard::new(&raw mut n3, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut n4: Option<Box<node_t>> = Some(Box::new(node_t {
        left: std::ptr::null_mut(),
        right: std::ptr::null_mut(),
        value: 4,
    }));
    let _dtor_n4 = std::mem::DropGuard::new(&raw mut n4, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut ptr1: *mut node_t = (&mut (*(((tree)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| {
            v as *const node_t as *mut node_t
        })
        .bind_lvalue())
    .as_ptr() as *mut node_t)) as *mut node_t);
    ptr1 = insert_1(
        ptr1,
        (&mut (*(((n1)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const node_t as *mut node_t
            })
            .bind_lvalue())
        .as_ptr() as *mut node_t)) as *mut node_t),
    );
    ptr1 = insert_1(
        ptr1,
        (&mut (*(((n2)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const node_t as *mut node_t
            })
            .bind_lvalue())
        .as_ptr() as *mut node_t)) as *mut node_t),
    );
    ptr1 = insert_1(
        ptr1,
        (&mut (*(((n3)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const node_t as *mut node_t
            })
            .bind_lvalue())
        .as_ptr() as *mut node_t)) as *mut node_t),
    );
    ptr1 = insert_1(
        ptr1,
        (&mut (*(((n4)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const node_t as *mut node_t
            })
            .bind_lvalue())
        .as_ptr() as *mut node_t)) as *mut node_t),
    );
    assert!(
        ((((((((*find_0(ptr1, 0,)).value) == (0)) && (((*find_0(ptr1, 1,)).value) == (1)))
            && (((*find_0(ptr1, 2,)).value) == (2)))
            && (((*find_0(ptr1, 3,)).value) == (3)))
            && (((*find_0(ptr1, 4,)).value) == (4)))
            && ((find_0(ptr1, 5,)).is_null()))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
