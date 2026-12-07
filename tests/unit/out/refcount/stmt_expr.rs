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
    let mut x: i32 = {
        let mut a: i32 = 1;
        let mut b: i32 = 2;
        (a + b)
    };
    assert!((x == 3));
    let counter: Value<i32> = Rc::new(RefCell::new(0));
    let mut y: i32 = {
        PrefixIncrement::prefix_increment((counter.as_pointer()).bind_lvalue());
        ((*counter.borrow()) * 10)
    };
    assert!((y == 10));
    assert!(({ ((*counter.borrow()) == 1) }));
    let mut z: i32 = {
        let mut v: i32 = 5;
        if (v > 0) {
            v = (v * 2);
        }
        v
    };
    assert!((z == 10));
    assert!(
        ({
            let mut inner: i32 = {
                let mut a: i32 = 100;
                a
            };
            inner
        } == 100)
    );
    {
        PrefixIncrement::prefix_increment((counter.as_pointer()).bind_lvalue())
    };
    {
        if ((*counter.borrow()) != 2) {
            (*counter.borrow_mut()) = 2;
        }
    };
    assert!(({ ((*counter.borrow()) == 2) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
