#![feature(arbitrary_self_types)]
extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_0() {
    let l: Ptr<libcc2rs::StrongOrdering> = libcc2rs::strong_ordering_less();
    let e: Ptr<libcc2rs::StrongOrdering> = libcc2rs::strong_ordering_equal();
    let g: Ptr<libcc2rs::StrongOrdering> = libcc2rs::strong_ordering_greater();
    assert!(({ (l).clone() } == { (libcc2rs::strong_ordering_less()) }));
    assert!(({ (e).clone() } == { (libcc2rs::strong_ordering_equal()) }));
    assert!(({ (g).clone() } == { (libcc2rs::strong_ordering_greater()) }));
    assert!((libcc2rs::is_lt(({ (*l.upgrade().deref()) }))));
    assert!((libcc2rs::is_eq(({ (*e.upgrade().deref()) }))));
    assert!((libcc2rs::is_gt(({ (*g.upgrade().deref()) }))));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
