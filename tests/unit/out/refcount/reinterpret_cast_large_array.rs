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
    let mut N: i32 = 10000;
    let mut arr: Ptr<u32> =
        Ptr::alloc_array((0..(N as usize)).map(|_| 0_u32).collect::<Box<[u32]>>());
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < N) {
            'for_body: {
                {
                    let __place = elem!(arr, (*i.borrow()));
                    __place.write(0_u32)
                };
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    elem!(arr, (N - 1)).write(3148519816_u32);
    let mut words: Ptr<u16> = arr.reinterpret_cast::<u16>();
    assert!((((elem!(words, ((N * 2) - 1)).read()) as i32) == 48042));
    assert!((((elem!(words, ((N * 2) - 2)).read()) as i32) == 39304));
    arr.delete();
    return 0;
}
pub fn __cpp2rust_init_globals() {}
