extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn classify_0(mut n: i32) -> i32 {
    let ret: Value<i32> = Rc::new(RefCell::new(0_i32));
    goto_block!({
        '__entry: {
            *ret.borrow_mut() = 0;
            if (n < 0) {
                goto!('error);
            }
            if (n == 0) {
                goto!('out);
            }
            (*ret.borrow_mut()) = n;
            goto!('out);
        }
        'error: {
            (*ret.borrow_mut()) = -1_i32;
        }
        'out: {
            return (*ret.borrow());
        }
    });
    panic!("ub: non-void function does not return a value")
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!((({ classify_0(5,) }) == 5));
    assert!((({ classify_0(0,) }) == 0));
    assert!((({ classify_0(-2_i32,) }) == -1_i32));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
