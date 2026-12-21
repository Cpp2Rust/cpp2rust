#![feature(arbitrary_self_types)]
extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct StackArray {
    #[offset(0)]
    #[byte_size(24)]
    #[array_len(3)]
    pub arr: Box<[Ptr<i32>]>,
}
pub fn IncrementAll_0(s: LvalueRef<StackArray>) {
    let s = s.as_pointer();
    {
        let mut i: i32 = 0;
        'loop_: while (i < 3) {
            'for_body: {
                {
                    (array_elem!(s, arr, i).read()).with_mut(|__v| *__v = *__v + 1)
                };
            }
            i.prefix_inc();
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
        arr: Box::<[_]>::from([(x.as_pointer()), (x.as_pointer()), (x.as_pointer())]),
    }));
    ({ IncrementAll_0(LvalueRef::bind(s.as_pointer())) });
    assert!(({ ((*x.borrow()) == 3) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
