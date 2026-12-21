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
    let mut arr1: [i32; 2] = [1, 2];
    arr1[(0) as usize] = 3;
    arr1[(1) as usize] = 4;
    assert!(((arr1[(0) as usize] + arr1[(1) as usize]) == 7));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
