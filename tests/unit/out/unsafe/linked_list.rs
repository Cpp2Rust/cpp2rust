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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Node {
    pub val: i32,
    pub next: *mut Node,
}
impl Node {
    pub unsafe fn SetNext(self: LvalueRef<Self>, mut next: *mut Node) {
        let this = (self.as_ptr() as *mut Node);
        (*this).next = next;
    }
}
pub unsafe fn Find_0(mut head: *mut Node, mut idx: i32) -> *mut Node {
    let mut curr: *mut Node = head;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (idx)) {
            'for_body: {
                curr = (*curr).next;
            }
            i.postfix_inc();
        }
    }
    return curr;
}
pub unsafe fn Append_1(head: LvalueRef<Node>, new_node: LvalueRef<Node>) {
    let head = (head.as_ptr() as *mut Node);
    let new_node = (new_node.as_ptr() as *mut Node);
    let mut curr: *mut Node = (head);
    'loop_: while !(((*curr).next).is_null()) {
        curr = (*curr).next;
    }
    (&raw mut (*curr)).bind_lvalue().SetNext((new_node));
}
pub unsafe fn Delete_2(mut head: *mut Node, mut val: i32) -> *mut Node {
    let mut curr: *mut Node = head;
    let mut prev: *mut Node = std::ptr::null_mut();
    'loop_: while !((curr).is_null()) {
        if (((*curr).val) == (val)) {
            if !((prev).is_null()) {
                (*prev).next = (*curr).next;
                return head;
            } else {
                return (*curr).next;
            }
        }
        prev = curr;
        curr = (*curr).next;
    }
    return head;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut n0: Node = Node {
        val: 5,
        next: std::ptr::null_mut(),
    };
    let mut head: *mut Node = (&mut n0 as *mut Node);
    let mut n1: Node = Node {
        val: 4,
        next: std::ptr::null_mut(),
    };
    let mut n2: Node = Node {
        val: 3,
        next: std::ptr::null_mut(),
    };
    let mut n3: Node = Node {
        val: 2,
        next: std::ptr::null_mut(),
    };
    let mut n4: Node = Node {
        val: 1,
        next: std::ptr::null_mut(),
    };
    let mut n5: Node = Node {
        val: 0,
        next: std::ptr::null_mut(),
    };
    let mut n6: Node = Node {
        val: -1_i32,
        next: std::ptr::null_mut(),
    };
    let mut n7: Node = Node {
        val: -2_i32,
        next: std::ptr::null_mut(),
    };
    Append_1(LvalueRef::bind(&mut (*head)), LvalueRef::bind(&mut n1));
    Append_1(LvalueRef::bind(&mut (*head)), LvalueRef::bind(&mut n2));
    Append_1(LvalueRef::bind(&mut (*head)), LvalueRef::bind(&mut n3));
    Append_1(LvalueRef::bind(&mut (*head)), LvalueRef::bind(&mut n4));
    Append_1(LvalueRef::bind(&mut (*head)), LvalueRef::bind(&mut n5));
    Append_1(LvalueRef::bind(&mut (*head)), LvalueRef::bind(&mut n6));
    Append_1(LvalueRef::bind(&mut (*head)), LvalueRef::bind(&mut n7));
    head = Delete_2(head, 5);
    head = Delete_2(head, 0);
    head = Delete_2(head, -2_i32);
    assert!(
        ((((((((*Find_0(head, 0,)).val) == (4)) && (((*Find_0(head, 1,)).val) == (3)))
            && (((*Find_0(head, 2,)).val) == (2)))
            && (((*Find_0(head, 3,)).val) == (1)))
            && (((*Find_0(head, 4,)).val) == (-1_i32)))
            && ((Find_0(head, 5,)).is_null()))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
