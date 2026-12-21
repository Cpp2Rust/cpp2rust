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
    let mut p: Ptr<i32> = (a.as_pointer());
    printf!(b"%p %d", (p).clone(), (p.read()));
    let mut q: AnyPtr = (a.as_pointer()).to_any();
    printf!(b" %p\n", (q).clone());
    return 0;
}
pub fn __cpp2rust_init_globals() {}
