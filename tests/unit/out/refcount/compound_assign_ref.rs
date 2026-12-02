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
    let mut v: Vec<i32> = Vec::new();
    ({
        let __tmp_0: Value<i32> = Rc::new(RefCell::new(10));
        {
            let __a1 = move_constructed(&__tmp_0.as_pointer());
            v.push(__a1)
        }
    });
    v[0] += 5;
    assert!((v[0] == 15));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
