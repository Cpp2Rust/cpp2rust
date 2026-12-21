#![feature(arbitrary_self_types)]
extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn fallthrough_into_block_0(mut x: i32) -> i32 {
    let mut r: i32 = 0;
    switch!(match x {
        __v if __v == 1 => {
            r += 1;
        }
        __v if __v == 2 => {
            {
                let mut tmp: i32 = (r * 10);
                r = (tmp + 5);
                break;
            }
        }
        _ => {
            r = -1_i32;
            break;
        }
    });
    return r;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!((({ fallthrough_into_block_0(1,) }) == 15));
    assert!((({ fallthrough_into_block_0(2,) }) == 5));
    assert!((({ fallthrough_into_block_0(99,) }) == -1_i32));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
