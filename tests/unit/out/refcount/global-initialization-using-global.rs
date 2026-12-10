extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static first_0: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new(0_i32));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(first_0.with(Value::clone).as_pointer())
        });
        __static
    };
);
thread_local!(
    pub static second_1: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new((first_0.with(|rc| *rc.borrow()) + 1)));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(second_1.with(Value::clone).as_pointer())
        });
        __static
    };
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!((first_0.with(|rc| *rc.borrow()) == 0));
    assert!((second_1.with(|rc| *rc.borrow()) == (first_0.with(|rc| *rc.borrow()) + 1)));
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = first_0.with(|_| ());
    let _ = second_1.with(|_| ());
}
