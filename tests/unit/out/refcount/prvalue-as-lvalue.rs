#![feature(arbitrary_self_types)]
extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn foo_0(a: LvalueRef<Const<i32>>) -> LvalueRef<Const<i32>> {
    let a = a.as_pointer();
    return LvalueRef::bind((a).clone());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<i32> = Rc::new(RefCell::new(1));
    let mut pa: Ptr<i32> = (a.as_pointer());
    let b: Ptr<i32> = ({ foo_0(LvalueRef::bind((pa).clone())) }).as_pointer();
    assert!(((b.read()) == 1));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
