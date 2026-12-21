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
    let b: Value<u8> = Rc::new(RefCell::new(66_u8));
    let mut p: Ptr<u32> = (b.as_pointer()).reinterpret_cast::<u32>();
    let mut val: u32 = (p.read());
    return 0;
}
pub fn __cpp2rust_init_globals() {}
