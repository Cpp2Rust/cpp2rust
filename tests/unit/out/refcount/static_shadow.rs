extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static value_0: Value<i32> = {
        let __static: Value<i32> = Rc::new(RefCell::new(5));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(value_0.with(Value::clone).as_pointer())
        });
        __static
    };
);
pub fn param_shadow_1(mut value: i32) -> i32 {
    return (value + 1);
}
pub fn local_shadow_2() -> i32 {
    let mut value: i32 = 99;
    return value;
}
pub fn read_global_3() -> i32 {
    return value_0.with(|rc| *rc.borrow());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!((({ param_shadow_1(10,) }) == 11));
    assert!((({ local_shadow_2() }) == 99));
    assert!((({ read_global_3() }) == 5));
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = value_0.with(|_| ());
}
