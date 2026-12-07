extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn loopctl_0() -> i32 {
    let mut sum: i32 = 0;
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < 5) {
            'for_body: {
                goto_block!({
                    '__entry: {
                        if ((*i.borrow()) == 1) {
                            break 'for_body;
                        }
                        if ((*i.borrow()) == 4) {
                            break 'loop_;
                        }
                        goto!('add);
                    }
                    'add: {
                        sum += 1;
                    }
                });
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    return sum;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!((({ loopctl_0() }) == 3));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
