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
    let x: Value<i32> = Rc::new(RefCell::new(5));
    let p: Value<Ptr<i32>> = Rc::new(RefCell::new((x.as_pointer())));
    return ((PrefixIncrement::prefix_increment((p.as_pointer()).bind_lvalue())
        .as_pointer()
        .read())
    .read());
}
pub fn __cpp2rust_init_globals() {}
