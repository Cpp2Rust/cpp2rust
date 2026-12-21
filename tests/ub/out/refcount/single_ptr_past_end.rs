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
    let x: Value<i32> = Rc::new(RefCell::new(7));
    let mut y: i32 = 8;
    let mut p: Ptr<i32> = (x.as_pointer());
    elem!(p, 1).write(3);
    return ((*x.borrow()) + y);
}
pub fn __cpp2rust_init_globals() {}
