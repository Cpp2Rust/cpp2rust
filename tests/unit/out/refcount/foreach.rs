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
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < 10) {
            'for_body: {
                CopyConstructible::push_copied(&v.as_pointer(), i.as_pointer());
            }
            (*i.borrow_mut()).prefix_inc();
        }
    }
    let mut sum: i32 = 0;
    'loop_: for x in IterRange::new(v.decay().begin(), v.decay().end()) {
        let mut x: i32 = (x.iter_deref().read());
        sum += x;
    }
    assert!((sum == 45));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
