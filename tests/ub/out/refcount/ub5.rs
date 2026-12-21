#![feature(arbitrary_self_types)]
extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn null_0(mut p: Ptr<Ptr<i32>>) {
    p.write(Ptr::<i32>::null());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let x: Value<i32> = Rc::new(RefCell::new(1));
    let p: Value<Ptr<i32>> = Rc::new(RefCell::new((x.as_pointer())));
    ({ null_0((p.as_pointer())) });
    let r: Ptr<i32> = (*p.borrow()).clone();
    return (r.read());
}
pub fn __cpp2rust_init_globals() {}
