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
    let arr: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        67305985_u32,
        134678021_u32,
    ])));
    let mut bytes: Ptr<u8> = arr.decay().reinterpret_cast::<u8>();
    assert!((((elem!(bytes, 3).read()) as i32) == 4));
    assert!((((elem!(bytes, 4).read()) as i32) == 5));
    elem!(bytes, 3).write(255_u8);
    assert!(({ ((*arr.borrow())[(0) as usize] == 4278387201_u32) }));
    elem!(bytes, 4).write(170_u8);
    assert!(({ ((*arr.borrow())[(1) as usize] == 134678186_u32) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
