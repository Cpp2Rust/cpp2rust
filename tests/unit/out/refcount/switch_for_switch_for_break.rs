extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn for_switch_for_break_0(mut n: i32) -> i32 {
    let mut r: i32 = 0;
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < n) {
            'for_body: {
                'switch: {
                    match { (*i.borrow()) } {
                        __v if __v == 1 => {
                            {
                                let j: Value<i32> = Rc::new(RefCell::new(0));
                                'loop_: while ((*j.borrow()) < 10) {
                                    'for_body: {
                                        if ((*j.borrow()) == 2) {
                                            break 'loop_;
                                        }
                                        r += 1;
                                    }
                                    PrefixIncrement::prefix_increment(
                                        (j.as_pointer()).bind_lvalue(),
                                    );
                                }
                            }
                            r += 100;
                            break 'switch;
                        }
                        _ => {
                            r += 10;
                            break 'switch;
                        }
                    }
                };
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    return r;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!((({ for_switch_for_break_0(3,) }) == 122));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
