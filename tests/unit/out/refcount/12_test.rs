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
    let v: Value<Vec<Vec<i32>>> = Rc::new(RefCell::new(Vec::new()));
    match (Rc::new(RefCell::new(Vec::from_fn(10_usize, |_| 0_i32))).as_pointer(),) {
        (__tmp_0,) => {
            let __a1 = move_constructed(&(__tmp_0).clone());
            (*v.borrow_mut()).push(__a1)
        }
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}
