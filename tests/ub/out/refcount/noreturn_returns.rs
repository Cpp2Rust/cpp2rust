extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn other_0(mut x: Ptr<i32>) {
    x.with_mut(|__v| {
        __v.prefix_inc();
    });
}
pub fn returns_1(mut x: Ptr<i32>) -> ! {
    if ((x.read()) > 0) {
        panic!("ub: noreturn function returns");
    }
    ({ other_0(x) });
    panic!("ub: noreturn function returns");
}
pub fn falls_off_2(mut x: Ptr<i32>) -> ! {
    x.with_mut(|__v| {
        __v.prefix_inc();
    });
    panic!("ub: noreturn function returns")
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let x: Value<i32> = Rc::new(RefCell::new(0));
    ({ returns_1((x.as_pointer())) });
    ({ falls_off_2((x.as_pointer())) });
    0
}
pub fn __cpp2rust_init_globals() {}
