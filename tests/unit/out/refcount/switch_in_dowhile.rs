extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn switch_in_dowhile_0(mut n: i32) -> i32 {
    let mut r: i32 = 0;
    let i: Value<i32> = Rc::new(RefCell::new(0));
    let mut __do_while = true;
    'loop_: while __do_while || ((*i.borrow()) < n) {
        __do_while = false;
        'switch: {
            match { (*i.borrow()) } {
                __v if __v == 0 => {
                    r += 1;
                    break 'switch;
                }
                __v if __v == 1 => {
                    r += 10;
                    break 'switch;
                }
                _ => {
                    r += 100;
                    break 'switch;
                }
            }
        };
        PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
    }
    return r;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!((({ switch_in_dowhile_0(1,) }) == 1));
    assert!((({ switch_in_dowhile_0(3,) }) == ((1 + 10) + 100)));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
