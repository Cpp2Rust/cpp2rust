extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn foo_0(a0: RandomAccessIterator<i32>) {
    let a0: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(a0));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(vec_, std_vector_int__std_allocator_int__, |vec_| {
        Constructor::constructor(Ptr::clone(&vec_.clone()), (4_usize,))
    });
    let it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(CxxVector::begin(
        (vec_.as_pointer()).bind_lvalue(),
    )));
    ({ foo_0({ (*it.borrow()).clone() }) });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
