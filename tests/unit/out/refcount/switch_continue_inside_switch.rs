extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn continue_inside_switch_0(mut n: i32) -> i32 {
    let mut r: i32 = 0;
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < n) {
            'for_body: {
                'switch: {
                    match { (*i.borrow()) } {
                        __v if __v == 0 || __v == 2 || __v == 4 => {
                            break 'for_body;
                        }
                        _ => {
                            r += (*i.borrow());
                            break 'switch;
                        }
                    }
                };
                r += 1000;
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
    assert!((({ continue_inside_switch_0(6,) }) == (((1 + 3) + 5) + (3 * 1000))));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
