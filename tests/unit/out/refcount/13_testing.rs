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
    let a: Value<i32> = Rc::new(RefCell::new(1));
    let r: Ptr<i32> = a.as_pointer();
    let p: Value<Ptr<i32>> = Rc::new(RefCell::new((a.as_pointer())));
    r.write(2);
    (*p.borrow()).write(3);
    let mut p2: Ptr<Ptr<i32>> = (p.as_pointer());
    (p2.read()).write(3);
    return 0;
}
pub fn __cpp2rust_init_globals() {}
