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
    let arr: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        120_u8, 86_u8, 52_u8, 18_u8, 239_u8, 205_u8, 171_u8, 144_u8,
    ])));
    let mut dwords: Ptr<u32> = arr.decay().reinterpret_cast::<u32>();
    assert!(((elem!(dwords, 0).read()) == 305419896_u32));
    assert!(((elem!(dwords, 1).read()) == 2427178479_u32));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
