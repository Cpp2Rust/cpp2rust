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
    let mut N: i32 = 3;
    let mut arr: Ptr<i32> =
        Ptr::alloc_array((0..(N as usize)).map(|_| 0_i32).collect::<Box<[i32]>>());
    {
        let mut __tmp_0 = { (arr).to_any() };
        __tmp_0.memset(
            (1) as u8,
            (::std::mem::size_of::<i32>() as usize).wrapping_mul((N as usize)),
        );
        (__tmp_0).clone()
    };
    let mut sum: i32 = 0;
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < N) {
            'for_body: {
                sum += (elem!(arr, (*i.borrow())).read());
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    arr.delete();
    assert!((sum == 50529027));
    let bytes: Value<Box<[u8]>> =
        Rc::new(RefCell::new((0..4).map(|_| 0_u8).collect::<Box<[u8]>>()));
    let mut fill: u8 = 7_u8;
    let mut n: i32 = 2;
    {
        let mut __tmp_1 = { (bytes.decay().offset(0)).to_any() };
        __tmp_1.memset(((fill as i32) + 1) as u8, (n as usize));
        (__tmp_1).clone()
    };
    {
        let mut __tmp_2 = { (bytes.decay().offset(n)).to_any() };
        __tmp_2.memset((fill as i32) as u8, ((4 - n) as usize));
        (__tmp_2).clone()
    };
    assert!(
        ({
            (((((*bytes.borrow())[(0) as usize] as i32) == 8)
                && (((*bytes.borrow())[(1) as usize] as i32) == 8))
                && (((*bytes.borrow())[(2) as usize] as i32) == 7))
                && (((*bytes.borrow())[(3) as usize] as i32) == 7)
        })
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
