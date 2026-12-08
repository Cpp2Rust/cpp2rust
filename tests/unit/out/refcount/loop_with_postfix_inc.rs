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
    let mut x: i32 = 0;
    'loop_: while (TrivialPostfixIncrement::postfix_increment(&mut x) < 100) && (x != 50) {
        TrivialPrefixIncrement::prefix_increment(&mut x);
    }
    assert!((x == 101));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
