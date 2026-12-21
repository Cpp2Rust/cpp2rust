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
    let N: Value<i32> = Rc::new(RefCell::new(5));
    let mut A: Ptr<i32> = Ptr::alloc_array(
        (0..((*N.borrow()) as usize))
            .map(|_| 0_i32)
            .collect::<Box<[i32]>>(),
    );
    A.delete();
    let N2: Ptr<i32> = N.as_pointer();
    let mut A2: Ptr<i32> = Ptr::alloc_array(
        (0..((N2.read()) as usize))
            .map(|_| 0_i32)
            .collect::<Box<[i32]>>(),
    );
    A2.delete();
    return 0;
}
pub fn __cpp2rust_init_globals() {}
