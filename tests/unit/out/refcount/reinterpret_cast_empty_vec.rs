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
    object!(
        v,
        std_vector_unsigned_int__std_allocator_unsigned_int__,
        |v| DefaultConstructible::default_constructor(Ptr::clone(&v.clone()))
    );
    let mut bytes: Ptr<u16> =
        CxxVector::data((v.as_pointer()).bind_lvalue()).reinterpret_cast::<u16>();
    return 0;
}
pub fn __cpp2rust_init_globals() {}
