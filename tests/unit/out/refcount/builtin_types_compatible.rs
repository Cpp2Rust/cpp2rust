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
    assert!((1 == 1));
    assert!((0 == 0));
    let x: Value<i32> = Rc::new(RefCell::new(0));
    assert!((1 == 1));
    assert!((0 == 0));
    let p: Value<Ptr<i32>> = Rc::new(RefCell::new(Ptr::<i32>::null()));
    assert!((1 == 1));
    assert!((0 == 0));
    let ul: Value<u64> = Rc::new(RefCell::new(0_u64));
    assert!((1 == 1));
    assert!((0 == 0));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
