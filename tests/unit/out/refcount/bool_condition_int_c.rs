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
    let mut n: i32 = 3;
    let mut zero: i32 = 0;
    let mut u: u32 = 4_u32;
    let mut ul: u64 = 5_u64;
    let mut ll: i64 = 6_i64;
    let mut ch: i8 = (('a' as i32) as i8);
    if (n != 0) {
        assert!(true);
    }
    if !(n != 0) {
        assert!(false);
    }
    if (zero != 0) {
        assert!(false);
    }
    if !(zero != 0) {
        assert!(true);
    }
    if (u != 0) {
        assert!(true);
    }
    if (ul != 0) {
        assert!(true);
    }
    if (ll != 0) {
        assert!(true);
    }
    if (ch != 0) {
        assert!(true);
    }
    let loop_count: Value<i32> = Rc::new(RefCell::new(0));
    let counter: Value<i32> = Rc::new(RefCell::new(3));
    'loop_: while ((*counter.borrow()) != 0) {
        PrefixDecrement::prefix_decrement((counter.as_pointer()).bind_lvalue());
        PrefixIncrement::prefix_increment((loop_count.as_pointer()).bind_lvalue());
    }
    assert!(({ ((*loop_count.borrow()) == 3) }));
    {
        let i: Value<i32> = Rc::new(RefCell::new(5));
        'loop_: while ((*i.borrow()) != 0) {
            'for_body: {
                PrefixIncrement::prefix_increment((loop_count.as_pointer()).bind_lvalue());
            }
            PrefixDecrement::prefix_decrement((i.as_pointer()).bind_lvalue());
        }
    }
    assert!(({ ((*loop_count.borrow()) == 8) }));
    let mut t: i32 = if (n != 0) { 100 } else { 200 };
    assert!((t == 100));
    let mut t2: i32 = if (zero != 0) { 100 } else { 200 };
    assert!((t2 == 200));
    let mut t7: i32 = (!(n != 0) as i32);
    assert!((t7 == 0));
    let mut t8: i32 = (!(zero != 0) as i32);
    assert!((t8 == 1));
    let mut b1: bool = (n != 0);
    assert!(b1);
    return 0;
}
pub fn __cpp2rust_init_globals() {}
