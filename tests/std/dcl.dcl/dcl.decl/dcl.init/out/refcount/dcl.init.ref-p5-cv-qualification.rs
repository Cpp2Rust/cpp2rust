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
    let x: Value<i32> = Rc::new(RefCell::new(1));
    let read_only: Ptr<i32> = x.as_pointer();
    let unstable: Ptr<i32> = x.as_pointer();
    let read_only_unstable: Ptr<i32> = x.as_pointer();
    unstable.write(2);
    assert!(((read_only.read()) == 2));
    assert!(((read_only_unstable.read()) == 2));
    assert!(({ (read_only).clone() } == { (x.as_pointer()) }));
    assert!(({ (unstable).clone() } == { (x.as_pointer()) }));
    assert!(({ (read_only_unstable).clone() } == { (x.as_pointer()) }));
}
pub fn which_1(_a0: LvalueRef<i32>) -> i32 {
    let _a0 = _a0.as_pointer();
    return 1;
}
pub fn which_2(_a0: LvalueRef<Const<i32>>) -> i32 {
    let _a0 = _a0.as_pointer();
    return 2;
}
pub fn which_3(_a0: LvalueRef<Volatile<i32>>) -> i32 {
    let _a0 = _a0.as_pointer();
    return 3;
}
pub fn which_4(_a0: LvalueRef<Const<Volatile<i32>>>) -> i32 {
    let _a0 = _a0.as_pointer();
    return 4;
}
pub fn test_5() {
    let plain: Value<i32> = Rc::new(RefCell::new(0));
    let read_only: Value<i32> = Rc::new(RefCell::new(0));
    let unstable: Value<i32> = Rc::new(RefCell::new(0));
    let read_only_unstable: Value<i32> = Rc::new(RefCell::new(0));
    assert!((({ which_1(LvalueRef::bind(plain.as_pointer()),) }) == 1));
    assert!((({ which_2(LvalueRef::bind(read_only.as_pointer()),) }) == 2));
    assert!((({ which_3(LvalueRef::bind(unstable.as_pointer()),) }) == 3));
    assert!((({ which_4(LvalueRef::bind(read_only_unstable.as_pointer()),) }) == 4));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_5() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
