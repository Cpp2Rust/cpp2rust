#![feature(arbitrary_self_types)]
extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!((({ helper_0(42,) }) == 43));
    return 0;
}
pub fn unrelated1_1() -> i32 {
    return 1;
}
pub fn unrelated2_2() -> i32 {
    return 2;
}
pub fn unrelated3_3() -> i32 {
    return 3;
}
pub fn helper_0(mut x: i32) -> i32 {
    &({ unrelated1_1() });
    &({ unrelated2_2() });
    &({ unrelated3_3() });
    return (x + 1);
}
pub fn __cpp2rust_init_globals() {}
