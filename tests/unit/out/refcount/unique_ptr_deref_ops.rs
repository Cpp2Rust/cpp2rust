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
    object!(p, (Option<Value<i32>>), |p| (p.clone())
        .write(Some(new_object::<i32, _, _>(10))));
    {
        ({ (*p.borrow()).as_pointer() }).with_mut(|__v| *__v = *__v + 5)
    };
    {
        ({ (*p.borrow()).as_pointer() }).with_mut(|__v| *__v = *__v - 3)
    };
    {
        ({ (*p.borrow()).as_pointer() }).with_mut(|__v| *__v = *__v * 2)
    };
    object!(q, (Option<Value<i32>>), |q| (q.clone())
        .write(Some(new_object::<i32, _, _>(1))));
    let mut sum: i32 =
        ((({ (*p.borrow()).as_pointer() }).read()) + (({ (*q.borrow()).as_pointer() }).read()));
    assert!((sum == 25));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
