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
    let mut flag: u32 = 7_u32;
    let mut b1: bool = (flag != 0);
    let mut b2: bool = (0_u32 != 0);
    assert!((b1));
    assert!((!(b2)));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
