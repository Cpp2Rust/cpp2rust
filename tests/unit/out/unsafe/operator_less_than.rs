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
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct Pair {
    pub x: i32,
    pub y: i32,
}
impl Pair {
    pub unsafe fn operator_lt(this: *mut Self, other: *const Pair) -> bool {
        return (((*this).x) < ((*other).x))
            || ((((*this).x) == ((*other).x)) && (((*this).y) < ((*other).y)));
    }
}
impl std::cmp::Ord for Pair {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        unsafe {
            if Pair::operator_lt((self as *const Self).cast_mut(), (other as *const Self)) {
                std::cmp::Ordering::Less
            } else if Pair::operator_lt((other as *const Self).cast_mut(), (self as *const Self)) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        }
    }
}
impl std::cmp::PartialOrd for Pair {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl std::cmp::PartialEq for Pair {
    fn eq(&self, other: &Self) -> bool {
        unsafe {
            !(Pair::operator_lt((self as *const Self).cast_mut(), (other as *const Self)))
                && !(Pair::operator_lt((other as *const Self).cast_mut(), (self as *const Self)))
        }
    }
}
impl std::cmp::Eq for Pair {}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut pair1: Pair = Pair { x: 1, y: 2 };
    let mut pair2: Pair = Pair { x: 1, y: 3 };
    assert!((unsafe { Pair::operator_lt(&raw mut pair1, &pair2,) }));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
