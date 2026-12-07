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
    let mut x: i32 = 1;
    {
        let mut x: i32 = 2;
        assert!((x == 2));
        {
            let mut x: i32 = 3;
            assert!((x == 3));
        }
        assert!((x == 2));
    }
    assert!((x == 1));
    let mut sum: i32 = 0;
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < 3) {
            'for_body: {
                let mut y: i32 = (*i.borrow());
                {
                    let mut y: i32 = 10;
                    sum += y;
                }
                sum += y;
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    assert!((sum == 33));
    if (x == 1) {
        let mut x: i32 = 5;
        {
            let mut x: i32 = 6;
            assert!((x == 6));
        }
        assert!((x == 5));
    }
    assert!((x == 1));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
