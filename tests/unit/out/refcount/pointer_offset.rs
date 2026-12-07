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
    let mut out: i32 = 0;
    let arr: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([1, 2, 3, 4, 0])));
    {
        let ptr: Value<Ptr<i32>> = Rc::new(RefCell::new((arr.decay().offset(0))));
        'loop_: while (((*ptr.borrow()).read()) != 0) {
            'for_body: {
                out += ((*ptr.borrow()).read());
            }
            PrefixIncrement::prefix_increment((ptr.as_pointer()).bind_lvalue());
        }
    }
    {
        let ptr: Value<Ptr<i32>> = Rc::new(RefCell::new((arr.decay().offset(1))));
        'loop_: while (((*ptr.borrow()).read()) != 4) {
            'for_body: {
                out += ((*ptr.borrow()).read());
            }
            PrefixIncrement::prefix_increment((ptr.as_pointer()).bind_lvalue());
        }
    }
    {
        let ptr: Value<Ptr<i32>> = Rc::new(RefCell::new((arr.decay().offset(4))));
        'loop_: while (((*ptr.borrow()).read()) != 1) {
            'for_body: {
                out += ((*ptr.borrow()).read());
            }
            PrefixDecrement::prefix_decrement((ptr.as_pointer()).bind_lvalue());
        }
    }
    {
        let ptr: Value<Ptr<i32>> = Rc::new(RefCell::new((arr.decay().offset(3))));
        'loop_: while (((*ptr.borrow()).read()) != 2) {
            'for_body: {
                out += ((*ptr.borrow()).read());
            }
            PrefixDecrement::prefix_decrement((ptr.as_pointer()).bind_lvalue());
        }
    }
    {
        let mut ptr: Ptr<i32> = (arr.decay().offset(0));
        'loop_: while ((ptr.read()) != 0) {
            'for_body: {
                out += (ptr.read());
            }
            ptr = ptr.offset((1) as isize);
        }
    }
    let mut ptr: Ptr<i32> = (arr.decay().offset(0));
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < 5) {
            'for_body: {
                out += (elem!(ptr, (*i.borrow())).read());
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    assert!((out == 51));
    let mut step: i64 = 2_i64;
    let mut offset: Ptr<i32> = arr.decay().offset((step) as isize);
    assert!(({ ({ (offset.read()) } == { (*arr.borrow())[(2) as usize] }) }));
    offset = offset.offset(-((step) as isize));
    assert!(({ (offset).clone() } == { (arr.decay().offset(0)) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
