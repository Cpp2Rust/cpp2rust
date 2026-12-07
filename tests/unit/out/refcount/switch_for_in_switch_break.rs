extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn for_in_switch_break_0(mut n: i32) -> i32 {
    let mut r: i32 = 0;
    'switch: {
        match { n } {
            __v if __v == 0 => {
                {
                    let i: Value<i32> = Rc::new(RefCell::new(0));
                    'loop_: while ((*i.borrow()) < 10) {
                        'for_body: {
                            if ((*i.borrow()) == 3) {
                                break 'loop_;
                            }
                            r += (*i.borrow());
                        }
                        PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
                    }
                }
                r += 100;
                break 'switch;
            }
            _ => {
                r = -1_i32;
                break 'switch;
            }
        }
    };
    return r;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!((({ for_in_switch_break_0(0,) }) == 103));
    assert!((({ for_in_switch_break_0(99,) }) == -1_i32));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
