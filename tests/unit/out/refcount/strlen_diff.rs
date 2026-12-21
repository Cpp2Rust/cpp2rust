#![feature(arbitrary_self_types)]
extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn strlen_0(mut s: Ptr<i8>) -> usize {
    let mut begin: Ptr<i8> = (s).clone();
    'loop_: while ((s.read()) != 0) {
        s.prefix_inc();
    }
    return (((s - begin) as i64) as usize);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        ('s' as i8),
        ('t' as i8),
        ('r' as i8),
        ('i' as i8),
        ('n' as i8),
        ('g' as i8),
        ('\0' as i8),
    ])));
    assert!((({ strlen_0((s.decay().offset(0)),) }) == 6_usize));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
