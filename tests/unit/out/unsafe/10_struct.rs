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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct GraphNode {
    pub dst: u32,
    pub next: *mut GraphNode,
}
impl IsNothrowMoveConstructible for GraphNode {
    type Type = TrueType;
}
impl IsCopyConstructible for GraphNode {
    type Type = TrueType;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Graph {
    pub V: u32,
    pub adj: *mut *mut GraphNode,
}
impl Graph {
    pub unsafe fn push(this: *const Self, mut src: u32, mut dst: u32) {
        (*(*this).adj.offset((src) as isize)) = (Box::leak(Box::new(GraphNode {
            dst: dst,
            next: (*(*this).adj.offset((src) as isize)),
        })) as *mut GraphNode);
        (*(*this).adj.offset((dst) as isize)) = (Box::leak(Box::new(GraphNode {
            dst: src,
            next: (*(*this).adj.offset((dst) as isize)),
        })) as *mut GraphNode);
    }
}
impl IsNothrowMoveConstructible for Graph {
    type Type = TrueType;
}
impl IsCopyConstructible for Graph {
    type Type = TrueType;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
#[constructor(constructor_2, Pointer<i32 >)]
pub struct Partial {
    pub p: *mut i32,
}
impl Partial {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, q: Pointer<i32>) {
        let mut q = (q.as_ptr() as *mut i32);
        (&raw mut (*this).p).write(q);
    }
}
impl Default for Partial {
    fn default() -> Self {
        unsafe {
            Partial {
                p: std::ptr::null_mut(),
            }
        }
    }
}
impl IsNothrowMoveConstructible for Partial {
    type Type = TrueType;
}
impl IsCopyConstructible for Partial {
    type Type = TrueType;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable)]
pub struct Declared {}
impl Declared {}
impl IsNothrowMoveConstructible for Declared {
    type Type = TrueType;
}
impl IsCopyConstructible for Declared {
    type Type = TrueType;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct S {
    pub i: i32,
    pub d: *mut Declared,
}
impl IsNothrowMoveConstructible for S {
    type Type = TrueType;
}
impl IsCopyConstructible for S {
    type Type = TrueType;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut g: Graph = Graph {
        V: 5_u32,
        adj: std::ptr::null_mut(),
    };
    let mut arr: [i32; 3] = [3, 1, 4];
    object!(it, Partial::constructor_2(Pointer::bind(arr.as_mut_ptr())));
    if ((it.p) != (arr.as_mut_ptr())) {
        return 1;
    }
    let mut def: Partial = <Partial>::default();
    if !((def.p).is_null()) {
        return 1;
    }
    let mut s: S = S {
        i: 7,
        d: std::ptr::null_mut(),
    };
    if ((s.i) != (7)) || (!((s.d).is_null())) {
        return 1;
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
