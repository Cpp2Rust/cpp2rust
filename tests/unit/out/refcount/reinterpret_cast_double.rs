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
    let d: Value<f64> = Rc::new(RefCell::new(1_f64));
    let mut bits: Ptr<u64> = (d.as_pointer()).reinterpret_cast::<u64>();
    assert!(((bits.read()) == 4607182418800017408_u64));
    bits.write(4614256656552045848_u64);
    assert!(({ ((*d.borrow()) > 3.14_f64) && ((*d.borrow()) < 3.15_f64) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
