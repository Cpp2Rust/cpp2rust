extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static c_0: Value<usize> = {
        let __static: Value<usize> = Rc::new(RefCell::new(5_usize));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(c_0.with(Value::clone).as_pointer())
        });
        __static
    };
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct S {}
thread_local!(
    pub static table_size_1: Value<usize> = {
        let __static: Value<usize> = Rc::new(RefCell::new(256_usize));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(table_size_1.with(Value::clone).as_pointer())
        });
        __static
    };
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Table_char_ {}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut pa: Ptr<usize> = (c_0.with(|v| v.as_pointer()));
    assert!(((pa.read()).wrapping_add(1_usize) == 6_usize));
    let mut G: Ptr<usize> = (table_size_1.with(|v| v.as_pointer()));
    assert!(((G.read()) >= 256_usize));
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = c_0.with(|_| ());
    let _ = table_size_1.with(|_| ());
}
