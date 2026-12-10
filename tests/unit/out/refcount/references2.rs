extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn change_0(p: Ptr<Option<Value<i32>>>) {
    let q: Value<Option<Value<i32>>> = Rc::new(RefCell::new({
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Some(Rc::new(RefCell::new(
            (temporary!(__tmp_0 = Rc::new(RefCell::new(7))).read()),
        )))
    }));
    let _dtor_q =
        std::mem::DropGuard::new(q.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    p.with_mut(|__b0| {
        (*__b0) = (*q.borrow_mut()).take();
    });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<Option<Value<i32>>> = Rc::new(RefCell::new({
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Some(Rc::new(RefCell::new(
            (temporary!(__tmp_1 = Rc::new(RefCell::new(5))).read()),
        )))
    }));
    let _dtor_a =
        std::mem::DropGuard::new(a.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    ({ change_0(a.as_pointer()) });
    assert!(((({ (*a.borrow()).as_pointer() }).read()) == 7));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
