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
    let a: Ptr<i32> = {
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (libcc2rs::min(
            (temporary!(__tmp_0 = Rc::new(RefCell::new(1)))).bind_lvalue_const(),
            (temporary!(__tmp_1 = Rc::new(RefCell::new(2)))).bind_lvalue_const(),
        ))
        .const_cast()
    };
    let b: Ptr<i32> = {
        temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (libcc2rs::max(
            (temporary!(__tmp_2 = Rc::new(RefCell::new(1)))).bind_lvalue_const(),
            (temporary!(__tmp_3 = Rc::new(RefCell::new(2)))).bind_lvalue_const(),
        ))
        .const_cast()
    };
    return (({ (a.read()) } == { (b.read()) }) as i32);
}
pub fn __cpp2rust_init_globals() {}
