extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn change_0(n: LvalueRef<Option<Value<i32>>>) {
    let n = n.as_pointer();
    object!(m, (Option<Value<i32>>), |m| (m.clone())
        .write(Some(new_object::<i32, _, _>(20))));
    n.with_mut(|__b0| {
        (*__b0) = (*m.borrow_mut()).take();
    });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(n, (Option<Value<i32>>), |n| (n.clone())
        .write(Some(new_object::<i32, _, _>(10))));
    ({ change_0(LvalueRef::bind(n.as_pointer())) });
    assert!(((({ (*n.borrow()).as_pointer() }).read()) == 20));
    object!(empty, (Option<Value<i32>>), |empty| (empty.clone())
        .write(None));
    assert!(({ (*empty.borrow()).is_none() }));
    assert!(({ (*n.borrow()).is_some() }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
