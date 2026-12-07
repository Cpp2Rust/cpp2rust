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
    let mut array: Ptr<i32> =
        Ptr::alloc_array((0..100_usize).map(|_| 0_i32).collect::<Box<[i32]>>());
    {
        let mut __tmp_0 = { (array).to_any() };
        __tmp_0.memset(
            (0) as u8,
            (::std::mem::size_of::<i32>() as usize).wrapping_mul(100_usize),
        );
        (__tmp_0).clone()
    };
    elem!(array, 99).write(-1_i32);
    {
        let p1: Value<Ptr<i32>> = Rc::new(RefCell::new((array).clone()));
        'loop_: while (((*p1.borrow()).read()) >= 0) {
            'for_body: {
                (*p1.borrow()).write(1);
            }
            PrefixIncrement::prefix_increment((p1.as_pointer()).bind_lvalue());
        }
    }
    let mut out: i32 = 0;
    {
        let p1: Value<Ptr<i32>> = Rc::new(RefCell::new((array).clone()));
        'loop_: while (((*p1.borrow()).read()) >= 0) {
            'for_body: {
                out += ((*p1.borrow()).read());
            }
            PrefixIncrement::prefix_increment((p1.as_pointer()).bind_lvalue());
        }
    }
    let mut p2: Ptr<i32> = (array).clone();
    p2.delete();
    assert!((out == 99));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
