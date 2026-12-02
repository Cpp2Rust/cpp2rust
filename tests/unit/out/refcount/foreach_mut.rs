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
    let v1: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::new()));
    ({
        let __tmp_0: Value<i32> = Rc::new(RefCell::new(1));
        {
            let __a1 = move_constructed(&__tmp_0.as_pointer());
            (*v1.borrow_mut()).push(__a1)
        }
    });
    ({
        let __tmp_1: Value<i32> = Rc::new(RefCell::new(2));
        {
            let __a1 = move_constructed(&__tmp_1.as_pointer());
            (*v1.borrow_mut()).push(__a1)
        }
    });
    ({
        let __tmp_2: Value<i32> = Rc::new(RefCell::new(3));
        {
            let __a1 = move_constructed(&__tmp_2.as_pointer());
            (*v1.borrow_mut()).push(__a1)
        }
    });
    let mut sum: i32 = 0;
    'loop_: for x in IterRange::new(v1.decay().begin(), v1.decay().end()) {
        let mut x: i32 = (x.iter_deref().read());
        sum += (*x.prefix_inc());
    }
    'loop_: for x in IterRange::new(v1.decay().begin(), v1.decay().end()) {
        let mut x: i32 = (x.iter_deref().read());
        sum += x;
    }
    'loop_: for x in IterRange::new(v1.decay().begin(), v1.decay().end()) {
        let x: Ptr<i32> = x.iter_deref();
        {
            x.with_mut(|__v| *__v = *__v + 10)
        };
    }
    'loop_: for x in IterRange::new(v1.decay().begin(), v1.decay().end()) {
        let x: Ptr<i32> = x.iter_deref();
        sum += (x.read());
    }
    let v2: Value<Vec<Ptr<i32>>> = Rc::new(RefCell::new(Vec::new()));
    match (Rc::new(RefCell::new((v1.decay().offset(0_usize)))).as_pointer(),) {
        (__tmp_3,) => {
            let __a1 = move_constructed(&(__tmp_3).clone());
            (*v2.borrow_mut()).push(__a1)
        }
    };
    match (Rc::new(RefCell::new((v1.decay().offset(1_usize)))).as_pointer(),) {
        (__tmp_4,) => {
            let __a1 = move_constructed(&(__tmp_4).clone());
            (*v2.borrow_mut()).push(__a1)
        }
    };
    match (Rc::new(RefCell::new((v1.decay().offset(2_usize)))).as_pointer(),) {
        (__tmp_5,) => {
            let __a1 = move_constructed(&(__tmp_5).clone());
            (*v2.borrow_mut()).push(__a1)
        }
    };
    'loop_: for p in IterRange::new(v2.decay().begin(), v2.decay().end()) {
        let mut p: Ptr<i32> = (p.iter_deref().read());
        {
            p.with_mut(|__v| *__v = *__v + 5)
        };
    }
    'loop_: for p in IterRange::new(v2.decay().begin(), v2.decay().end()) {
        let mut p: Ptr<i32> = (p.iter_deref().read());
        sum += (p.read());
    }
    'loop_: for p in IterRange::new(v2.decay().begin(), v2.decay().end()) {
        let mut p: Ptr<i32> = (p.iter_deref().read());
        {
            p.with_mut(|__v| *__v = *__v + 5)
        };
    }
    'loop_: for p in IterRange::new(v2.decay().begin(), v2.decay().end()) {
        let mut p: Ptr<i32> = (p.iter_deref().read());
        sum += (p.read());
    }
    assert!((sum == 168));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
