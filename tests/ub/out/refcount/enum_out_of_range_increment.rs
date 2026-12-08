extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub type color = u32;
pub const color_RED: color = 0;
pub const color_GREEN: color = 1;
pub const color_BLUE: color = 2;
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut c: color = color_BLUE;
    TrivialPostfixIncrement::postfix_increment(&mut c);
    return if ((c as u32) == ((color_RED as i32) as u32)) {
        0
    } else {
        1
    };
}
pub fn __cpp2rust_init_globals() {}
