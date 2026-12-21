#![feature(arbitrary_self_types)]
extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn write_ulong_0(mut p: Ptr<u64>) {
    p.write(42_u64);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let x: Value<usize> = Rc::new(RefCell::new(0_usize));
    ({ write_ulong_0((x.as_pointer()).reinterpret_cast::<u64>()) });
    assert!(({ ((*x.borrow()) == 42_usize) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
