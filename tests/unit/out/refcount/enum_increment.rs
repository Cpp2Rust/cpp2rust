#![feature(arbitrary_self_types)]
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
pub const color_COLOR_LAST: color = 3;
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut count: i32 = 0;
    {
        let mut c: color = color_RED;
        'loop_: while ((c as u32) < ((color_COLOR_LAST as i32) as u32)) {
            'for_body: {
                count.postfix_inc();
            }
            c.postfix_inc();
        }
    }
    assert!((count == 3));
    let mut c: color = color_RED;
    assert!(((c.postfix_inc() as u32) == ((color_RED as i32) as u32)));
    assert!((((*c.prefix_inc()) as u32) == ((color_BLUE as i32) as u32)));
    assert!(((c.postfix_dec() as u32) == ((color_BLUE as i32) as u32)));
    assert!((((*c.prefix_dec()) as u32) == ((color_RED as i32) as u32)));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
