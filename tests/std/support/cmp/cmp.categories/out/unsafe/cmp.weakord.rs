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
pub unsafe fn test_0() {
    let less: *const libcc2rs::WeakOrdering = &(libcc2rs::WEAK_ORDERING_LESS);
    let greater: *const libcc2rs::WeakOrdering = &(libcc2rs::WEAK_ORDERING_GREATER);
    assert!(
        ((less) == (&raw const (libcc2rs::WEAK_ORDERING_LESS) as *const libcc2rs::WeakOrdering))
    );
    assert!(((less) != (greater)));
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from((libcc2rs::WEAK_ORDERING_EQUIVALENT));
            let __b = libcc2rs::PartialOrdering::from((libcc2rs::WEAK_ORDERING_EQUIVALENT));
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    assert!(
        (!({
            let __a = libcc2rs::PartialOrdering::from((libcc2rs::WEAK_ORDERING_LESS));
            let __b = libcc2rs::PartialOrdering::from((libcc2rs::WEAK_ORDERING_GREATER));
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        }))
    );
}
pub unsafe fn test_1() {
    let mut less: libcc2rs::PartialOrdering =
        libcc2rs::PartialOrdering::from((libcc2rs::WEAK_ORDERING_LESS));
    let mut equivalent: libcc2rs::PartialOrdering =
        libcc2rs::PartialOrdering::from((libcc2rs::WEAK_ORDERING_EQUIVALENT));
    let mut greater: libcc2rs::PartialOrdering =
        libcc2rs::PartialOrdering::from((libcc2rs::WEAK_ORDERING_GREATER));
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from((less));
            let __b = libcc2rs::PartialOrdering::from((libcc2rs::PARTIAL_ORDERING_LESS));
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from((equivalent));
            let __b = libcc2rs::PartialOrdering::from((libcc2rs::PARTIAL_ORDERING_EQUIVALENT));
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from((greater));
            let __b = libcc2rs::PartialOrdering::from((libcc2rs::PARTIAL_ORDERING_GREATER));
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
}
pub unsafe fn test_2() {
    let mut less: libcc2rs::WeakOrdering = (libcc2rs::WEAK_ORDERING_LESS);
    let mut equivalent: libcc2rs::WeakOrdering = (libcc2rs::WEAK_ORDERING_EQUIVALENT);
    let mut greater: libcc2rs::WeakOrdering = (libcc2rs::WEAK_ORDERING_GREATER);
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
    assert!((!(libcc2rs::is_eq((greater)))));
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
