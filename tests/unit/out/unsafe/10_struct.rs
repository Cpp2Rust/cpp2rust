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
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct GraphNode {
    pub dst: u32,
    pub next: *mut GraphNode,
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
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct Partial {
    pub p: *mut i32,
}
impl ConstructibleFromUnsafe<()> for Partial {
    unsafe fn constructor(this: *mut Self, _: ()) {
        (&raw mut (*this).p).write(std::ptr::null_mut());
    }
}
impl ConstructibleFromUnsafe<(*mut i32,)> for Partial {
    unsafe fn constructor(this: *mut Self, (mut q,): (*mut i32,)) {
        (&raw mut (*this).p).write(q);
    }
}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<*mut i32>>,)> for Partial {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<*mut i32>>,)) {
        unsafe {
            <Partial as ConstructibleFromUnsafe<(*mut i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<*mut i32>,)> for Partial {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<*mut i32>,)) {
        unsafe {
            <Partial as ConstructibleFromUnsafe<(*mut i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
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
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct Declared {}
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
pub struct S {
    pub i: i32,
    pub d: *mut Declared,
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
    object_unsafe!(it, Partial, (*mut i32,), (arr.as_mut_ptr(),));
    if ((it.p) != (arr.as_mut_ptr())) {
        return 1;
    }
    object_unsafe!(def, Partial);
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
