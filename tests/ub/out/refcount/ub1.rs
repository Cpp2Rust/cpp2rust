#![feature(arbitrary_self_types)]
extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn dangling_0() -> LvalueRef<i32> {
    let x: Value<i32> = Rc::new(RefCell::new(1));
    let mut p: Ptr<i32> = (x.as_pointer());
    return LvalueRef::bind(p);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let x: Ptr<i32> = ({ dangling_0() }).as_pointer();
    return (x.read());
}
pub fn __cpp2rust_init_globals() {}
