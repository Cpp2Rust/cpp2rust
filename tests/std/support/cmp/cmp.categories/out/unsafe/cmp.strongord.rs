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
pub unsafe fn less_than_zero_0(mut o: libcc2rs::StrongOrdering) -> i32 {
    return ((libcc2rs::is_lt((o))) as i32);
}
pub unsafe fn test_1() {
    let mut o: libcc2rs::StrongOrdering =
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(1), &(2)));
    let mut a: i32 = ((libcc2rs::is_lt((o))) as i32);
    assert!(((a) == (1)));
    assert!(((less_than_zero_0(o,)) == (1)));
    assert!((((libcc2rs::is_lt((o))) as i32) == (1)));
    let mut d: i64 = ((libcc2rs::is_gt((o))) as i64);
    assert!(((d) == (0_i64)));
}
pub unsafe fn test_2() {
    let mut less: libcc2rs::PartialOrdering =
        libcc2rs::PartialOrdering::from((libcc2rs::STRONG_ORDERING_LESS));
    let mut equal: libcc2rs::PartialOrdering =
        libcc2rs::PartialOrdering::from((libcc2rs::STRONG_ORDERING_EQUAL));
    let mut greater: libcc2rs::PartialOrdering =
        libcc2rs::PartialOrdering::from((libcc2rs::STRONG_ORDERING_GREATER));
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
            let __a = libcc2rs::PartialOrdering::from((equal));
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
pub unsafe fn test_3() {
    let mut less: libcc2rs::WeakOrdering =
        libcc2rs::WeakOrdering::from((libcc2rs::STRONG_ORDERING_LESS));
    let mut equal: libcc2rs::WeakOrdering =
        libcc2rs::WeakOrdering::from((libcc2rs::STRONG_ORDERING_EQUAL));
    let mut greater: libcc2rs::WeakOrdering =
        libcc2rs::WeakOrdering::from((libcc2rs::STRONG_ORDERING_GREATER));
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from((less));
            let __b = libcc2rs::PartialOrdering::from((libcc2rs::WEAK_ORDERING_LESS));
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from((equal));
            let __b = libcc2rs::PartialOrdering::from((libcc2rs::WEAK_ORDERING_EQUIVALENT));
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from((greater));
            let __b = libcc2rs::PartialOrdering::from((libcc2rs::WEAK_ORDERING_GREATER));
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
}
pub unsafe fn test_4() {
    assert!(
        ({
            let __a = libcc2rs::PartialOrdering::from((libcc2rs::STRONG_ORDERING_EQUAL));
            let __b = libcc2rs::PartialOrdering::from((libcc2rs::STRONG_ORDERING_EQUIVALENT));
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        })
    );
    assert!(
        ((&raw const (libcc2rs::STRONG_ORDERING_EQUAL) as *const libcc2rs::StrongOrdering)
            != (&raw const (libcc2rs::STRONG_ORDERING_EQUIVALENT)
                as *const libcc2rs::StrongOrdering))
    );
    assert!(
        (!({
            let __a = libcc2rs::PartialOrdering::from((libcc2rs::STRONG_ORDERING_LESS));
            let __b = libcc2rs::PartialOrdering::from((libcc2rs::STRONG_ORDERING_GREATER));
            libcc2rs::is_lt(__a) == libcc2rs::is_lt(__b)
                && libcc2rs::is_eq(__a) == libcc2rs::is_eq(__b)
                && libcc2rs::is_gt(__a) == libcc2rs::is_gt(__b)
        }))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_1();
    test_2();
    test_3();
    test_4();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
