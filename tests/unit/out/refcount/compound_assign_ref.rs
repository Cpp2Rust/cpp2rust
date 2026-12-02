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
    let v: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::new()));
    ({
        let __tmp_0: Value<i32> = Rc::new(RefCell::new(10));
        MoveConstructible::push_moved(&v.as_pointer(), __tmp_0.as_pointer())
    });
    {
        v.decay().with_mut(|__v| *__v = *__v + 5)
    };
    assert!(((v.decay().read()) == 15));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
