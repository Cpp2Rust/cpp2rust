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
    let arr2: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([2, 2])));
    (*arr2.borrow_mut())[(0) as usize] = 3;
    (*arr2.borrow_mut())[(1) as usize] = 4;
    let mut arr2_ptr: Ptr<i32> = arr2.decay();
    elem!(arr2_ptr, 0).write(5);
    elem!(arr2_ptr, 1).write(6);
    let arr2_ref1: Ptr<i32> = arr2.decay().offset(1);
    arr2_ref1.write(7);
    assert!(({ (((*arr2.borrow())[(0) as usize] + (*arr2.borrow())[(1) as usize]) == 12) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
