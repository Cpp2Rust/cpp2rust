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
    let p: Value<Option<Value<i32>>> = Rc::new(RefCell::new({
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Some(Rc::new(RefCell::new(
            (temporary!(__tmp_0 = Rc::new(RefCell::new(10))).read()),
        )))
    }));
    let _dtor_p =
        std::mem::DropGuard::new(p.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    {
        ({ (*p.borrow()).as_pointer() }).with_mut(|__v| *__v = *__v + 5)
    };
    {
        ({ (*p.borrow()).as_pointer() }).with_mut(|__v| *__v = *__v - 3)
    };
    {
        ({ (*p.borrow()).as_pointer() }).with_mut(|__v| *__v = *__v * 2)
    };
    let q: Value<Option<Value<i32>>> = Rc::new(RefCell::new({
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Some(Rc::new(RefCell::new(
            (temporary!(__tmp_1 = Rc::new(RefCell::new(1))).read()),
        )))
    }));
    let _dtor_q =
        std::mem::DropGuard::new(q.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    let mut sum: i32 =
        ((({ (*p.borrow()).as_pointer() }).read()) + (({ (*q.borrow()).as_pointer() }).read()));
    assert!((sum == 25));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
