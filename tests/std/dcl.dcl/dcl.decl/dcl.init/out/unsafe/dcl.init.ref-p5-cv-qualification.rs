extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn test_0() {
    let mut x: i32 = 1;
    let read_only: *const i32 = &x;
    let unstable: *mut i32 = &mut x;
    let read_only_unstable: *const i32 = &x;
    (*unstable) = 2;
    assert!(((*read_only) == (2)));
    assert!(((*read_only_unstable) == (2)));
    assert!(((read_only) == ((&mut x as *mut i32).cast_const())));
    assert!(((unstable) == (&mut x as *mut i32)));
    assert!(((read_only_unstable) == ((&mut x as *mut i32).cast_const())));
}
pub unsafe fn which_1(_a0: *mut i32) -> i32 {
    return 1;
}
pub unsafe fn which_2(_a0: *const i32) -> i32 {
    return 2;
}
pub unsafe fn which_3(_a0: *mut i32) -> i32 {
    return 3;
}
pub unsafe fn which_4(_a0: *const i32) -> i32 {
    return 4;
}
pub unsafe fn test_5() {
    let mut plain: i32 = 0;
    let read_only: i32 = 0;
    let mut unstable: i32 = 0;
    let read_only_unstable: i32 = 0;
    assert!(((unsafe { which_1(&mut plain,) }) == (1)));
    assert!(((unsafe { which_2(&read_only,) }) == (2)));
    assert!(((unsafe { which_3(&mut unstable,) }) == (3)));
    assert!(((unsafe { which_4(&read_only_unstable,) }) == (4)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    (unsafe { test_0() });
    (unsafe { test_5() });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
