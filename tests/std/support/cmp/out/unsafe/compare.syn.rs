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
    let mut less: libcc2rs::PartialOrdering =
        (*(((&raw const libcc2rs::PARTIAL_ORDERING_LESS).bind_lvalue_const()).as_ptr()
            as *const libcc2rs::PartialOrdering));
    let mut equivalent: libcc2rs::PartialOrdering =
        (*(((&raw const libcc2rs::PARTIAL_ORDERING_EQUIVALENT).bind_lvalue_const()).as_ptr()
            as *const libcc2rs::PartialOrdering));
    let mut greater: libcc2rs::PartialOrdering =
        (*(((&raw const libcc2rs::PARTIAL_ORDERING_GREATER).bind_lvalue_const()).as_ptr()
            as *const libcc2rs::PartialOrdering));
    let mut unordered: libcc2rs::PartialOrdering =
        (*(((&raw const libcc2rs::PARTIAL_ORDERING_UNORDERED).bind_lvalue_const()).as_ptr()
            as *const libcc2rs::PartialOrdering));
    assert!(
        (((libcc2rs::is_eq((equivalent))) && (!(libcc2rs::is_eq((less)))))
            && (!(libcc2rs::is_eq((unordered)))))
    );
    assert!(
        (((libcc2rs::is_neq((less))) && (libcc2rs::is_neq((unordered))))
            && (!(libcc2rs::is_neq((equivalent)))))
    );
    assert!(
        (((libcc2rs::is_lt((less))) && (!(libcc2rs::is_lt((equivalent)))))
            && (!(libcc2rs::is_lt((unordered)))))
    );
    assert!(
        (((libcc2rs::is_lteq((less))) && (libcc2rs::is_lteq((equivalent))))
            && (!(libcc2rs::is_lteq((greater)))))
    );
    assert!((!(libcc2rs::is_lteq((unordered)))));
    assert!(
        (((libcc2rs::is_gt((greater))) && (!(libcc2rs::is_gt((equivalent)))))
            && (!(libcc2rs::is_gt((unordered)))))
    );
    assert!(
        (((libcc2rs::is_gteq((greater))) && (libcc2rs::is_gteq((equivalent))))
            && (!(libcc2rs::is_gteq((less)))))
    );
    assert!((!(libcc2rs::is_gteq((unordered)))));
}
pub unsafe fn test_1() {
    assert!(
        (libcc2rs::is_lt(
            (libcc2rs::PartialOrdering::from(
                (*(((&raw const libcc2rs::STRONG_ORDERING_LESS).bind_lvalue_const()).as_ptr()
                    as *const libcc2rs::StrongOrdering))
            ))
        ))
    );
    assert!(
        (libcc2rs::is_eq(
            (libcc2rs::PartialOrdering::from(
                (*(((&raw const libcc2rs::STRONG_ORDERING_EQUAL).bind_lvalue_const()).as_ptr()
                    as *const libcc2rs::StrongOrdering))
            ))
        ))
    );
    assert!(
        (libcc2rs::is_gt(
            (libcc2rs::PartialOrdering::from(
                (*(((&raw const libcc2rs::WEAK_ORDERING_GREATER).bind_lvalue_const()).as_ptr()
                    as *const libcc2rs::WeakOrdering))
            ))
        ))
    );
    assert!(
        (libcc2rs::is_lteq(
            (libcc2rs::PartialOrdering::from(
                (libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(1), &(2))))
            ))
        ))
    );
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
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
