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
    let mut p: Option<Value<i32>> = {
        temporary!(__tmp_0: Value<i32 >);
        Some(Rc::new(RefCell::new(
            (temporary!(__tmp_0 = Rc::new(RefCell::new(10)))
                .as_pointer()
                .read()),
        )))
    };
    {
        p.as_pointer().with_mut(|__v| *__v = *__v + 5)
    };
    {
        p.as_pointer().with_mut(|__v| *__v = *__v - 3)
    };
    {
        p.as_pointer().with_mut(|__v| *__v = *__v * 2)
    };
    let mut q: Option<Value<i32>> = {
        temporary!(__tmp_1: Value<i32 >);
        Some(Rc::new(RefCell::new(
            (temporary!(__tmp_1 = Rc::new(RefCell::new(1)))
                .as_pointer()
                .read()),
        )))
    };
    let mut sum: i32 = ((p.as_pointer().read()) + (q.as_pointer().read()));
    assert!((sum == 25));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
