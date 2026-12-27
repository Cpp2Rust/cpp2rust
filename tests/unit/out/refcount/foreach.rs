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
    object!(mut v, (CxxVector<i32>), |v| CxxVector::construct((v), ()));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 10) {
            'for_body: {
                CxxVector::push_back((&mut v), (i));
            }
            i.prefix_inc();
        }
    }
    let mut sum: i32 = 0;
    {
        let __begin1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v).begin()));
        let __end1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: i32 =
                ((Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read());
            sum += x;
        }
    }
    assert!((sum == 45));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
