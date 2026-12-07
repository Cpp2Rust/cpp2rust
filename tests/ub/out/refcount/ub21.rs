extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn strlen_0(s: Ptr<i8>) -> usize {
    let s: Value<Ptr<i8>> = Rc::new(RefCell::new(s));
    let count: Value<usize> = Rc::new(RefCell::new(0_usize));
    'loop_: while (({
        let __v: Value<Ptr<i8>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        PostfixIncrement::postfix_increment(
            Ptr::clone(&__v.as_pointer()),
            (s.as_pointer()).bind_lvalue(),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }
    .read())
        != 0)
    {
        PrefixIncrement::prefix_increment((count.as_pointer()).bind_lvalue());
    }
    return (*count.borrow());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::new([
        ('s' as i8),
        ('t' as i8),
        ('r' as i8),
    ])));
    return (({ strlen_0(s.decay()) }) as i32);
}
pub fn __cpp2rust_init_globals() {}
