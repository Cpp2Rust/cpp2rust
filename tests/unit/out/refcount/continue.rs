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
    let out: Value<i32> = Rc::new(RefCell::new(0));
    let i: Value<i32> = Rc::new(RefCell::new(0));
    'loop_: while ((*i.borrow()) < 10) {
        if (((*i.borrow()) % 2) == 0) {
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
            continue 'loop_;
        }
        PrefixIncrement::prefix_increment((out.as_pointer()).bind_lvalue());
        PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
    }
    {
        let j: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*j.borrow()) < 10) {
            'for_body: {
                if (((*i.borrow()) % 2) == 0) {
                    break 'for_body;
                }
                PrefixIncrement::prefix_increment((out.as_pointer()).bind_lvalue());
            }
            PrefixIncrement::prefix_increment((j.as_pointer()).bind_lvalue());
        }
    }
    {
        let k1: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*k1.borrow()) < 5) {
            'for_body: {
                {
                    let k2: Value<i32> = Rc::new(RefCell::new(0));
                    'loop_: while ((*k2.borrow()) < 5) {
                        'for_body: {
                            let k3: Value<i32> = Rc::new(RefCell::new(0));
                            'loop_: while ((*k3.borrow()) < 5) {
                                if (((((*k1.borrow()) + (*k2.borrow())) + (*k3.borrow())) % 2) == 0)
                                {
                                    PrefixIncrement::prefix_increment(
                                        (k3.as_pointer()).bind_lvalue(),
                                    );
                                    continue 'loop_;
                                }
                                PrefixIncrement::prefix_increment((out.as_pointer()).bind_lvalue());
                                PrefixIncrement::prefix_increment((k3.as_pointer()).bind_lvalue());
                            }
                            if ((((*k1.borrow()) + (*k2.borrow())) % 2) == 0) {
                                break 'for_body;
                            }
                            PrefixIncrement::prefix_increment((out.as_pointer()).bind_lvalue());
                        }
                        PrefixIncrement::prefix_increment((k2.as_pointer()).bind_lvalue());
                    }
                }
                if (((*k1.borrow()) % 2) == 0) {
                    break 'for_body;
                }
                PrefixIncrement::prefix_increment((out.as_pointer()).bind_lvalue());
            }
            PrefixIncrement::prefix_increment((k1.as_pointer()).bind_lvalue());
        }
    }
    assert!(({ ((*out.borrow()) == 81) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
