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
    let less: *const libcc2rs::PartialOrdering =
        &(*(((&raw const libcc2rs::PARTIAL_ORDERING_LESS).bind_lvalue_const()).as_ptr()
            as *const libcc2rs::PartialOrdering));
    let unordered: *const libcc2rs::PartialOrdering =
        &(*(((&raw const libcc2rs::PARTIAL_ORDERING_UNORDERED).bind_lvalue_const()).as_ptr()
            as *const libcc2rs::PartialOrdering));
    assert!(
        ((less)
            == (&raw const (*(((&raw const libcc2rs::PARTIAL_ORDERING_LESS).bind_lvalue_const())
                .as_ptr() as *const libcc2rs::PartialOrdering))
                as *const libcc2rs::PartialOrdering))
    );
    assert!(
        ((unordered)
            == (&raw const (*(((&raw const libcc2rs::PARTIAL_ORDERING_UNORDERED)
                .bind_lvalue_const())
            .as_ptr() as *const libcc2rs::PartialOrdering))
                as *const libcc2rs::PartialOrdering))
    );
    assert!(((less) != (unordered)));
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                (*(((&raw const libcc2rs::PARTIAL_ORDERING_LESS).bind_lvalue_const()).as_ptr()
                    as *const libcc2rs::PartialOrdering)),
            );
            let __b = libcc2rs::PartialOrdering::from(
                (*(((&raw const libcc2rs::PARTIAL_ORDERING_LESS).bind_lvalue_const()).as_ptr()
                    as *const libcc2rs::PartialOrdering)),
            );
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from(
                (*(((&raw const libcc2rs::PARTIAL_ORDERING_EQUIVALENT).bind_lvalue_const()).as_ptr()
                    as *const libcc2rs::PartialOrdering)),
            );
            let __b = libcc2rs::PartialOrdering::from(
                (*(((&raw const libcc2rs::PARTIAL_ORDERING_EQUIVALENT).bind_lvalue_const()).as_ptr()
                    as *const libcc2rs::PartialOrdering)),
            );
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    assert!(
        (!({
            let __a = libcc2rs::PartialOrdering::from(
                (*(((&raw const libcc2rs::PARTIAL_ORDERING_LESS).bind_lvalue_const()).as_ptr()
                    as *const libcc2rs::PartialOrdering)),
            );
            let __b = libcc2rs::PartialOrdering::from(
                (*(((&raw const libcc2rs::PARTIAL_ORDERING_GREATER).bind_lvalue_const()).as_ptr()
                    as *const libcc2rs::PartialOrdering)),
            );
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        }))
    );
    assert!(
        (!({
            let __a = libcc2rs::PartialOrdering::from(
                (*(((&raw const libcc2rs::PARTIAL_ORDERING_EQUIVALENT).bind_lvalue_const()).as_ptr()
                    as *const libcc2rs::PartialOrdering)),
            );
            let __b = libcc2rs::PartialOrdering::from(
                (*(((&raw const libcc2rs::PARTIAL_ORDERING_UNORDERED).bind_lvalue_const()).as_ptr()
                    as *const libcc2rs::PartialOrdering)),
            );
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        }))
    );
}
pub unsafe fn test_1() {
    let mut less: libcc2rs::PartialOrdering =
        (*(((&raw const libcc2rs::PARTIAL_ORDERING_LESS).bind_lvalue_const()).as_ptr()
            as *const libcc2rs::PartialOrdering));
    let mut equivalent: libcc2rs::PartialOrdering =
        (*(((&raw const libcc2rs::PARTIAL_ORDERING_EQUIVALENT).bind_lvalue_const()).as_ptr()
            as *const libcc2rs::PartialOrdering));
    let mut greater: libcc2rs::PartialOrdering =
        (*(((&raw const libcc2rs::PARTIAL_ORDERING_GREATER).bind_lvalue_const()).as_ptr()
            as *const libcc2rs::PartialOrdering));
    assert!(
        (((((libcc2rs::is_lt((less))) && (libcc2rs::is_lteq((less))))
            && (!(libcc2rs::is_eq((less)))))
            && (!(libcc2rs::is_gt((less)))))
            && (!(libcc2rs::is_gteq((less)))))
    );
    assert!(
        (((libcc2rs::is_eq((equivalent))) && (libcc2rs::is_lteq((equivalent))))
            && (libcc2rs::is_gteq((equivalent))))
    );
    assert!(((!(libcc2rs::is_lt((equivalent)))) && (!(libcc2rs::is_gt((equivalent))))));
    assert!(
        ((((libcc2rs::is_gt((greater))) && (libcc2rs::is_gteq((greater))))
            && (!(libcc2rs::is_eq((greater)))))
            && (!(libcc2rs::is_lt((greater)))))
    );
    assert!((!(libcc2rs::is_eq((less)))));
    assert!((!(!(libcc2rs::is_eq((equivalent))))));
}
pub unsafe fn test_2() {
    let mut unordered: libcc2rs::PartialOrdering =
        (*(((&raw const libcc2rs::PARTIAL_ORDERING_UNORDERED).bind_lvalue_const()).as_ptr()
            as *const libcc2rs::PartialOrdering));
    assert!((!(libcc2rs::is_eq((unordered)))));
    assert!((!(libcc2rs::is_lt((unordered)))));
    assert!((!(libcc2rs::is_gt((unordered)))));
    assert!((!(libcc2rs::is_lteq((unordered)))));
    assert!((!(libcc2rs::is_gteq((unordered)))));
    assert!((!(libcc2rs::is_eq((unordered)))));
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
