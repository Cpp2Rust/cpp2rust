#![feature(arbitrary_self_types)]
extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn foo_0(v: RvalueRef<i32>) -> i32 {
    let v = v.as_pointer();
    return (v.read());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
    let i2: Ptr<i32> = temporary!(__tmp_0 = Rc::new(RefCell::new(5)));
    assert!(((i2.read()) == 5));
    let mut i3: i32 = ({ foo_0(RvalueRef::bind((i2).clone())) });
    assert!((i3 == 5));
    {
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(__tmp_1 = Rc::new(RefCell::new(5)));
                foo_0(RvalueRef::bind(__tmp_1.as_pointer()))
            }) == 5)
        )
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}
