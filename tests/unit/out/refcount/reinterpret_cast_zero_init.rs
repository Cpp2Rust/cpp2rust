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
    let val: Value<u32> = Rc::new(RefCell::new(0_u32));
    let mut bytes: Ptr<u8> = (val.as_pointer()).reinterpret_cast::<u8>();
    elem!(bytes, 0).write(239_u8);
    elem!(bytes, 1).write(190_u8);
    elem!(bytes, 2).write(173_u8);
    elem!(bytes, 3).write(222_u8);
    assert!(({ ((*val.borrow()) == 3735928559_u32) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
