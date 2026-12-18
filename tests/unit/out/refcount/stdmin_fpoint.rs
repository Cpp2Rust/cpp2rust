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
    let a0: Value<f64> = Rc::new(RefCell::new(3.14_f64));
    let a1: Value<f64> = Rc::new(RefCell::new(2.71_f64));
    if LessThanComparable::is_less(
        (a1.as_pointer()).clone().bind_lvalue_const(),
        (a0.as_pointer()).clone().bind_lvalue_const(),
    ) {
        (a1.as_pointer()).bind_lvalue_const()
    } else {
        (a0.as_pointer()).bind_lvalue_const()
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}
