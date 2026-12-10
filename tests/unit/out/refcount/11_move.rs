extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn change_0(n: Ptr<Option<Value<i32>>>) {
    let m: Value<Option<Value<i32>>> = Rc::new(RefCell::new({
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Some(Rc::new(RefCell::new(
            (temporary!(__tmp_0 = Rc::new(RefCell::new(20))).read()),
        )))
    }));
    let _dtor_m =
        std::mem::DropGuard::new(m.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    n.with_mut(|__b0| {
        (*__b0) = (*m.borrow_mut()).take();
    });
    assert!(({ (*m.borrow()).as_pointer() }).is_null());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let n: Value<Option<Value<i32>>> = Rc::new(RefCell::new({
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Some(Rc::new(RefCell::new(
            (temporary!(__tmp_1 = Rc::new(RefCell::new(10))).read()),
        )))
    }));
    let _dtor_n =
        std::mem::DropGuard::new(n.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    ({ change_0(n.as_pointer()) });
    assert!(((({ (*n.borrow()).as_pointer() }).read()) == 20));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
