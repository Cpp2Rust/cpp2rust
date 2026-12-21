#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn add_0(mut a: i32, mut b: i32) -> i32 {
    return ((a) + (b));
}
pub unsafe fn sub_1(mut a: i32, mut b: i32) -> i32 {
    return ((a) - (b));
}
pub unsafe fn mul_2(mut a: i32, mut b: i32) -> i32 {
    return ((a) * (b));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut ops: [Option<unsafe fn(i32, i32) -> i32>; 3] = [
        Some(add_0 as unsafe fn(i32, i32) -> i32),
        Some(sub_1 as unsafe fn(i32, i32) -> i32),
        Some(mul_2 as unsafe fn(i32, i32) -> i32),
    ];
    assert!((((ops[(0) as usize]).unwrap()(2, 3,)) == (5)));
    assert!((((ops[(1) as usize]).unwrap()(7, 4,)) == (3)));
    assert!((((ops[(2) as usize]).unwrap()(6, 5,)) == (30)));
    assert!((!((ops[(0) as usize]).is_none())));
    assert!(((ops[(0) as usize]) == (Some(add_0 as unsafe fn(i32, i32) -> i32))));
    assert!(((ops[(0) as usize]) != (Some(sub_1 as unsafe fn(i32, i32) -> i32))));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
