extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn change_0(p: LvalueRef<Option<Value<i32>>>) {
    let p = p.as_pointer();
    object!(q, (Option<Value<i32>>), |q| (q.clone())
        .write(Some(new_object::<i32, _, _>(7))));
    p.with_mut(|__b0| {
        (*__b0) = (*q.borrow_mut()).take();
    });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, (Option<Value<i32>>), |a| (a.clone())
        .write(Some(new_object::<i32, _, _>(5))));
    ({ change_0(LvalueRef::bind(a.as_pointer())) });
    assert!(((({ (*a.borrow()).as_pointer() }).read()) == 7));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
