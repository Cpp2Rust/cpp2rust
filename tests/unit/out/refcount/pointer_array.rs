extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(24)]
pub struct StackArray {
    #[offset(0)]
    #[byte_size(24)]
    #[array_len(3)]
    pub arr: Box<[Ptr<i32>]>,
}
pub fn IncrementAll_0(s: Ptr<StackArray>) {
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < 3) {
            'for_body: {
                {
                    let __place = (array_elem!(s, arr, (*i.borrow())).read());
                    __place.with_mut(|__v| *__v = *__v + 1)
                };
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let x: Value<i32> = Rc::new(RefCell::new(0));
    let s: Value<StackArray> = Rc::new(RefCell::new(StackArray {
        arr: Box::new([(x.as_pointer()), (x.as_pointer()), (x.as_pointer())]),
    }));
    ({ IncrementAll_0(s.as_pointer()) });
    assert!(({ ((*x.borrow()) == 3) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
