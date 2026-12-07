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
    let N: Value<i32> = Rc::new(RefCell::new(5));
    let mut arr1: [i32; 5] = [0, 0, 0, 0, 0];
    let mut arr2: [i32; 5] = [1, 1, 1, 1, 1];
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < (*N.borrow())) {
            'for_body: {
                arr1[(*i.borrow()) as usize] = ((*i.borrow()) + arr2[(*i.borrow()) as usize]);
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    let mut fatorial: i32 = 1;
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < (*N.borrow())) {
            'for_body: {
                fatorial *= arr1[(*i.borrow()) as usize];
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    assert!((fatorial == 120));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
