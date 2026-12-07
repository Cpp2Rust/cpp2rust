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
    let x: Value<i32> = Rc::new(RefCell::new(0));
    'loop_: while ({
        let __v: Value<i32> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        PostfixIncrement::postfix_increment(
            Ptr::clone(&__v.as_pointer()),
            (x.as_pointer()).bind_lvalue(),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    } < 100)
        && ((*x.borrow()) != 50)
    {
        PrefixIncrement::prefix_increment((x.as_pointer()).bind_lvalue());
    }
    assert!(({ ((*x.borrow()) == 101) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
