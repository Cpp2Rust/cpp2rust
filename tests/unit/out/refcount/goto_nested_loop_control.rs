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
    let visits: Value<i32> = Rc::new(RefCell::new(0));
    let tail: Value<i32> = Rc::new(RefCell::new(0));
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < 3) {
            'for_body: {
                goto_block!({
                    '__entry: {}
                    'outer: {
                        PrefixIncrement::prefix_increment((visits.as_pointer()).bind_lvalue());
                        {
                            goto_block!({
                                '__entry: {}
                                'inner: {
                                    if ((*i.borrow()) == 0) {
                                        break 'loop_;
                                    }
                                }
                            });
                        }
                        PrefixIncrement::prefix_increment((tail.as_pointer()).bind_lvalue());
                    }
                });
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    assert!(({ ((*visits.borrow()) == 1) }));
    assert!(({ ((*tail.borrow()) == 0) }));
    (*visits.borrow_mut()) = 0;
    (*tail.borrow_mut()) = 0;
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < 3) {
            'for_body: {
                switch!(match (*i.borrow()) {
                    __v if __v == 0 => {
                        {
                            goto_block!({
                                '__entry: {}
                                'switch_outer: {
                                    PrefixIncrement::prefix_increment(
                                        (visits.as_pointer()).bind_lvalue(),
                                    );
                                    {
                                        goto_block!({
                                            '__entry: {}
                                            'switch_inner: {
                                                if ((*i.borrow()) == 0) {
                                                    break;
                                                }
                                            }
                                        });
                                    }
                                    PrefixIncrement::prefix_increment(
                                        (tail.as_pointer()).bind_lvalue(),
                                    );
                                }
                            });
                        }
                    }
                    __v if __v == 1 => {
                        (*tail.borrow_mut()) += 10;
                        break;
                    }
                    _ => {
                        (*tail.borrow_mut()) += 100;
                        break;
                    }
                });
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    assert!(({ ((*visits.borrow()) == 1) }));
    assert!(({ ((*tail.borrow()) == 110) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
