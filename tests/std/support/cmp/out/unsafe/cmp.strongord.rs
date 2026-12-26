#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn test_0() {
    let l: *const libcc2rs::StrongOrdering = &(*(((&raw const libcc2rs::STRONG_ORDERING_LESS)
        .bind_lvalue_const())
    .as_ptr() as *const libcc2rs::StrongOrdering));
    let e: *const libcc2rs::StrongOrdering = &(*(((&raw const libcc2rs::STRONG_ORDERING_EQUAL)
        .bind_lvalue_const())
    .as_ptr() as *const libcc2rs::StrongOrdering));
    let g: *const libcc2rs::StrongOrdering = &(*(((&raw const libcc2rs::STRONG_ORDERING_GREATER)
        .bind_lvalue_const())
    .as_ptr() as *const libcc2rs::StrongOrdering));
    assert!(
        ((l) == (&raw const (*(((&raw const libcc2rs::STRONG_ORDERING_LESS).bind_lvalue_const())
            .as_ptr() as *const libcc2rs::StrongOrdering))
            as *const libcc2rs::StrongOrdering))
    );
    assert!(
        ((e) == (&raw const (*(((&raw const libcc2rs::STRONG_ORDERING_EQUAL).bind_lvalue_const())
            .as_ptr() as *const libcc2rs::StrongOrdering))
            as *const libcc2rs::StrongOrdering))
    );
    assert!(
        ((g) == (&raw const (*(((&raw const libcc2rs::STRONG_ORDERING_GREATER).bind_lvalue_const())
            .as_ptr() as *const libcc2rs::StrongOrdering))
            as *const libcc2rs::StrongOrdering))
    );
    assert!((libcc2rs::is_lt((*l))));
    assert!((libcc2rs::is_eq((*e))));
    assert!((libcc2rs::is_gt((*g))));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_0();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
