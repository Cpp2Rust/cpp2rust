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
    let v: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::new()));
    ({
        let __tmp_0: Value<i32> = Rc::new(RefCell::new(1));
        {
            let __a1 = move_constructed(&__tmp_0.as_pointer());
            (*v.borrow_mut()).push(__a1)
        }
    });
    ({
        let __tmp_1: Value<i32> = Rc::new(RefCell::new(2));
        {
            let __a1 = move_constructed(&__tmp_1.as_pointer());
            (*v.borrow_mut()).push(__a1)
        }
    });
    ({
        let __tmp_2: Value<i32> = Rc::new(RefCell::new(3));
        {
            let __a1 = move_constructed(&__tmp_2.as_pointer());
            (*v.borrow_mut()).push(__a1)
        }
    });
    let mut square: i32 = 0;
    'loop_: for e1 in IterRange::new(v.decay().begin(), v.decay().end()) {
        let mut e1: i32 = (e1.iter_deref().read());
        'loop_: for e2 in IterRange::new(v.decay().begin(), v.decay().end()) {
            let mut e2: i32 = (e2.iter_deref().read());
            square += (e1 * e2);
        }
    }
    'loop_: for e1 in IterRange::new(v.decay().begin(), v.decay().end()) {
        let e1: Ptr<i32> = e1.iter_deref();
        'loop_: for e2 in IterRange::new(v.decay().begin(), v.decay().end()) {
            let e2: Ptr<i32> = e2.iter_deref();
            square += ({ (e1.read()) } * { (e2.read()) });
        }
    }
    'loop_: for e1 in IterRange::new(v.decay().begin(), v.decay().end()) {
        let e1: Ptr<i32> = e1.iter_deref();
        'loop_: for e2 in IterRange::new(v.decay().begin(), v.decay().end()) {
            let e2: Ptr<i32> = e2.iter_deref();
            square += ({ (e1.read()) } * { (e2.read()) });
        }
    }
    'loop_: for e1 in IterRange::new(v.decay().begin(), v.decay().end()) {
        let e1: Ptr<i32> = e1.iter_deref();
        'loop_: for e2 in IterRange::new(v.decay().begin(), v.decay().end()) {
            let e2: Ptr<i32> = e2.iter_deref();
            square += ({ (e1.read()) } * { (e2.read()) });
        }
    }
    let m: Value<Vec<Vec<i32>>> = Rc::new(RefCell::new(Vec::new()));
    let v1: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::new()));
    match (v1.as_pointer(),) {
        (__tmp_3,) => {
            let __a1 = move_constructed(&__tmp_3);
            (*m.borrow_mut()).push(__a1)
        }
    };
    let v2: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::new()));
    match (v2.as_pointer(),) {
        (__tmp_4,) => {
            let __a1 = move_constructed(&__tmp_4);
            (*m.borrow_mut()).push(__a1)
        }
    };
    let v3: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::new()));
    match (v3.as_pointer(),) {
        (__tmp_5,) => {
            let __a1 = move_constructed(&__tmp_5);
            (*m.borrow_mut()).push(__a1)
        }
    };
    'loop_: for row in IterRange::new(m.decay().begin(), m.decay().end()) {
        let row: Ptr<Vec<i32>> = row.iter_deref();
        'loop_: for col in IterRange::new(row.decay().begin(), row.decay().end()) {
            let col: Ptr<i32> = col.iter_deref();
            square += (col.read());
        }
    }
    assert!((square == 144));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
