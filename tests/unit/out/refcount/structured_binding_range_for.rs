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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Pair {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub second: i32,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let arr: Value<Box<[Pair]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Pair {
            first: 1,
            second: 2,
        },
        Pair {
            first: 3,
            second: 4,
        },
        Pair {
            first: 5,
            second: 6,
        },
    ])));
    {
        let __begin1: Value<Ptr<Pair>> = Rc::new(RefCell::new(arr.decay()));
        let __end1: Value<Ptr<Pair>> = Rc::new(RefCell::new(arr.decay().offset((3_i64) as isize)));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let __decomp_0: Ptr<Pair> = (*__begin1.borrow()).clone();
            {
                let __rhs = __decomp_0.with(|__s| __s.second);
                field!(__decomp_0, first).with_mut(|__v| *__v = *__v + __rhs)
            };
        }
    }
    assert!(({ (*arr.borrow())[(0) as usize].first } == 3));
    assert!(({ (*arr.borrow())[(2) as usize].first } == 11));
    {
        let __begin1: Value<Ptr<Pair>> = Rc::new(RefCell::new(arr.decay()));
        let __end1: Value<Ptr<Pair>> = Rc::new(RefCell::new(arr.decay().offset((3_i64) as isize)));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let __decomp_1: Value<Pair> =
                Rc::new(RefCell::new((*(*__begin1.borrow()).upgrade().deref())));
            (*__decomp_1.borrow_mut()).first = 0;
            (*__decomp_1.borrow_mut()).second = 0;
        }
    }
    assert!(({ (*arr.borrow())[(1) as usize].first } == 7));
    assert!(({ (*arr.borrow())[(1) as usize].second } == 4));
    let mut sum: i32 = 0;
    {
        let __begin1: Value<Ptr<Pair>> = Rc::new(RefCell::new(arr.decay()));
        let __end1: Value<Ptr<Pair>> = Rc::new(RefCell::new(arr.decay().offset((3_i64) as isize)));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let __decomp_2: Ptr<Pair> = (*__begin1.borrow()).clone();
            sum += (__decomp_2.with(|__s| __s.first) * __decomp_2.with(|__s| __s.second));
        }
    }
    assert!((sum == (((3 * 2) + (7 * 4)) + (11 * 6))));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
