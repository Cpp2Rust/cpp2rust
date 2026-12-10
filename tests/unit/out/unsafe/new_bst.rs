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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct node_t {
    pub left: *mut node_t,
    pub right: *mut node_t,
    pub value: i32,
}
pub unsafe fn find_0(mut node: *mut node_t, mut value: i32) -> *mut node_t {
    if (({ value }) < ({ (*{ node }).value })) && (!(({ (*{ node }).left }).is_null())) {
        return find_0({ (*{ node }).left }, { value });
    } else if (({ value }) > ({ (*{ node }).value })) && (!(({ (*{ node }).right }).is_null())) {
        return find_0({ (*{ node }).right }, { value });
    } else if (({ value }) == ({ (*{ node }).value })) {
        return { node };
    }
    return std::ptr::null_mut();
}
pub unsafe fn insert_1(mut node: *mut node_t, mut value: i32) -> *mut node_t {
    if ({ node }).is_null() {
        return (Box::leak(Box::new(node_t {
            left: std::ptr::null_mut(),
            right: std::ptr::null_mut(),
            value: { value },
        })) as *mut node_t);
    }
    if (({ value }) < ({ (*{ node }).value })) {
        (*{ node }).left = insert_1({ (*{ node }).left }, { value });
    } else if (({ value }) > ({ (*{ node }).value })) {
        (*{ node }).right = insert_1({ (*{ node }).right }, { value });
    }
    return { node };
}
pub unsafe fn del_2(mut node: *mut node_t) {
    if !(({ (*{ node }).left }).is_null()) {
        del_2({ (*{ node }).left });
    }
    if !(({ (*{ node }).right }).is_null()) {
        del_2({ (*{ node }).right });
    }
    {
        let __p = { node };
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut root: *mut node_t = (Box::leak(Box::new(node_t {
        left: std::ptr::null_mut(),
        right: std::ptr::null_mut(),
        value: 0,
    })) as *mut node_t);
    root = insert_1({ root }, 1);
    root = insert_1({ root }, 2);
    root = insert_1({ root }, 3);
    root = insert_1({ root }, 4);
    let mut out: bool = (((((({ (*find_0({ root }, 0)).value }) == (0))
        && (({ (*find_0({ root }, 1)).value }) == (1)))
        && (({ (*find_0({ root }, 2)).value }) == (2)))
        && (({ (*find_0({ root }, 3)).value }) == (3)))
        && (({ (*find_0({ root }, 4)).value }) == (4)))
        && ((find_0({ root }, 5)).is_null());
    del_2({ root });
    assert!({ out });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
