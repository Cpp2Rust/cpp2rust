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
    let x: Value<i32> = Rc::new(RefCell::new(1));
    let p: Value<Ptr<i32>> = Rc::new(RefCell::new((x.as_pointer())));
    {
        (*p.borrow()).with_mut(|__v| *__v = *__v + 1)
    };
    assert!(({ ((*x.borrow()) == 2) }));
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([1, 2])));
    (*p.borrow_mut()) = (a.decay().offset(1));
    {
        (*p.borrow()).with_mut(|__v| *__v = *__v + 1)
    };
    assert!(({ ((*a.borrow())[(0) as usize] == 1) && ((*a.borrow())[(1) as usize] == 3) }));
    PrefixDecrement::prefix_decrement((p.as_pointer()).bind_lvalue());
    {
        (*p.borrow()).with_mut(|__v| *__v = *__v + 1)
    };
    assert!(({ ((*a.borrow())[(0) as usize] == 2) && ((*a.borrow())[(1) as usize] == 3) }));
    (*p.borrow_mut()) = (x.as_pointer());
    {
        (*p.borrow()).with_mut(|__v| *__v = *__v + 1)
    };
    assert!(({ ((*x.borrow()) == 3) }));
    let mut p2: Ptr<i32> = (*p.borrow()).clone();
    {
        p2.with_mut(|__v| *__v = *__v + 1)
    };
    assert!(({ ((*x.borrow()) == 4) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
